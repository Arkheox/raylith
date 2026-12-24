//! What is known exactly at each pixel, and measurements of the grains.
//!
//! Frame of the maps: x to the right, y down, z along the light. A pixel takes the values of the
//! grain that fills most of the thickness at its centre.

use std::collections::HashMap;

use rayon::prelude::*;

use crate::math::{mul, rotation, Mat3};
use crate::rock::{AIR, GLASS, PORE};
use crate::section::{Layer, ThinSection, NOT_A_GRAIN};

/// Below this, a crystal section is dark at every angle.
const NO_BIREFRINGENCE: f32 = 1e-7;

/// One row per grain and mineral, in the order of the grain numbers. A grain eaten by another mineral
/// gives one row for each of the two.
#[derive(Debug, Default)]
pub struct Grains {
    /// Number in the grain map.
    pub grain: Vec<u32>,
    /// Rank among the materials of the block.
    pub material: Vec<u16>,
    pub area_um2: Vec<f64>,
    /// Of the disc of the same area.
    pub diameter_um: Vec<f64>,
    pub x_um: Vec<f64>,
    pub y_um: Vec<f64>,
    /// Length over width of the ellipse that spreads the same way.
    pub aspect: Vec<f64>,
    /// Direction of its length, 0 to 180 degrees, from x towards y.
    pub direction_deg: Vec<f64>,
    /// Cut by the edge of the image: its real size is unknown.
    pub cut: Vec<bool>,
}

#[derive(Clone, Copy, Default)]
struct Sums {
    count: u64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
    cut: bool,
}

/// `Rz(phi1) * Rx(phi) * Rz(phi2)` in degrees, see [`crate::Orientation::from_euler_deg`].
fn euler_deg(m: &Mat3) -> [f32; 3] {
    let tilt = m[2][2].clamp(-1.0, 1.0).acos();
    let (first, second) = if tilt.sin() < 1e-7 {
        (m[1][0].atan2(m[0][0]), 0.0)
    } else {
        (m[0][2].atan2(-m[1][2]), m[2][0].atan2(m[2][1]))
    };
    let turn = |angle: f64| angle.to_degrees().rem_euclid(360.0) as f32;
    [turn(first), tilt.to_degrees() as f32, turn(second)]
}

impl ThinSection {
    fn per_pixel<T: Send>(&self, value: impl Fn(Option<&Layer>, &[Layer]) -> T + Sync) -> Vec<T> {
        (0..self.options.width_px * self.options.height_px)
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let layers = self.layers_at(self.centre_sample(at));
                value(ThinSection::main_layer(layers), layers)
            })
            .collect()
    }

    fn is_opaque(&self, l: &Layer) -> bool {
        self.block.materials[usize::from(l.material)].optics.is_none()
    }

    /// Thickness of the slide, resin included, in micrometres.
    pub fn thickness_map(&self) -> Vec<f32> {
        self.per_pixel(|_, layers| layers.iter().map(|l| l.thickness_um).sum())
    }

    /// Difference between the two indices of the crystal as it is cut, at 589 nm. NaN when opaque.
    pub fn birefringence_map(&self) -> Vec<f32> {
        self.per_pixel(|main, _| match main {
            Some(l) if !self.is_opaque(l) => l.n_slow - l.n_fast,
            _ => f32::NAN,
        })
    }

    /// Path difference in nanometres gained in the grain, its twins added up. NaN when opaque.
    pub fn retardation_map(&self) -> Vec<f32> {
        self.per_pixel(|main, layers| match main {
            Some(main) if !self.is_opaque(main) => layers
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
            Some(l) if !self.is_opaque(l) && l.n_slow - l.n_fast > NO_BIREFRINGENCE => {
                // An angle just below zero can round up to 90.
                (-l.angle.to_degrees()).rem_euclid(90.0) % 90.0
            }
            _ => f32::NAN,
        })
    }

    /// Orientation of the crystal: Euler angles that take its frame (x along a*, y along b, z along c)
    /// to the frame of the map. Each twin has its own. NaN in resin and glass.
    pub fn orientation_map(&self) -> Vec<[f32; 3]> {
        self.per_pixel(|main, _| {
            let Some(l) = main else { return [f32::NAN; 3] };
            let grain = &self.block.grains[l.grain as usize];
            let materials = &self.block.materials;
            let mineral = materials[usize::from(l.material)].phase.mineral.as_str();
            if [PORE, AIR, GLASS].contains(&mineral) {
                return [f32::NAN; 3];
            }
            let bend = rotation([0.0, 0.0, 1.0], f64::from(l.bend));
            euler_deg(&mul(&bend, &grain.lattice(l.twin, &materials[grain.material].crystal)))
        })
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

    /// Measurements of every grain visible in the section, resin included.
    pub fn grains(&self) -> Grains {
        let main =
            self.per_pixel(|main, _| main.map_or((NOT_A_GRAIN, 0), |l| (l.grain, l.material)));
        let (width, height) = (self.options.width_px, self.options.height_px);
        let mut sums: HashMap<(u32, u16), Sums> = HashMap::new();
        for (at, key) in main.into_iter().enumerate().filter(|m| m.1 .0 != NOT_A_GRAIN) {
            let (i, j) = (at % width, at / width);
            let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
            let s = sums.entry(key).or_default();
            s.count += 1;
            (s.x, s.y) = (s.x + x, s.y + y);
            (s.xx, s.yy, s.xy) = (s.xx + x * x, s.yy + y * y, s.xy + x * y);
            s.cut |= i == 0 || j == 0 || i + 1 == width || j + 1 == height;
        }
        let mut rows: Vec<_> = sums.into_iter().collect();
        rows.sort_unstable_by_key(|r| r.0);
        let mut out = Grains::default();
        let pixel = self.options.pixel_um;
        for ((grain, material), s) in rows {
            let n = s.count as f64;
            let (x, y) = (s.x / n, s.y / n);
            // Each pixel is a small square, not a point.
            let square = 1.0 / 12.0;
            let (xx, yy) = (s.xx / n - x * x + square, s.yy / n - y * y + square);
            let xy = s.xy / n - x * y;
            let (mean, half) = (0.5 * (xx + yy), (0.25 * (xx - yy).powi(2) + xy * xy).sqrt());
            let area = n * pixel * pixel;
            out.grain.push(grain);
            out.material.push(material);
            out.area_um2.push(area);
            out.diameter_um.push((4.0 * area / std::f64::consts::PI).sqrt());
            out.x_um.push(x * pixel);
            out.y_um.push(y * pixel);
            out.aspect.push(((mean + half) / (mean - half)).sqrt());
            let direction = 0.5 * (2.0 * xy).atan2(xx - yy).to_degrees();
            out.direction_deg.push(direction.rem_euclid(180.0) % 180.0);
            out.cut.push(s.cut);
        }
        out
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
