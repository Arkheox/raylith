//! Cutting a thin section: what the light meets under each point, from bottom to top.

use std::cell::RefCell;

use rayon::prelude::*;

use crate::breaks::dashes;
use crate::catalog::Catalog;
use crate::math::*;
use crate::recipe::{Fold, Rock, RockError, Shear};
use crate::rock::{Block, Grain, Hit, Material, Near, AIR, MOUNT_INDEX, PORE};

/// Depth samples per point. Interfaces between two samples are then located by bisection.
const DEPTHS: usize = 6;
const NOT_A_GRAIN: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct CutOptions {
    pub width_px: usize,
    pub height_px: usize,
    pub pixel_um: f64,
    pub thickness_um: f64,
    /// Samples per pixel along each axis.
    pub supersample: usize,
    pub seed: u64,
}

/// One homogeneous layer crossed by the light.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// `u32::MAX` for secondary minerals too small to be grains of their own.
    pub grain: u32,
    /// Rank of the mineral among the materials of the block. `u16::MAX` for secondary minerals.
    pub material: u16,
    pub thickness_um: f32,
    /// Slow vibration direction from x, radians.
    pub angle: f32,
    pub n_slow: f32,
    pub n_fast: f32,
    /// Optical densities (natural log, intensity) in the blue, green and red bands.
    pub density_slow: [f32; 3],
    pub density_fast: [f32; 3],
}

/// A cut section, ready to be observed any number of times.
pub struct ThinSection {
    pub options: CutOptions,
    pub block: Block,
    /// Sample grid: pixels times supersampling.
    pub(crate) columns: usize,
    pub(crate) rows: usize,
    pub(crate) step_um: f64,
    first: Vec<u32>,
    layers: Vec<Layer>,
    /// Fraction of light stopped by cracks and cloudiness.
    pub(crate) dirt: Vec<[f32; 3]>,
    /// Uppermost grain of each sample, for reflected light.
    pub(crate) top: Vec<u32>,
    pub(crate) top_material: Vec<u16>,
    /// How far the contacts between grains are opened, and stained, 0..1.
    pub(crate) contacts: [f64; 3],
}

struct Column {
    layers: Vec<Layer>,
    dirt: [f32; 3],
    top: u32,
    top_material: u16,
}

impl ThinSection {
    pub fn cut(rock: &Rock, catalog: &Catalog, options: CutOptions) -> Result<Self, RockError> {
        let fail = |m: &str| Err(RockError::Recipe(m.into()));
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if options.width_px == 0 || options.height_px == 0 || options.supersample == 0 {
            return fail("image size and supersample must be at least 1");
        }
        if !positive(options.pixel_um) || !positive(options.thickness_um) {
            return fail("pixel_um and thickness_um must be positive");
        }
        let ss = options.supersample;
        let (columns, rows) = (options.width_px * ss, options.height_px * ss);
        if columns.saturating_mul(rows) > 400_000_000 {
            return fail("image too large: cut several smaller sections");
        }
        let step_um = options.pixel_um / ss as f64;
        let folding = Folding::new(rock.foliation.fold, options.seed);
        let block = Block::new(
            rock,
            catalog,
            columns as f64 * step_um,
            rows as f64 * step_um + 2.0 * folding.reach,
            options.thickness_um,
            options.seed,
        )?;
        let traced: Vec<Vec<Column>> = (0..rows)
            .into_par_iter()
            .map(|j| {
                (0..columns)
                    .map(|i| {
                        let (x, y) = ((i as f64 + 0.5) * step_um, (j as f64 + 0.5) * step_um);
                        trace(&block, &folding, rock, [x, y], step_um, options.seed)
                    })
                    .collect()
            })
            .collect();
        let count = columns * rows;
        let mut section = Self {
            options,
            block,
            columns,
            rows,
            step_um,
            first: Vec::with_capacity(count + 1),
            layers: Vec::new(),
            dirt: Vec::with_capacity(count),
            top: Vec::with_capacity(count),
            top_material: Vec::with_capacity(count),
            contacts: [rock.damage.cracks, rock.damage.breaks, rock.damage.weathering],
        };
        section.first.push(0);
        let own = section.block.grains.len() as u32;
        for column in traced.into_iter().flatten() {
            section.layers.extend_from_slice(&column.layers);
            section.first.push(section.layers.len() as u32);
            section.dirt.push(column.dirt);
            section.top.push(column.top);
            section.top_material.push(column.top_material);
        }
        section.adopt_fragments(own);
        if rock.damage.crushed_contacts > 0.0 {
            section.crush_contacts(rock.damage.crushed_contacts);
        }
        Ok(section)
    }

    /// Crushed seams: along some contacts, a braid of short dark cracks instead of one clean line.
    fn crush_contacts(&mut self, amount: f64) {
        let distance = self.contact_distance();
        let (columns, step_um) = (self.columns, self.step_um);
        let seed = self.options.seed ^ 0xC405;
        self.dirt.par_iter_mut().zip(&distance).enumerate().with_min_len(1024).for_each(
            |(at, (dirt, &distance))| {
                let x = ((at % columns) as f64 + 0.5) * step_um;
                let y = ((at / columns) as f64 + 0.5) * step_um;
                let dark = seam([x, y, 0.5], f64::from(distance), amount, step_um, seed);
                for (d, v) in dirt.iter_mut().zip(dark) {
                    *d += v as f32;
                }
            },
        );
    }

    /// Distance (um) from every sample to the nearest contact between two grains that are not
    /// resin, in two sweeps.
    fn contact_distance(&self) -> Vec<f32> {
        let n = self.columns;
        let (side, slant) = (self.step_um as f32, 1.4 * self.step_um as f32);
        let open: Vec<bool> = self
            .block
            .materials
            .iter()
            .map(|m| [PORE, AIR].contains(&m.phase.mineral.as_str()))
            .collect();
        let solid = |at: usize| !open.get(self.top_material[at] as usize).copied().unwrap_or(false);
        let mut out = vec![f32::MAX; self.top.len()];
        for at in 0..out.len() {
            for next in [((at + 1) % n != 0).then_some(at + 1), Some(at + n)] {
                let Some(next) = next.filter(|&k| k < self.top.len()) else { continue };
                if self.top[at] != self.top[next] && solid(at) && solid(next) {
                    (out[at], out[next]) = (0.0, 0.0);
                }
            }
        }
        for at in 0..out.len() {
            let i = at % n;
            if i > 0 {
                out[at] = out[at].min(out[at - 1] + side);
            }
            if at >= n {
                out[at] = out[at].min(out[at - n] + side);
                if i > 0 {
                    out[at] = out[at].min(out[at - n - 1] + slant);
                }
                if i + 1 < n {
                    out[at] = out[at].min(out[at - n + 1] + slant);
                }
            }
        }
        for at in (0..out.len()).rev() {
            let i = at % n;
            if i + 1 < n {
                out[at] = out[at].min(out[at + 1] + side);
            }
            if at + n < out.len() {
                out[at] = out[at].min(out[at + n] + side);
                if i + 1 < n {
                    out[at] = out[at].min(out[at + n + 1] + slant);
                }
                if i > 0 {
                    out[at] = out[at].min(out[at + n - 1] + slant);
                }
            }
        }
        out
    }

    /// Grains met inside fragments of rock join the grains of the section.
    fn adopt_fragments(&mut self, own: u32) {
        let inner = |g: u32| g >= own && g != NOT_A_GRAIN;
        let met = self.layers.iter().map(|l| l.grain).chain(self.top.iter().copied());
        let mut ids: Vec<u32> = met.filter(|&g| inner(g)).collect();
        ids.par_sort_unstable();
        ids.dedup();
        let new = self.block.adopt(&ids);
        let rename = |g: &mut u32, m: &mut u16| {
            if inner(*g) {
                let (grain, shift) = new[ids.binary_search(g).expect("listed")];
                (*g, *m) = (grain, *m + shift);
            }
        };
        self.layers.par_iter_mut().for_each(|l| rename(&mut l.grain, &mut l.material));
        let materials = self.top_material.par_iter_mut();
        self.top.par_iter_mut().zip(materials).for_each(|(g, m)| rename(g, m));
    }

    pub(crate) fn layers_at(&self, sample: usize) -> &[Layer] {
        &self.layers[self.first[sample] as usize..self.first[sample + 1] as usize]
    }

    /// What fills most of the thickness at the centre of each pixel: grain and material.
    fn centres(&self) -> impl Iterator<Item = (u32, u16)> + '_ {
        let ss = self.options.supersample;
        (0..self.options.height_px)
            .flat_map(|j| (0..self.options.width_px).map(move |i| (i, j)))
            .map(move |(i, j)| {
                let layers = self.layers_at((j * ss + ss / 2) * self.columns + i * ss + ss / 2);
                let amount = |g: u32| -> f32 {
                    layers.iter().filter(|l| l.grain == g).map(|l| l.thickness_um).sum()
                };
                layers
                    .iter()
                    .filter(|l| l.grain != NOT_A_GRAIN)
                    .max_by(|a, b| {
                        let whole = amount(a.grain).total_cmp(&amount(b.grain));
                        whole.then(a.thickness_um.total_cmp(&b.thickness_um))
                    })
                    .map_or((NOT_A_GRAIN, u16::MAX), |l| (l.grain, l.material))
            })
    }

    /// Exact grain number of each pixel: the grain filling most of the thickness at its centre.
    pub fn grain_map(&self) -> Vec<u32> {
        self.centres().map(|c| c.0).collect()
    }

    /// Same as [`Self::grain_map`], with each fragment of rock counted as a single particle.
    pub fn particle_map(&self) -> Vec<u32> {
        let whole = |g: u32| self.block.grains[g as usize].parent.unwrap_or(g);
        self.grain_map().into_iter().map(whole).collect()
    }

    /// Rank among the materials of the block (first those of the recipe) of each pixel.
    pub fn mineral_map(&self) -> Vec<u8> {
        self.centres().map(|c| c.1 as u8).collect()
    }
}

/// The real thickness varies slightly from place to place.
fn local_thickness(nominal: f64, x: f64, y: f64, seed: u64) -> f64 {
    // Uneven grinding, and a slide that is thicker at one end.
    let wedge = 0.04 * noise([x / 9000.0, y / 9000.0, 0.5], seed ^ 0x7419);
    nominal * (1.0 + wedge + 0.03 * noise([x / 900.0, y / 900.0, 0.5], seed ^ 0x7417))
}

/// Shear folds: columns of rock slide up and down, and crystals turn with the layers.
struct Folding {
    fold: Fold,
    /// Largest displacement.
    reach: f64,
    seed: u64,
}

impl Folding {
    fn new(fold: Option<Fold>, seed: u64) -> Self {
        let fold = fold.unwrap_or(Fold { wavelength_um: 1.0, amplitude_um: 0.0 });
        Self { fold, reach: 1.8 * fold.amplitude_um, seed: seed ^ 0xF01D }
    }

    fn shift(&self, x: f64, y: f64) -> f64 {
        let l = self.fold.wavelength_um;
        let drift = noise([x / (2.5 * l), y / (2.0 * l), 0.5], self.seed);
        let wave = (std::f64::consts::TAU * (x / l + 0.6 * drift)).sin();
        let small = 0.25 * noise([3.0 * x / l, y / l, 0.5], self.seed ^ 1);
        self.fold.amplitude_um * (wave * (1.0 + 0.5 * drift) + small)
    }

    /// Position before folding, and rotation of the crystals in degrees.
    fn undo(&self, x: f64, y: f64) -> (f64, f64) {
        if self.fold.amplitude_um <= 0.0 {
            return (y, 0.0);
        }
        let slope = (self.shift(x + 1.0, y) - self.shift(x - 1.0, y)) / 2.0;
        (y + self.shift(x, y) + self.reach, -slope.atan().to_degrees())
    }
}

/// What a point of the section belongs to.
#[derive(Clone, Copy)]
struct Spot {
    hit: Hit,
    /// Fragment of rock around it; `hit` then belongs to the parent rock.
    fragment: Option<u32>,
}

fn trace(
    block: &Block,
    folding: &Folding,
    rock: &Rock,
    [x, y]: [f64; 2],
    step_um: f64,
    seed: u64,
) -> Column {
    let (y, turned) = folding.undo(x, y);
    let nominal = block.thickness_um;
    // In crushed bands the rock is broken into turned splinters.
    let (mut turned, mut place) = (turned, [x, y]);
    let mut powder = 0.0;
    let band = rock.damage.shear.map(|s| band(s, x, y, seed));
    if let (Some(shear), Some(band)) = (rock.damage.shear, band) {
        if band > 1.0 - 0.45 * shear.crushing {
            let (at, turn, edge) = splinter(x, y, seed);
            place = at;
            turned += turn;
            powder = 0.3 * edge;
        }
    }
    let [u, v] = place;
    let thickness = local_thickness(nominal, x, y, seed);
    let scale = nominal / thickness;
    let nearby = block.crystals_near(u, v);
    // Crystals along the ray inside each fragment met so far.
    let within: RefCell<Vec<(u32, Vec<Near>)>> = RefCell::new(Vec::new());
    let at = |z: f64| {
        let p = [u, v, z * scale];
        let hit = block.locate_among(&nearby, p);
        let Some((inside, _, q)) = block.enter(hit.grain, p) else {
            return Spot { hit, fragment: None };
        };
        let mut within = within.borrow_mut();
        let known = within.iter().position(|w| w.0 == hit.grain).unwrap_or_else(|| {
            within.push((hit.grain, inside.crystals_near(q[0], q[1])));
            within.len() - 1
        });
        Spot { hit: inside.locate_among(&within[known].1, q), fragment: Some(hit.grain) }
    };
    // Resin holds neither cracks nor stains.
    let mut solid = 0.0;
    let one_grain = |a: &Spot, b: &Spot| a.hit.grain == b.hit.grain && a.fragment == b.fragment;
    let same = |a: &Spot, b: &Spot| one_grain(a, b) && a.hit.twin == b.hit.twin;
    let number = |spot: &Spot| {
        let piece = spot.fragment.and_then(|f| block.grains[f as usize].piece);
        piece.map_or(spot.hit.grain, |p| p.first + spot.hit.grain)
    };
    let mut layers: Vec<Layer> = Vec::with_capacity(2);
    let mut dirt = [0.0f64; 3];

    // `run` holds the consecutive layers of one grain: its twins share cracks and strain.
    let mut finish = |run: &[(Spot, f64, f64)]| {
        let (spot, bottom, _) = run[0];
        let top = run[run.len() - 1].2;
        let whole = [u, v, 0.5 * (bottom + top)];
        // Inside a fragment, textures follow the frame of the parent rock.
        let (home, middle, turned) = match spot.fragment.and_then(|f| block.enter(f, whole)) {
            Some((inside, piece, q)) => (inside, q, turned + piece.turn.to_degrees()),
            None => (block, whole, turned),
        };
        let grain = &home.grains[spot.hit.grain as usize];
        let material = &home.materials[grain.material];
        if let Some(f) = spot.fragment {
            let fragment = &block.grains[f as usize];
            let cloud = weathered(&block.materials[fragment.material], fragment, whole)
                * (top - bottom)
                / thickness;
            for (d, tint) in dirt.iter_mut().zip([1.2, 1.0, 0.85]) {
                *d += cloud * tint;
            }
        }
        let mut taken = 0.0;
        if ![PORE, AIR].contains(&material.phase.mineral.as_str()) {
            solid += (top - bottom) / thickness;
        }
        if !grain.is_opaque() && ![PORE, AIR].contains(&material.phase.mineral.as_str()) {
            let share = (top - bottom) / thickness;
            let cracks = cracks(grain, material, middle, top - bottom, step_um) * share;
            let cloud = cloudiness(material, grain, middle) * share;
            // Feldspar clouds are brown, the haze of pyroxene is nearly grey.
            let pyroxene = matches!(material.phase.mineral.as_str(), "augite" | "orthopyroxene");
            let tints = if pyroxene { [1.06, 1.0, 0.92] } else { [1.35, 1.0, 0.75] };
            for (d, tint) in dirt.iter_mut().zip(tints) {
                *d += cracks + cloud * tint;
            }
            if let Some(flake) = secondary_mica(material, grain, middle, top - bottom) {
                taken = f64::from(flake.thickness_um) / (top - bottom);
                layers.push(flake);
            }
        }
        let bend = turned + strain(grain, material, middle);
        let halo = if material.phase.mineral == "biotite" { home.halo(middle) } else { 0.0 };
        for (spot, z0, z1) in run {
            let mut layer = layer(grain, material, spot.hit, bend, (z1 - z0) * (1.0 - taken));
            layer.grain = number(spot);
            if halo > 0.0 {
                let darker = 1.0 + 1.6 * halo as f32;
                layer.density_slow = layer.density_slow.map(|d| d * darker);
                layer.density_fast = layer.density_fast.map(|d| d * darker);
            }
            layers.push(layer);
        }
    };

    let dz = thickness / DEPTHS as f64;
    let mut hit = at(0.5 * dz);
    let mut start = 0.0;
    let mut run = Vec::with_capacity(4);
    for k in 1..DEPTHS {
        let z = (k as f64 + 0.5) * dz;
        let next = at(z);
        if same(&hit, &next) {
            continue;
        }
        let (mut low, mut high) = (z - dz, z);
        for _ in 0..5 {
            let mid = 0.5 * (low + high);
            if same(&hit, &at(mid)) {
                low = mid;
            } else {
                high = mid;
            }
        }
        run.push((hit, start, high));
        if !one_grain(&next, &hit) {
            finish(&run);
            run.clear();
        }
        (hit, start) = (next, high);
    }
    run.push((hit, start, thickness));
    finish(&run);
    if solid < 1.0 {
        // Dust and grinding powder float in the resin.
        let p = [x, y, 0.5 * thickness];
        let speck = noise(p.map(|v| v / 5.0), seed ^ 0xD057);
        let crowd = fractal(p.map(|v| v / 240.0), 2, seed ^ 0xD059);
        let dust = 1.3 * (1.0 - solid) * smoothstep(0.62, 0.8, speck + 0.4 * crowd);
        for d in &mut dirt {
            *d += dust;
        }
    }
    if rock.damage.weathering > 0.0 {
        let stain = solid
            * rock.damage.weathering
            * staining([x, y, 0.5 * thickness], step_um, rock.damage.weathering, seed);
        for (d, tint) in dirt.iter_mut().zip([1.5, 1.05, 0.75]) {
            *d += stain * tint;
        }
    }
    if let Some(breaks) = &block.breaks {
        let dark = solid * breaks.darkness(u, v, step_um);
        for (d, tint) in dirt.iter_mut().zip([1.25, 1.0, 0.85]) {
            *d += dark * tint;
        }
    }
    if rock.damage.cracks > 0.0 {
        let crowd = band.map(|b| 0.12 + 1.3 * b);
        let cracks = rock_cracks([x, y, 0.5 * thickness], step_um, crowd, seed);
        let dark = solid * (rock.damage.cracks * cracks + powder);
        for (d, tint) in dirt.iter_mut().zip([1.0, 0.94, 0.88]) {
            *d += dark * tint;
        }
    }
    let top_material = {
        let home = hit.fragment.and_then(|f| block.enter(f, [x, y, 0.0])).map_or(block, |e| e.0);
        let grain = &home.grains[hit.hit.grain as usize];
        home.materials[grain.material].rank(grain, hit.hit.twin) as u16
    };
    Column {
        layers,
        dirt: [dirt[2], dirt[1], dirt[0]].map(|v| v as f32),
        top: number(&hit),
        top_material,
    }
}

/// Bend of the crystal lattice about the light path, in degrees.
fn strain(grain: &Grain, material: &Material, p: Vec3) -> f64 {
    let mut bend = 0.0;
    let undulose = material.crystal.undulose_deg;
    if undulose > 0.0 {
        // Slow waves of misorientation, sharper in one direction (subgrains).
        let q = grain.to_crystal(p);
        let size = grain.size_um * 0.4;
        let u = [q[0] / size, q[1] / size, q[2] / (size * 2.5)];
        let wave = fractal(u, 2, grain.seed ^ 0xBE);
        let amount = 0.4 + 1.2 * unit(hash(grain.seed ^ 0xAA));
        bend += undulose * amount * (wave + 0.14 * (wave * 7.0).sin());
    }
    if material.crystal.mottling_deg > 0.0 {
        bend += grain.curvature(p).to_degrees();
        bend += material.crystal.mottling_deg * fractal(p.map(|v| v / 6.0), 2, grain.seed ^ 0xB1);
    }
    bend
}

fn layer(grain: &Grain, material: &Material, hit: Hit, bend: f64, thickness: f64) -> Layer {
    let rank = material.rank(grain, hit.twin) as u16;
    let Some(state) = grain.state(hit.zone, hit.twin) else {
        // Metallic minerals stop light within a fraction of a micrometre.
        let density = [(thickness * 20.0) as f32; 3];
        return Layer {
            grain: hit.grain,
            material: rank,
            thickness_um: thickness as f32,
            angle: 0.0,
            n_slow: MOUNT_INDEX as f32,
            n_fast: MOUNT_INDEX as f32,
            density_slow: density,
            density_fast: density,
        };
    };
    let density = |mu: [f32; 3]| mu.map(|m| m * thickness as f32 * 1e-3);
    Layer {
        grain: hit.grain,
        material: rank,
        thickness_um: thickness as f32,
        angle: state.angle + bend.to_radians() as f32,
        n_slow: state.n_slow,
        n_fast: state.n_fast,
        density_slow: density(state.absorption_slow),
        density_fast: density(state.absorption_fast),
    }
}

/// Share of the layer depth occupied by a slanted gap: `s` is the distance to its plane at mid
/// depth, `slope` how fast that distance changes with depth.
fn gap_overlap(s: f64, slope: f64, depth: f64, width: f64) -> f64 {
    let half = 0.5 * slope.abs() * depth;
    if half < 1e-6 {
        return (1.0 - (s.abs() - 0.5 * width).max(0.0) / (0.5 * width)).clamp(0.0, 1.0);
    }
    let low = (s - half).max(-0.5 * width);
    let high = (s + half).min(0.5 * width);
    ((high - low) / (2.0 * half)).clamp(0.0, 1.0)
}

/// Light lost in cleavages, fractures and trails of fluid inclusions, as an optical density.
fn cracks(grain: &Grain, material: &Material, p: Vec3, depth: f64, step_um: f64) -> f64 {
    let crystal = &material.crystal;
    let q = grain.to_crystal(p);
    let optics = material.optics.expect("transparent");
    let relief = (optics.principal_indices(589.3)[1] - MOUNT_INDEX).abs();
    // A crack is only visible through the contrast between the crystal and what fills it.
    let contrast = 0.55 + 9.0 * relief;
    let real_width = 0.7;
    let width = f64::max(real_width, step_um);
    let gain = contrast * (real_width / width).sqrt();
    let mut density = 0.0;
    let olivine = material.phase.mineral == "olivine";
    let broken = matches!(material.phase.mineral.as_str(), "augite" | "orthopyroxene");

    for (c, cleavage) in crystal.cleavages.iter().enumerate() {
        let normal = apply(&grain.rotation, cleavage.normal);
        let seed = grain.seed ^ (0x51 + c as u64);
        let s = dot(q, cleavage.normal)
            + 0.8 * noise(q.map(|v| v / (6.0 * cleavage.spacing_um)), seed ^ 2)
            + 3.2 * cleavage.width_um * fractal(q.map(|v| v / 90.0), 3, seed ^ 4);
        let wide = cleavage.width_um > real_width;
        // Each family of cracks is strong in some parts of the grain and absent in others.
        let part = noise(q.map(|v| v / (0.38 * grain.size_um)), seed ^ 6);
        let calm = if broken { 0.7 * (1.0 - smoothstep(-0.4, 0.2, part)) } else { 0.0 };
        // Breaks that lie flat in the section stay closed, or they would draw loops.
        let calm = calm + if wide { smoothstep(0.75, 0.95, normal[2].abs()) } else { 0.0 };
        let s = if wide {
            s + 0.03 * grain.size_um * noise(q.map(|v| v / (0.45 * grain.size_um)), seed ^ 8)
                + 5.0 * noise(q.map(|v| v / 45.0), seed ^ 10)
        } else {
            s
        };
        let width = width.max(cleavage.width_um);
        // A crack thinner than a sample darkens it in proportion.
        let gain = if wide {
            1.7 * cleavage.width_um * contrast * cleavage.width_um / width
        } else {
            gain
        };
        let half = 0.5 * normal[2].abs() * depth + 0.5 * width;
        let spacing = cleavage.spacing_um;
        // Lines closer than the samples can tell apart blend into an even shade.
        let resolved = smoothstep(1.3, 3.0, spacing / step_um);
        if wide && resolved < 1.0 {
            let shade = 0.8 * smoothstep(0.5, -0.1, calm) * width / spacing;
            density += (1.0 - resolved) * 0.35 * gain * shade;
        }
        let first = ((s - half) / spacing).floor() as i64 - 1;
        let last = ((s + half) / spacing).floor() as i64;
        for k in first..=last {
            let h = hash_cell([k, 7, 7], seed);
            if wide && unit(hash(h ^ 5)) > 0.8 {
                continue;
            }
            let plane = (k as f64 + unit(h)) * spacing;
            // Wide cracks are pulled open upright by grinding.
            let slope = if wide { 0.35 * normal[2] } else { normal[2] };
            let overlap = gap_overlap(s - plane, slope, depth, width);
            if overlap <= 0.0 {
                continue;
            }
            // Cracks stop and start along their own plane.
            let along = noise(q.map(|v| v / (5.0 * spacing.max(12.0)) + (k % 97) as f64 * 1.7), h);
            let open = smoothstep(-0.05, 0.12, along + cleavage.quality - 0.55 - calm);
            density += resolved * gain * overlap * open * (0.4 + 0.6 * unit(hash(h)));
        }
    }

    if crystal.fractures > 0.0 {
        let (distance, normal, name) = material.fracture(grain, q);
        let slope = normal[2];
        if unit(name) < crystal.fractures {
            // Those lying flat in the section stay closed and invisible.
            let upright = smoothstep(0.45, 0.8, (1.0 - slope * slope).max(0.0).sqrt());
            let overlap = upright
                * gap_overlap(
                    distance,
                    0.2 * slope,
                    depth,
                    1.4 * width.max(crystal.fracture_width_um),
                );
            let uneven = 0.75 + 0.9 * noise(q.map(|v| v / 28.0), grain.seed ^ 0xF3);
            let strength = 0.6 + 1.6 * unit(hash(name));
            density += strength * gain * overlap * uneven.max(0.0);
        }
    }
    if let Some(r) =
        material.phase.alteration.replaced.as_ref().filter(|r| olivine && r.cracks_um > 0.0)
    {
        // Serpentine leaves strings of tiny magnetites in the middle of its veins.
        let distance = material.fracture(grain, q).0;
        let grit = noise(p.map(|v| v / 4.5), grain.seed ^ 0xD8);
        density += 2.6 * smoothstep(0.8 * r.cracks_um, 0.2, distance) * smoothstep(0.05, 0.3, grit);
    }
    if olivine {
        // Fine flat inclusions and openings lie along (010).
        let pole = apply(&grain.rotation, [0.0, 1.0, 0.0]);
        let flat = pole[0].hypot(pole[1]);
        if flat > 0.4 {
            let trace = [-pole[1] / flat, pole[0] / flat];
            density += dashes(p[0], p[1], trace, step_um, grain.seed ^ 0xDA);
        }
        // A few long breaks cross the whole crystal, over the fine net.
        let scale = (0.42 * grain.size_um).max(60.0);
        let (distance, normal, name) = material.network(grain, q, scale, 0.10, grain.seed ^ 0xF5);
        if unit(name) < 0.8 * crystal.fractures {
            let wide = f64::max(5.0, step_um) * (0.5 + unit(hash(name)));
            density += 1.6 * contrast * gap_overlap(distance, 0.2 * normal[2], depth, wide);
        }
    }
    if crystal.fluid_inclusions > 0.0 {
        // Healed fractures: planes dotted with bubbles a micrometre or two across.
        let scale = (grain.size_um * 0.5).clamp(60.0, 300.0);
        let (distance, normal, name) = material.network(grain, q, scale, 0.12, grain.seed ^ 0xF7);
        let slope = normal[2];
        if unit(name) < crystal.fluid_inclusions {
            let near = gap_overlap(distance, slope, depth, 7.0);
            if near > 0.0 {
                let dots = noise(q.map(|v| v / 2.6), grain.seed ^ 0xD0);
                density += 0.9 * near.sqrt() * smoothstep(0.34, 0.55, dots);
            }
        }
    }
    density
}

/// 0 outside the sheared bands, 1 in their middle.
fn band(shear: Shear, x: f64, y: f64, seed: u64) -> f64 {
    let (s, c) = shear.angle_deg.to_radians().sin_cos();
    let l = shear.spacing_um;
    let (along, across) = ((c * x + s * y) / l, (c * y - s * x) / l);
    // Undulating bands, wide here, pinched out there.
    let bend = fractal([along / 2.7, across / 2.1, 0.5], 3, seed ^ 0x5EA1);
    let ridge = (std::f64::consts::TAU * (across + 0.9 * bend)).cos();
    let swell = fractal([along / 2.3, across / 1.1, 0.5], 2, seed ^ 0x5EA3);
    let ragged = 0.5 * fractal([x / 130.0, y / 130.0, 0.5], 3, seed ^ 0x5EA5);
    smoothstep(-0.1, 1.1, ridge + 1.3 * swell + ragged)
}

/// Where a point of a crushed band comes from, how much its splinter turned (degrees), and how
/// close it is to the edge of the splinter.
fn splinter(x: f64, y: f64, seed: u64) -> ([f64; 2], f64, f64) {
    let size = 85.0 + 60.0 * noise([x / 200.0, y / 200.0, 0.5], seed ^ 0x5EB1);
    let (distance, _, _, own) = nearest_cell([x / size, y / size, 0.5], seed ^ 0x5EB3);
    let away = |h: u64| 90.0 * (unit(h) - 0.5);
    let at = [(x + away(own)).abs(), (y + away(hash(own))).abs()];
    (at, 70.0 * (unit(hash(own ^ 1)) - 0.5), (1.0 - distance * size / 5.0).max(0.0))
}

/// Open cracks of a strained rock: several sizes, bundled in some places and absent in others.
fn rock_cracks(p: Vec3, step_um: f64, crowd: Option<f64>, seed: u64) -> f64 {
    const WIDTH_UM: f64 = 8.0;
    let bundle = crowd.unwrap_or_else(|| {
        smoothstep(-0.35, 0.45, fractal(p.map(|v| v / 1500.0), 3, seed ^ 0xC2A0))
    });
    let mut density =
        0.35 * bundle * smoothstep(0.1, 0.8, noise(p.map(|v| v / 60.0), seed ^ 0xC2A1));
    for (k, (scale, chance)) in [(900.0, 0.8), (380.0, 0.75), (170.0, 0.6)].into_iter().enumerate()
    {
        let seed = seed ^ (0xC2B0 + k as u64);
        let bent: Vec3 = std::array::from_fn(|k| {
            p[k] / scale + 0.07 * fractal(p.map(|v| 2.2 * v / scale), 3, seed ^ (k as u64 + 1))
        });
        let (distance, _, name) = nearest_edge(bent, seed);
        if unit(name) < chance * bundle {
            let width = WIDTH_UM * (0.4 + 1.2 * unit(hash(name)));
            // A crack thinner than a sample darkens it in proportion.
            let seen = width.max(step_um);
            let line = (1.0 - 2.0 * distance * scale / seen).max(0.0) * (width / seen);
            density += 5.0 * line * smoothstep(-0.55, -0.1, noise(p.map(|v| v / 420.0), name));
        }
    }
    density
}

/// Optical densities (red, green, blue) of a crushed seam, at some distance from the contact.
fn seam(p: Vec3, distance_um: f64, amount: f64, step_um: f64, seed: u64) -> [f64; 3] {
    // Wide here, closed there.
    let swell = fractal([p[0] / 420.0, p[1] / 420.0, p[2]], 3, seed ^ 1);
    let reach = 75.0 * amount * smoothstep(-0.35, 0.65, swell) + 3.0;
    if distance_um > reach {
        return [0.0; 3];
    }
    let inside = smoothstep(reach, 0.35 * reach, distance_um);
    let mut density = 0.0;
    let mut warm = 0.0;
    for (k, scale, chance) in [(2, 95.0, 0.8), (3, 40.0, 0.55)] {
        let seed = seed ^ k;
        let bent: Vec3 = std::array::from_fn(|i| {
            let q = [p[0] / scale, p[1] / scale, p[2]];
            q[i] + 0.16 * fractal(q.map(|v| 2.3 * v), 2, seed ^ (i as u64 + 5))
        });
        let (gap, _, name) = nearest_edge(bent, seed);
        if unit(name) > chance {
            continue;
        }
        let width = 1.8 + 3.2 * unit(hash(name));
        let seen = width.max(1.4 * step_um);
        let core = (1.5 - 2.0 * gap * scale / seen).clamp(0.0, 1.0) * width / seen;
        // Cracks swell into dark knots.
        let knot = noise([p[0] / 13.0, p[1] / 13.0, p[2]], name);
        let line = core * (0.75 + 1.3 * knot).max(0.1);
        let spot = 1.5 * smoothstep(0.28, 0.55, knot) * (1.0 - gap * scale / 6.5).max(0.0);
        density += line + spot;
        warm += (line + spot) * (unit(hash(name ^ 7)) - 0.35);
    }
    // Rock powder between the cracks.
    let powder = noise([p[0] / 4.2, p[1] / 4.2, p[2]], seed ^ 9);
    density += 0.5 * smoothstep(0.30, 0.6, powder) + 0.05;
    let k = inside * (0.7 + 3.0 * amount);
    [(density - 0.5 * warm) * k, density * k, (density + warm) * k]
}

/// Hairline cracks that ignore grain boundaries, lined with iron oxides, and scattered specks.
fn staining(p: Vec3, step_um: f64, amount: f64, seed: u64) -> f64 {
    let mut density = 0.0;
    for (scale, chance, seed) in [(420.0, 0.62, seed ^ 0x57A1), (150.0, 0.13, seed ^ 0x57A2)] {
        let bent: Vec3 = std::array::from_fn(|k| {
            p[k] / scale + 0.13 * fractal(p.map(|v| 2.5 * v / scale), 3, seed ^ (k as u64 + 1))
        });
        let (distance, _, name) = nearest_edge(bent, seed);
        // A fresh rock has fewer of them, not only paler ones.
        if unit(name) < chance * (0.15 + amount).min(1.0) {
            let width = f64::max(1.3, step_um);
            let core = (1.0 - distance * scale / width).max(0.0) * (1.3 / width).sqrt();
            let broken = smoothstep(-0.55, 0.05, noise(p.map(|v| v / 70.0), name));
            // Iron spreads a little on both sides.
            let spread = 0.10 * (-(distance * scale) / 9.0).exp();
            density += broken * (0.8 * core + spread);
        }
    }
    let dirty = smoothstep(-0.1, 0.7, fractal(p.map(|v| v / 220.0), 2, seed ^ 0x57A5));
    let speck = noise([p[0] / 5.0, p[1] / 5.0, 0.5], seed ^ 0x57A7);
    density + 1.4 * dirty * smoothstep(0.50, 0.66, speck)
}

/// Brownish dust that clouds altered feldspars, as an optical density.
fn cloudiness(material: &Material, grain: &Grain, p: Vec3) -> f64 {
    let a = material.phase.alteration.clouding;
    if a <= 0.0 {
        return 0.0;
    }
    let q = grain.to_crystal(p);
    // Clouds in feldspar, long streaks along c in pyroxene.
    let streaked = matches!(material.phase.mineral.as_str(), "augite" | "orthopyroxene");
    let patch = if streaked {
        0.35 * fractal(p.map(|v| v / 420.0), 2, grain.seed ^ 0xC1)
            + 1.1 * fractal([q[0] / 30.0, q[1] / 45.0, q[2] / 900.0], 3, 0xC3)
    } else {
        fractal(p.map(|v| v / 130.0), 5, grain.seed ^ 0xC1)
    };
    // Some crystals are far more altered than their neighbours.
    let a = if streaked { a } else { a * (0.3 + 1.6 * unit(hash(grain.seed ^ 0xC6)).powi(2)) };
    // Specks of several sizes, crowded here and rare there: an even stipple looks printed.
    let dust = if streaked {
        fractal(p.map(|v| v / 5.0), 2, grain.seed ^ 0xC2)
    } else {
        let crowd = fractal(p.map(|v| v / 34.0), 2, grain.seed ^ 0xC8);
        let fine = noise(p.map(|v| v / 3.6), grain.seed ^ 0xC2);
        let coarse = noise(p.map(|v| v / 8.5), grain.seed ^ 0xC9);
        let level = 0.42 - 0.5 * crowd;
        1.6 * smoothstep(level, level + 0.25, fine)
            + 2.0 * smoothstep(level + 0.12, level + 0.4, coarse)
            - 0.05
    };
    // Dust gathers along the many cracks of pyroxenes.
    let a = if material.optics.is_some_and(|o| o.principal_indices(589.3)[1] > 1.6) {
        1.7 * a
    } else {
        a
    };
    a * 0.55 * smoothstep(-0.45, 0.6, patch) * (0.4 + 1.5 * dust).max(0.0)
}

/// Fine brown products that darken a fragment of rock: a little in most, a lot in some.
fn weathered(material: &Material, fragment: &Grain, p: Vec3) -> f64 {
    let amount = unit(hash(fragment.seed ^ 0x3A)).powi(2);
    let patch = fractal(p.map(|v| v / 60.0), 3, fragment.seed ^ 0x3B);
    let dust = fractal(p.map(|v| v / 6.0), 2, fragment.seed ^ 0x3C);
    material.phase.alteration.clouding * 3.0 * amount * (0.7 + 0.8 * patch + 0.6 * dust).max(0.0)
}

/// Tiny flakes of white mica grown inside altered feldspar. Takes its thickness from the host.
fn secondary_mica(material: &Material, grain: &Grain, p: Vec3, depth: f64) -> Option<Layer> {
    let a = material.phase.alteration.sericite.unwrap_or(material.phase.alteration.clouding);
    if a <= 0.0 || material.phase.mineral != "plagioclase" {
        return None;
    }
    let patch = fractal(p.map(|v| v / 60.0), 3, grain.seed ^ 0xC1);
    let h = {
        let warped: Vec3 =
            // Flakes follow the cleavages: long along one direction here, another there.
            {
                let q = grain.to_crystal(p);
                let first = noise(p.map(|v| v / 45.0), grain.seed ^ 0xC7) > 0.0;
                let size = if first { [15.0, 3.5, 6.0] } else { [3.0, 6.0, 9.0] };
                std::array::from_fn(|k| {
                    q[k] / size[k] + 0.35 * noise(p.map(|v| v / 5.0), k as u64)
                })
            };
        hash_cell(warped.map(|v| v.floor() as i64), grain.seed ^ 0x5E)
    };
    if unit(h) > a * 0.7 * smoothstep(0.0, 0.7, patch) {
        return None;
    }
    let thickness = (depth * 0.35).min(2.0 + 8.0 * unit(hash(h)));
    Some(Layer {
        grain: NOT_A_GRAIN,
        material: u16::MAX,
        thickness_um: thickness as f32,
        angle: (unit(hash(h ^ 1)) * std::f64::consts::PI) as f32,
        n_slow: 1.575,
        n_fast: (1.575 - 0.036 * unit(hash(h ^ 2)).sqrt()) as f32,
        density_slow: [0.0; 3],
        density_fast: [0.0; 3],
    })
}
