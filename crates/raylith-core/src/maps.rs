//! What is known exactly at each pixel.
//!
//! Frame of the maps: x to the right, y down, z along the light. A pixel takes the values of the
//! grain that fills most of the thickness at its centre.

use rayon::prelude::*;

use crate::lattice::least_angle;
use crate::math::{apply, mul, rotation, Mat3};
use crate::optics::{OpticAxes, Orientation, Transparent};
use crate::recipe::Habit;
use crate::rock::{LAMELLA, RIM, WORM};
use crate::section::{Inside, Layer, ThinSection, NOT_A_GRAIN};

/// Below this, a crystal section is dark at every angle.
const NO_BIREFRINGENCE: f32 = 1e-7;

/// Yellow light of sodium, for which optical constants are given.
const SODIUM_NM: f64 = 589.3;

/// Codes of [`ThinSection::structure_map`].
pub const PORES: u8 = 0;
pub const GRAIN: u8 = 1;
pub const MATRIX: u8 = 2;
pub const CRACK: u8 = 3;

/// Codes of [`ThinSection::intergrowth_map`].
pub const LAMELLAE: u8 = 1;
pub const MYRMEKITE: u8 = 2;
pub const REPLACED: u8 = 3;
pub const WHITE_MICA: u8 = 4;

/// `Rz(phi1) * Rx(phi) * Rz(phi2)` in degrees, see [`crate::Orientation::from_euler_deg`].
pub(crate) fn euler_deg(m: &Mat3) -> [f32; 3] {
    Orientation(*m).euler_deg().map(|v| v as f32)
}

/// The crystal seen at a pixel, see [`ThinSection::crystal_at`].
pub struct Crystal {
    /// Molar fraction of a solid solution, None when it is fixed.
    pub composition: Option<f64>,
    pub optics: Transparent,
    /// Directions X, Y and Z in the frame of the maps.
    pub axes: Orientation,
    pub thickness_um: f64,
}

impl Crystal {
    /// Optic axes for sodium light, and where each points: direction of the end that goes down, 0 to 360
    /// degrees from x towards y, and dip under the plane of the slide, 0 to 90.
    pub fn optic_axes(&self) -> (OpticAxes, Vec<[f64; 2]>) {
        let optic = OpticAxes::new(self.optics.principal_indices(SODIUM_NM));
        let lower = optic.axes.iter().map(|v| lower_end(apply(&self.axes.0, *v))).collect();
        (optic, lower)
    }
}

/// Direction and dip, in degrees, of the end of a line that goes down.
fn lower_end(v: [f64; 3]) -> [f64; 2] {
    let down = if v[2] > 0.0 { v.map(|c| -c) } else { v };
    let dip = (-down[2]).clamp(0.0, 1.0).asin().to_degrees();
    [down[1].atan2(down[0]).to_degrees().rem_euclid(360.0), dip]
}

impl ThinSection {
    pub(crate) fn per_pixel<T: Send>(
        &self,
        value: impl Fn(Option<&Layer>, &[Layer]) -> T + Sync,
    ) -> Vec<T> {
        (0..self.options.width_px * self.options.height_px)
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let layers = self.layers_at(self.centre_sample(at));
                value(ThinSection::main_layer(layers), layers)
            })
            .collect()
    }

    /// Opaque, or a mass of tiny crystals: there is no single crystal to describe.
    fn has_no_section(&self, l: &Layer) -> bool {
        let material = &self.block.materials[usize::from(l.material)];
        material.optics.is_none() || material.is_aggregate()
    }

    /// Thickness of the slide, resin included, in micrometres.
    pub fn thickness_map(&self) -> Vec<f32> {
        self.per_pixel(|_, layers| layers.iter().map(|l| l.thickness_um).sum())
    }

    /// Difference between the two indices of the crystal as it is cut, at 589 nm. NaN when opaque.
    pub fn birefringence_map(&self) -> Vec<f32> {
        self.per_pixel(|main, _| match main {
            Some(l) if !self.has_no_section(l) => l.n_slow - l.n_fast,
            _ => f32::NAN,
        })
    }

    /// Path difference in nanometres gained in the grain, its twins added up. NaN when opaque.
    pub fn retardation_map(&self) -> Vec<f32> {
        self.per_pixel(|main, layers| match main {
            Some(main) if !self.has_no_section(main) => layers
                .iter()
                .filter(|l| l.grain == main.grain)
                .map(|l| 1e3 * (l.n_slow - l.n_fast) * l.thickness_um)
                .sum(),
            _ => f32::NAN,
        })
    }

    /// Stage angle, 0 to 90 degrees, at which the crystal goes dark between crossed polars. NaN when it
    /// is dark at every angle.
    pub fn extinction_map(&self) -> Vec<f32> {
        self.per_pixel(|main, _| match main {
            Some(l) if !self.has_no_section(l) && l.n_slow - l.n_fast > NO_BIREFRINGENCE => {
                // An angle just below zero can round up to 90.
                (-l.angle.to_degrees()).rem_euclid(90.0) % 90.0
            }
            _ => f32::NAN,
        })
    }

    /// Direction of the slow vibration, 0 to 180 degrees from x towards y. NaN when there is none.
    pub fn slow_map(&self) -> Vec<f32> {
        self.per_pixel(|main, _| match main {
            Some(l) if !self.has_no_section(l) && l.n_slow - l.n_fast > NO_BIREFRINGENCE => {
                l.angle.to_degrees().rem_euclid(180.0) % 180.0
            }
            _ => f32::NAN,
        })
    }

    /// Grain of the mosaic of the rock: matrix, cement, or the filling between the crystals.
    pub fn is_mosaic(&self, grain: u32) -> bool {
        let grain = &self.block.grains[grain as usize];
        grain.parent.is_none() && self.block.materials[grain.material].phase.habit == Habit::Mosaic
    }

    pub(crate) fn is_matrix(&self, grain: u32) -> bool {
        self.matrix && self.is_mosaic(grain)
    }

    /// What the rock is made of at each pixel: [`PORES`], [`GRAIN`], [`MATRIX`] or [`CRACK`]. Cracks
    /// are the fractures of the rock and of its crystals, and the crushed contacts, not the cleavages.
    pub fn structure_map(&self) -> Vec<u8> {
        let level = self.block.set.measure.crack_level as f32;
        let solid = self.per_pixel(|main, _| match main {
            Some(l) if !self.block.materials[usize::from(l.material)].is_void() => {
                if self.is_matrix(l.grain) {
                    MATRIX
                } else {
                    GRAIN
                }
            }
            _ => PORES,
        });
        let cracked = |at: usize| self.mean_at(at, &|k| self.cracked[k]) > level;
        solid
            .into_par_iter()
            .enumerate()
            .with_min_len(1024)
            .map(|(at, code)| if code != PORES && cracked(at) { CRACK } else { code })
            .collect()
    }

    /// Twin that each point belongs to: 0 the crystal itself, 1 and 2 its two families of twins, 3 both at
    /// once. Always 0 in minerals without twins.
    pub fn twin_map(&self) -> Vec<u8> {
        self.per_pixel(|main, _| main.map_or(0, |l| if l.twin < LAMELLA { l.twin } else { 0 }))
    }

    /// Other minerals grown inside the grains: 0 none, [`LAMELLAE`] that separated on cooling,
    /// quartz of [`MYRMEKITE`], [`REPLACED`] by the mineral of the mineral map, small flakes of
    /// [`WHITE_MICA`] in altered feldspar.
    pub fn intergrowth_map(&self) -> Vec<u8> {
        self.per_pixel(|main, layers| {
            let Some(main) = main else { return 0 };
            // A flake comes just before the grain that holds it.
            let flaked =
                || layers.windows(2).any(|l| l[0].grain == NOT_A_GRAIN && l[1].grain == main.grain);
            match main.twin {
                RIM.. => REPLACED,
                WORM => MYRMEKITE,
                LAMELLA => LAMELLAE,
                _ if flaked() => WHITE_MICA,
                _ => 0,
            }
        })
    }

    /// Composition of a solid solution, as a recipe writes it: molar fraction of anorthite, of
    /// forsterite... NaN in minerals of fixed composition, and in lamellae and myrmekite.
    pub fn composition_map(&self) -> Vec<f32> {
        self.per_pixel(|main, _| main.map_or(f32::NAN, |l| l.composition))
    }

    /// Mean over the samples of one pixel.
    fn mean_at(&self, at: usize, value: &impl Fn(usize) -> f32) -> f32 {
        let (width, ss) = (self.options.width_px, self.options.supersample);
        let first = (at / width * self.columns + at % width) * ss;
        let rows = (0..ss).map(|j| first + j * self.columns);
        let sum: f32 = rows.flat_map(|row| row..row + ss).map(value).sum();
        sum / (ss * ss) as f32
    }

    /// Mean over the samples of each pixel.
    fn averaged(&self, value: impl Fn(usize) -> f32 + Sync) -> Vec<f32> {
        (0..self.options.width_px * self.options.height_px)
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| self.mean_at(at, &value))
            .collect()
    }

    /// Where the structure map shows cracks, crushed contacts left out.
    pub(crate) fn crack_mask(&self) -> Vec<bool> {
        let level = self.block.set.measure.crack_level as f32;
        let mut mask: Vec<bool> =
            self.structure_map().into_par_iter().map(|code| code == CRACK).collect();
        if !self.crushed.is_empty() {
            mask.par_iter_mut().enumerate().with_min_len(1024).for_each(|(at, on)| {
                *on = *on && self.mean_at(at, &|k| self.cracked[k] - self.crushed[k]) > level;
            });
        }
        mask
    }

    fn inside_of(&self, part: impl Fn(&Inside) -> f32 + Sync) -> Vec<f32> {
        self.averaged(|sample| part(&self.inside[sample]))
    }

    /// Cleavages, as the optical density that they add in green light: 0 without any.
    pub fn cleavage_map(&self) -> Vec<f32> {
        self.inside_of(|i| i.cleavage)
    }

    /// Fractures of the crystals and of the rock, crushed contacts included, in the same way. Contacts opened
    /// between two grains are not among them.
    pub fn crack_map(&self) -> Vec<f32> {
        self.averaged(|sample| self.cracked[sample])
    }

    /// The part of the crack map that comes from crushed contacts.
    pub fn crushed_map(&self) -> Vec<f32> {
        self.averaged(|sample| self.crushed.get(sample).copied().unwrap_or(0.0))
    }

    /// Bubbles, fine flat inclusions and strings of magnetite, in the same way.
    pub fn inclusion_map(&self) -> Vec<f32> {
        self.inside_of(|i| i.inclusions)
    }

    /// Clouds in altered crystals and brown stains, in the same way. Stains on the contacts themselves are
    /// not among them.
    pub fn alteration_map(&self) -> Vec<f32> {
        self.inside_of(|i| i.alteration)
    }

    /// Orientation of the crystal: Euler angles that take its frame (x along a*, y along b, z along c)
    /// to the frame of the map. Each twin has its own. NaN in resin and glass.
    pub fn orientation_map(&self) -> Vec<[f32; 3]> {
        self.per_pixel(|main, _| {
            main.and_then(|l| self.turned_lattice(l)).map_or([f32::NAN; 3], |m| euler_deg(&m))
        })
    }

    /// The same orientations as quaternions, see [`Orientation::quaternion`].
    pub fn quaternion_map(&self) -> Vec<[f32; 4]> {
        self.per_pixel(|main, _| {
            main.and_then(|l| self.turned_lattice(l))
                .map_or([f32::NAN; 4], |m| Orientation(m).quaternion().map(|v| v as f32))
        })
    }

    /// Crystal frame to that of the map. None in resin and glass.
    fn turned_lattice(&self, l: &Layer) -> Option<Mat3> {
        let grain = &self.block.grains[l.grain as usize];
        let materials = &self.block.materials;
        materials[usize::from(l.material)].is_crystal().then(|| {
            let bend = rotation([0.0, 0.0, 1.0], f64::from(l.bend));
            mul(&bend, &grain.lattice(l.twin, &materials[grain.material].crystal))
        })
    }

    /// Where the optic axis of a uniaxial crystal points, or the acute bisectrix of a biaxial one: direction of
    /// the end that goes down, 0 to 360 degrees from x towards y, and dip under the plane of the slide, 0 to
    /// 90. NaN in resin, glass, opaque and isotropic crystals.
    pub fn optic_axis_map(&self) -> Vec<[f32; 2]> {
        self.per_pixel(|main, _| {
            let Some(l) = main.filter(|l| !self.has_no_section(l)) else { return [f32::NAN; 2] };
            let material = &self.block.materials[usize::from(l.material)];
            let grain = &self.block.grains[l.grain as usize];
            let composition =
                grain.mean.filter(|_| usize::from(l.material) == grain.material).map(|mean| {
                    if l.composition.is_nan() {
                        mean
                    } else {
                        f64::from(l.composition)
                    }
                });
            let optics = match composition {
                Some(_) => material.catalog.transparent(material.name(), composition).ok(),
                None => material.optics,
            };
            let Some(optics) = optics else { return [f32::NAN; 2] };
            // The axes from the slowest light to the fastest; for some minerals Z is not the slow one.
            let square = optics.principal_indices(SODIUM_NM).map(|n| n.powi(-2));
            let mut order = [0, 1, 2];
            order.sort_by(|&a, &b| square[a].total_cmp(&square[b]));
            let [slow, middle, fast] = order.map(|k| square[k]);
            if !material.is_crystal() || fast - slow < 1e-9 {
                return [f32::NAN; 2];
            }
            // The acute bisectrix is on the side of the larger step.
            let k = order[if middle - slow >= fast - middle { 0 } else { 2 }];
            let axes = material.crystal.optical_axes(composition);
            let bend = rotation([0.0, 0.0, 1.0], f64::from(l.bend));
            let own = &self.block.materials[grain.material].crystal;
            let turned = mul(&bend, &grain.lattice(l.twin, own));
            lower_end(apply(&turned, [axes[0][k], axes[1][k], axes[2][k]])).map(|v| v as f32)
        })
    }

    /// Angle between the crystals on both sides of each contact between two grains of one mineral, the smallest
    /// that symmetry allows, on the pixels of [`Self::boundary_map`]; NaN elsewhere. Twins are left aside.
    pub fn misorientation_map(&self) -> Vec<f32> {
        let materials = &self.block.materials;
        let seen: Vec<Option<(u32, usize, Mat3)>> = self.per_pixel(|main, _| {
            let l = main?;
            let (grain, material) = (&self.block.grains[l.grain as usize], usize::from(l.material));
            let own = material == grain.material;
            let crystal = &materials[grain.material].crystal;
            let turn = if own { grain.rotation } else { grain.lattice(l.twin, crystal) };
            let bend = rotation([0.0, 0.0, 1.0], f64::from(l.bend));
            materials[material].is_crystal().then(|| (l.grain, material, mul(&bend, &turn)))
        });
        let turns: Vec<Vec<Mat3>> = materials.iter().map(|m| m.crystal.laue.turns()).collect();
        let width = self.options.width_px;
        (0..seen.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let Some((grain, material, own)) = &seen[at] else { return f32::NAN };
                let around = [
                    (at % width > 0).then(|| at - 1),
                    (at % width + 1 < width).then_some(at + 1),
                    at.checked_sub(width),
                    Some(at + width),
                ];
                around
                    .into_iter()
                    .flatten()
                    .filter_map(|n| seen.get(n)?.as_ref())
                    .find(|(g, m, _)| {
                        g != grain && materials[*m].name() == materials[*material].name()
                    })
                    .map_or(f32::NAN, |(_, _, other)| {
                        least_angle(own, other, &turns[*material]).to_degrees() as f32
                    })
            })
            .collect()
    }

    /// The crystal seen at a pixel; None when it is opaque, a mass of tiny crystals or a pore. Its zoning is
    /// left out: it has its mean composition.
    pub fn crystal_at(&self, column: usize, row: usize) -> Option<Crystal> {
        let layers = self.layers_at(self.centre_sample(row * self.options.width_px + column));
        let l = Self::main_layer(layers)?;
        let grain = &self.block.grains[l.grain as usize];
        let material = &self.block.materials[usize::from(l.material)];
        if material.is_void() || material.is_aggregate() {
            return None;
        }
        let own = usize::from(l.material) == grain.material;
        let composition = grain.mean.filter(|_| own);
        let optics = match composition {
            Some(_) => material.catalog.transparent(material.name(), composition).ok(),
            None => material.optics,
        }?;
        let axes = material.crystal.optical_axes(composition);
        let lattice = grain.lattice(l.twin, &self.block.materials[grain.material].crystal);
        let bend = rotation([0.0, 0.0, 1.0], f64::from(l.bend));
        let own_layers = layers.iter().filter(|o| o.grain == l.grain);
        let thickness_um = own_layers.map(|o| f64::from(o.thickness_um)).sum();
        let axes = Orientation(mul(&bend, &mul(&lattice, &axes)));
        Some(Crystal { composition, optics, axes, thickness_um })
    }

    /// Share of the matter behind each pixel that belongs to its grain in the grain map, 0 to 1. Where it
    /// is low, no single answer is right: a contact crosses the pixel, or slopes under it.
    pub fn purity_map(&self) -> Vec<f32> {
        let (width, ss) = (self.options.width_px, self.options.supersample);
        (0..width * self.options.height_px)
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let own = ThinSection::main_layer(self.layers_at(self.centre_sample(at)))
                    .map_or(0, |l| self.number(l, false));
                let (mut held, mut total) = (0.0f64, 0.0f64);
                let corner = (at / width * ss) * self.columns + at % width * ss;
                for sample in (0..ss * ss).map(|k| corner + k / ss * self.columns + k % ss) {
                    for l in self.layers_at(sample) {
                        let thickness = f64::from(l.thickness_um);
                        let number = if l.grain == NOT_A_GRAIN { 0 } else { self.number(l, false) };
                        total += thickness;
                        held += if number == own { thickness } else { 0.0 };
                    }
                }
                if total > 0.0 {
                    (held / total) as f32
                } else {
                    1.0
                }
            })
            .collect()
    }

    /// Pixels that touch another grain, on both sides of each contact.
    pub fn boundary_map(&self) -> Vec<bool> {
        let grains = self.grain_map();
        let width = self.options.width_px;
        (0..grains.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let differs = |n: Option<usize>| {
                    n.and_then(|n| grains.get(n)).is_some_and(|g| *g != grains[at])
                };
                let i = at % width;
                differs((i > 0).then(|| at - 1))
                    || differs((i + 1 < width).then_some(at + 1))
                    || differs(at.checked_sub(width))
                    || differs(Some(at + width))
            })
            .collect()
    }

    /// The same contacts one pixel wide: a pixel counts when the next one, to the right or below,
    /// belongs to another grain.
    pub fn outline_map(&self) -> Vec<bool> {
        let grains = self.grain_map();
        let width = self.options.width_px;
        let differs = |at: usize, next: usize| grains.get(next).is_some_and(|g| *g != grains[at]);
        (0..grains.len())
            .map(|at| ((at + 1) % width != 0 && differs(at, at + 1)) || differs(at, at + width))
            .collect()
    }

    /// Distance in micrometres to the nearest contact between grains; infinite when there is none.
    /// The edge of the image is not a contact.
    pub fn distance_map(&self) -> Vec<f32> {
        let width = self.options.width_px;
        let far = f64::INFINITY;
        let mut squares: Vec<f64> =
            self.boundary_map().into_iter().map(|b| if b { 0.0 } else { far }).collect();
        squares.par_chunks_mut(width).for_each(nearest);
        let height = self.options.height_px;
        let columns: Vec<Vec<f64>> = (0..width)
            .into_par_iter()
            .map(|i| {
                let mut column: Vec<f64> = (0..height).map(|j| squares[j * width + i]).collect();
                nearest(&mut column);
                column
            })
            .collect();
        // The contact lies between two pixels.
        let distance = |v: f64| ((v.sqrt() + 0.5) * self.options.pixel_um) as f32;
        (0..squares.len()).map(|at| distance(columns[at % width][at / width])).collect()
    }
}

/// Exact squared distance along a line: for each place, the least of `values[k] + (place - k)^2`
/// (Felzenszwalb and Huttenlocher 2012).
fn nearest(values: &mut [f64]) {
    // Parabolas that make the lower envelope, and where each one starts to win.
    let mut kept: Vec<(usize, f64)> = Vec::new();
    for (k, v) in values.iter().enumerate().filter(|v| v.1.is_finite()) {
        let height = |k: usize, v: f64| v + (k * k) as f64;
        let mut start = f64::NEG_INFINITY;
        while let Some(&(last, from)) = kept.last() {
            start = (height(k, *v) - height(last, values[last])) / (2 * (k - last)) as f64;
            if start > from {
                break;
            }
            kept.pop();
            start = f64::NEG_INFINITY;
        }
        kept.push((k, start));
    }
    if kept.is_empty() {
        return;
    }
    let mut at = 0;
    let out: Vec<f64> = (0..values.len())
        .map(|i| {
            while at + 1 < kept.len() && kept[at + 1].1 < i as f64 {
                at += 1;
            }
            let k = kept[at].0;
            values[k] + (i as f64 - k as f64).powi(2)
        })
        .collect();
    values.copy_from_slice(&out);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Rng;
    use crate::Orientation;

    #[test]
    fn euler_angles_give_the_matrix_back() {
        let mut rng = Rng::new(3);
        let flat = Orientation::from_euler_deg(40.0, 0.0, 25.0).0;
        let turned = Orientation::from_euler_deg(40.0, 180.0, 25.0).0;
        for m in (0..200).map(|_| rng.rotation()).chain([flat, turned]) {
            let [a, b, c] = euler_deg(&m).map(f64::from);
            let again = Orientation::from_euler_deg(a, b, c).0;
            for (x, y) in m.iter().flatten().zip(again.iter().flatten()) {
                assert!((x - y).abs() < 1e-5, "{m:?} {again:?}");
            }
        }
    }

    #[test]
    fn distances_match_an_exhaustive_search() {
        let mut rng = Rng::new(8);
        for _ in 0..200 {
            let line: Vec<f64> = (0..40)
                .map(|_| if rng.uniform() < 0.8 { f64::INFINITY } else { rng.range(0.0, 60.0) })
                .collect();
            let mut fast = line.clone();
            nearest(&mut fast);
            for (i, v) in fast.iter().enumerate() {
                let slow = line
                    .iter()
                    .enumerate()
                    .map(|(k, w)| w + (i as f64 - k as f64).powi(2))
                    .fold(f64::INFINITY, f64::min);
                assert!(*v == slow || (v - slow).abs() < 1e-9, "{v} {slow}");
            }
        }
    }
}
