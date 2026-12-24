//! Rock recipe and its 3D grain assembly. Grains are formulas, never meshes: a point asks which
//! grain it belongs to.

use rayon::prelude::*;
use serde::Deserialize;
use thiserror::Error;

use crate::catalog::{Catalog, CatalogError};
use crate::crystal::{crystal, optical_axes, Crystal, Twinning, CALCITE_TWIN_POLE};
use crate::math::*;
use crate::optics::{Dispersion, Orientation, Section, Transparent};

/// Index of the epoxy that holds the section and fills pores.
pub const MOUNT_INDEX: f64 = 1.54;
/// Pseudo-mineral: a hole filled with epoxy.
pub const PORE: &str = "pore";
const ZONES: usize = 48;

#[derive(Debug, Error)]
pub enum RockError {
    #[error("invalid rock recipe: {0}")]
    Yaml(#[from] yaml_serde::Error),
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error("{0}")]
    Recipe(String),
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    /// Fills the space left by the others, as interlocking grains.
    #[default]
    Matrix,
    /// Shows its own crystal faces.
    Crystal,
    /// Worn or resorbed: a bumpy ellipsoid.
    Rounded,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    pub mineral: String,
    /// Share of the rock volume, 0..1.
    pub fraction: f64,
    #[serde(default)]
    pub habit: Habit,
    /// Longest dimension of a typical grain. Ignored for the matrix.
    #[serde(default = "default_size")]
    pub size_um: f64,
    /// Spread of the logarithm of the size.
    #[serde(default = "default_spread")]
    pub size_spread: f64,
    /// Stretch along a*, b and c.
    #[serde(default = "no_stretch")]
    pub stretch: [f64; 3],
    /// How far the outline departs from the ideal shape.
    #[serde(default)]
    pub roughness_um: f64,
    /// 0 = random, 1 = all grains lie flat in the foliation (horizontal in the image).
    #[serde(default)]
    pub alignment: f64,
    pub composition: Option<f64>,
    /// Grain-to-grain variation of the composition.
    #[serde(default)]
    pub composition_spread: f64,
    /// Composition difference between core and rim.
    #[serde(default)]
    pub zoning: f64,
    /// Overrides of the mineral defaults.
    pub undulose_deg: Option<f64>,
    pub fractures: Option<f64>,
    /// Cloudiness and tiny secondary micas, 0..1.
    #[serde(default)]
    pub alteration: f64,
}

fn default_size() -> f64 {
    300.0
}
fn default_spread() -> f64 {
    0.3
}
fn no_stretch() -> [f64; 3] {
    [1.0; 3]
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Matrix {
    pub size_um: f64,
    /// 0 = even-grained, 1 = strongly uneven.
    #[serde(default = "default_spread")]
    pub size_spread: f64,
    /// Amplitude of the boundary waviness.
    #[serde(default)]
    pub suture_um: f64,
    /// Horizontal over vertical size of the grains.
    #[serde(default = "one")]
    pub flattening: f64,
}

fn one() -> f64 {
    1.0
}

/// Phases are listed from the first to crystallize to the last: the earlier keeps its shape.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rock {
    pub name: String,
    pub matrix: Matrix,
    pub phases: Vec<Phase>,
}

macro_rules! builtin {
    ($($name:literal),*) => {
        /// Recipes shipped with Raylith: (name, YAML).
        pub const RECIPES: &[(&str, &str)] =
            &[$(($name, include_str!(concat!("../../../rocks/", $name, ".yml")))),*];
    };
}
builtin!(
    "basalt",
    "charnockite",
    "dunite",
    "gabbro",
    "granite",
    "marble",
    "mica_schist",
    "quartzite",
    "sandstone"
);

impl Rock {
    pub fn from_yaml(text: &str) -> Result<Self, RockError> {
        let rock: Self = yaml_serde::from_str(text)?;
        rock.check()?;
        Ok(rock)
    }

    pub fn builtin(name: &str) -> Result<Self, RockError> {
        let (_, text) = RECIPES
            .iter()
            .find(|r| r.0 == name)
            .ok_or_else(|| RockError::Recipe(format!("unknown rock '{name}'")))?;
        Self::from_yaml(text)
    }

    /// Same rock type, different sample: proportions, sizes and alteration drift by about `amount`
    /// (0.2 = 20 %).
    pub fn vary(&self, amount: f64, seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x7A21);
        let mut drift = || (amount * rng.normal().clamp(-2.0, 2.0)).exp();
        let mut rock = self.clone();
        rock.matrix.size_um *= drift();
        rock.matrix.suture_um *= drift();
        for p in &mut rock.phases {
            p.fraction *= drift();
            p.size_um *= drift();
            p.alteration = (p.alteration * drift().powi(2)).min(1.0);
            p.undulose_deg = p.undulose_deg.map(|u| u * drift());
        }
        let total: f64 = rock.phases.iter().map(|p| p.fraction).sum();
        rock.phases.iter_mut().for_each(|p| p.fraction /= total);
        rock
    }

    fn check(&self) -> Result<(), RockError> {
        let fail = |m: String| Err(RockError::Recipe(m));
        let total: f64 = self.phases.iter().map(|p| p.fraction).sum();
        if (total - 1.0).abs() > 1e-6 {
            return fail(format!("fractions add up to {total}, not 1"));
        }
        if !self.phases.iter().any(|p| p.habit == Habit::Matrix && p.fraction > 0.0) {
            return fail("at least one phase must be 'matrix'".into());
        }
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let zero_or_more = |v: f64| v.is_finite() && v >= 0.0;
        if !positive(self.matrix.size_um) || !positive(self.matrix.flattening) {
            return fail("matrix sizes must be positive".into());
        }
        if !(0.0..=1.0).contains(&self.matrix.size_spread) || !zero_or_more(self.matrix.suture_um) {
            return fail("matrix size_spread must be in 0..1 and suture_um zero or more".into());
        }
        for p in &self.phases {
            let shares = [p.fraction, p.alignment, p.alteration, p.fractures.unwrap_or(0.0)];
            if shares.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return fail(format!("{}: shares must be between 0 and 1", p.mineral));
            }
            if !positive(p.size_um) || !p.stretch.iter().all(|v| positive(*v)) {
                return fail(format!("{}: sizes must be positive", p.mineral));
            }
            let free = [p.roughness_um, p.size_spread, p.composition_spread];
            if !free.iter().all(|v| zero_or_more(*v)) || !p.zoning.is_finite() {
                return fail(format!("{}: spreads must be zero or more", p.mineral));
            }
            if p.size_spread > 1.0 {
                return fail(format!("{}: size_spread must be at most 1", p.mineral));
            }
        }
        Ok(())
    }
}

/// Everything the grains of one phase share.
#[derive(Debug)]
pub struct Material {
    pub phase: Phase,
    /// `None` for opaque minerals.
    pub optics: Option<Transparent>,
    pub reflectance: Option<[f64; 3]>,
    pub crystal: Crystal,
    composition: Option<(f64, [f64; 2])>,
    /// Shortest distance from the centre to a face, for a unit-size grain.
    closest_face: f64,
}

/// Section of one composition and twin state of a grain.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub angle: f32,
    pub n_slow: f32,
    pub n_fast: f32,
    pub absorption_slow: [f32; 3],
    pub absorption_fast: [f32; 3],
}

#[derive(Debug)]
pub struct Grain {
    pub material: usize,
    pub center: Vec3,
    /// Crystal frame to microscope frame.
    pub rotation: Mat3,
    pub size_um: f64,
    pub seed: u64,
    twinned: bool,
    lamella_um: f64,
    /// `ZONES` compositions times 4 twin states; a single entry when nothing varies.
    states: Vec<State>,
}

struct Shape {
    grain: u32,
    radius: f64,
}

struct Cell {
    seed: Vec3,
    weight: f64,
    grain: u32,
}

/// Uniform buckets in the plane of the section.
struct Buckets {
    size: f64,
    columns: usize,
    rows: usize,
}

impl Buckets {
    fn index(&self, x: f64, y: f64) -> usize {
        let i = ((x / self.size).max(0.0) as usize).min(self.columns - 1);
        let j = ((y / self.size).max(0.0) as usize).min(self.rows - 1);
        j * self.columns + i
    }
    fn covering(&self, x: f64, y: f64, r: f64) -> impl Iterator<Item = usize> + '_ {
        let span = |v: f64, n: usize| {
            let at = |v: f64| ((v / self.size).max(0.0) as usize).min(n - 1);
            at(v - r)..=at(v + r)
        };
        let columns = span(x, self.columns);
        span(y, self.rows).flat_map(move |j| columns.clone().map(move |i| j * self.columns + i))
    }
}

/// A block of rock large enough for one thin section.
pub struct Block {
    pub materials: Vec<Material>,
    pub grains: Vec<Grain>,
    pub thickness_um: f64,
    shapes: Vec<Shape>,
    cells: Vec<Cell>,
    buckets: Buckets,
    shapes_in: Vec<Vec<u32>>,
    cells_in: Vec<Vec<u32>>,
    suture: f64,
    suture_scale: f64,
    flattening: f64,
    seed: u64,
}

/// Largest distance from the centre to a corner of a unit crystal.
fn corner_radius(faces: &[(Vec3, f64)], stretch: Vec3) -> f64 {
    let mut radius: f64 = 0.0;
    for (i, a) in faces.iter().enumerate() {
        for (j, b) in faces.iter().enumerate().skip(i + 1) {
            for c in &faces[j + 1..] {
                let bc = cross(b.0, c.0);
                let det = dot(a.0, bc);
                if det.abs() < 1e-6 {
                    continue;
                }
                let (ca, ab) = (cross(c.0, a.0), cross(a.0, b.0));
                let p: Vec3 =
                    std::array::from_fn(|k| (a.1 * bc[k] + b.1 * ca[k] + c.1 * ab[k]) / det);
                if faces.iter().all(|(n, d)| dot(*n, p) <= d + 1e-9) {
                    let q: Vec3 = std::array::from_fn(|k| p[k] * stretch[k]);
                    radius = radius.max(dot(q, q).sqrt());
                }
            }
        }
    }
    radius
}

impl Material {
    fn new(phase: &Phase, catalog: &Catalog) -> Result<Self, RockError> {
        let name = phase.mineral.as_str();
        let mut crystal = crystal(name);
        if phase.habit == Habit::Crystal {
            let radius = corner_radius(&crystal.faces, phase.stretch);
            for face in &mut crystal.faces {
                face.1 *= 0.5 / radius;
            }
        }
        let narrowest = phase.stretch.iter().copied().fold(f64::MAX, f64::min);
        let closest_face = narrowest
            * if phase.habit == Habit::Rounded {
                0.35
            } else {
                crystal.faces.iter().map(|f| f.1).fold(f64::MAX, f64::min)
            };
        if name == PORE {
            crystal.fractures = 0.0;
            crystal.undulose_deg = 0.0;
            let optics = Transparent {
                indices: [Dispersion::Constant(MOUNT_INDEX); 3],
                absorption_per_mm: [[0.0; 3]; 3],
            };
            let (optics, reflectance, composition) = (Some(optics), None, None);
            return Ok(Self {
                phase: phase.clone(),
                optics,
                reflectance,
                crystal,
                composition,
                closest_face,
            });
        }
        crystal.fractures = phase.fractures.unwrap_or(crystal.fractures);
        crystal.undulose_deg = phase.undulose_deg.unwrap_or(crystal.undulose_deg);
        let optics = if catalog.is_transparent(name)? {
            Some(catalog.transparent(name, phase.composition)?)
        } else {
            None
        };
        let composition = catalog
            .composition_range(name)?
            .map(|(default, range)| (phase.composition.unwrap_or(default), range));
        Ok(Self {
            phase: phase.clone(),
            optics,
            reflectance: catalog.reflected_linear(name)?,
            crystal,
            composition,
            closest_face,
        })
    }

    fn grain(
        &self,
        material: usize,
        center: Vec3,
        size_um: f64,
        rng: &mut Rng,
        catalog: &Catalog,
    ) -> Result<Grain, RockError> {
        let rotation = self.orientation(rng);
        let mean = self.composition.map(|(c, range)| {
            (c + self.phase.composition_spread * rng.normal()).clamp(range[0], range[1])
        });
        let twinned = match self.crystal.twinning {
            Twinning::None => false,
            Twinning::Albite => rng.uniform() < 0.92,
            Twinning::Tartan => true,
            Twinning::Carlsbad => rng.uniform() < 0.5,
            Twinning::Lamellar100 => rng.uniform() < 0.25,
            Twinning::Calcite => rng.uniform() < 0.45,
        };
        // Twin operations as half turns; states 1, 2 and 3 (1 then 2).
        let [first, second] = match self.crystal.twinning {
            Twinning::Albite | Twinning::Tartan => [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Twinning::Lamellar100 => [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            Twinning::Calcite => [CALCITE_TWIN_POLE; 2],
            _ => [[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        };
        let half_turn = |axis| crate::math::rotation(axis, std::f64::consts::PI);
        let mut states = Vec::new();
        if let Some(default_optics) = self.optics {
            let zones = if self.phase.zoning != 0.0 && mean.is_some() { ZONES } else { 1 };
            for zone in 0..zones {
                let composition = mean.map(|c| {
                    let [low, high] = self.composition.expect("solid solution").1;
                    let t = if zones == 1 { 0.0 } else { 0.5 - zone as f64 / (ZONES - 1) as f64 };
                    (c + self.phase.zoning * t).clamp(low, high)
                });
                let optics = if self.phase.mineral == PORE || composition.is_none() {
                    default_optics
                } else {
                    catalog.transparent(&self.phase.mineral, composition)?
                };
                let axes = optical_axes(&self.phase.mineral, composition.unwrap_or(0.5));
                for twin in 0..if twinned { 4 } else { 1 } {
                    let mut r = rotation;
                    if twin & 1 != 0 {
                        r = mul(&r, &half_turn(first));
                    }
                    if twin & 2 != 0 {
                        r = mul(&r, &half_turn(second));
                    }
                    let s = Section::new(&optics, &Orientation(mul(&r, &axes)), 589.3);
                    states.push(State {
                        angle: s.slow_angle as f32,
                        n_slow: s.n_slow as f32,
                        n_fast: s.n_fast as f32,
                        absorption_slow: s.absorption_slow_per_mm.map(|v| v as f32),
                        absorption_fast: s.absorption_fast_per_mm.map(|v| v as f32),
                    });
                }
            }
        }
        let lamella_um = match self.crystal.twinning {
            Twinning::Tartan => rng.range(5.0, 9.0),
            Twinning::Lamellar100 => size_um * rng.range(0.15, 0.4),
            _ => (size_um * 0.022).clamp(3.0, 28.0) * (0.45 * rng.normal()).exp(),
        };
        let seed = rng.next_u64();
        Ok(Grain { material, center, rotation, size_um, seed, twinned, lamella_um, states })
    }

    fn orientation(&self, rng: &mut Rng) -> Mat3 {
        if self.phase.alignment <= 0.0 {
            return rng.rotation();
        }
        // The flattest face lies in the foliation, whose pole is y; free spin about it.
        let flat = self
            .crystal
            .faces
            .iter()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or([0.0, 0.0, 1.0], |f| f.0);
        let helper = if flat[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let u = normalize(cross(helper, flat));
        let from = from_columns(u, cross(flat, u), flat);
        let to = from_columns([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let transposed: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| from[j][i]));
        let spin = rotation([0.0, 1.0, 0.0], rng.range(0.0, std::f64::consts::TAU));
        let wobble = (1.0 - self.phase.alignment) * std::f64::consts::FRAC_PI_2 * rng.normal();
        let tilt = rotation(rng.direction(), wobble);
        mul(&tilt, &mul(&spin, &mul(&to, &transposed)))
    }

    /// Below 1 inside the ideal shape, growing from centre to rim. `p` is in the crystal frame.
    fn depth(&self, p: Vec3, size_um: f64, seed: u64) -> f64 {
        let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * self.phase.stretch[k]));
        if self.phase.habit == Habit::Rounded {
            let r = dot(q, q).sqrt();
            let direction = q.map(|v| 1.3 * v / r.max(1e-9) + 40.0);
            return 2.0 * r / (1.0 + 0.28 * noise(direction, seed));
        }
        self.crystal.faces.iter().fold(0.0, |m: f64, (n, d)| m.max(dot(*n, q) / d))
    }
}

impl Grain {
    pub fn to_crystal(&self, p: Vec3) -> Vec3 {
        apply_inverse(&self.rotation, sub(p, self.center))
    }

    pub fn state(&self, zone: f64, twin: u8) -> State {
        let twins = if self.twinned { 4 } else { 1 };
        let zones = self.states.len() / twins;
        let z = (zone.clamp(0.0, 1.0) * (zones - 1) as f64).round() as usize;
        self.states[z * twins + usize::from(twin) % twins]
    }

    pub fn is_opaque(&self) -> bool {
        self.states.is_empty()
    }

    /// Which twin individual a point (crystal frame) belongs to.
    pub fn twin(&self, twinning: Twinning, q: Vec3) -> u8 {
        if !self.twinned {
            return 0;
        }
        // Lamellae of uneven width: parity of an irregular ladder of planes.
        let ladder = |s: f64, seed: u64| {
            let k = (s / self.lamella_um).floor();
            let split = unit(hash_cell([k as i64, 0, 0], seed));
            let wide = noise([s / (self.lamella_um * 9.0), 0.3, 0.7], seed ^ 3);
            // A slow modulation makes one individual dominate in places.
            u8::from(s / self.lamella_um - k < (split + 0.8 * wide).clamp(0.0, 1.0))
        };
        match twinning {
            Twinning::None => 0,
            Twinning::Albite => {
                let sets = hash(self.seed) % 10;
                // Lamellae pinch out along their length.
                let bend = 0.6 * noise(q.map(|v| v / (self.size_um * 0.3)), self.seed ^ 5);
                let albite = ladder(q[1] + bend, self.seed);
                let carlsbad =
                    u8::from(sets < 5 && q[1] > (unit(self.seed) - 0.5) * 0.2 * self.size_um);
                albite | (carlsbad << 1)
            }
            Twinning::Carlsbad => u8::from(q[1] > (unit(self.seed) - 0.5) * 0.3 * self.size_um),
            Twinning::Tartan => {
                // Two crossed sets of spindles; `share` says which one dominates locally.
                let l = self.lamella_um;
                let phase = |across: f64, along: f64, seed: u64| {
                    let bend = noise([across / (5.0 * l), along / (22.0 * l), 0.5], seed);
                    (std::f64::consts::PI * (across / l + 2.4 * bend)).cos()
                };
                let share = 1.3 * noise(q.map(|v| v / (14.0 * l)), self.seed ^ 11);
                let albite = phase(q[1], q[0], self.seed ^ 7) * (1.0 + share);
                let pericline = phase(q[0], q[1], self.seed ^ 9) * (1.0 - share);
                u8::from(albite + pericline > 0.0)
            }
            Twinning::Lamellar100 => ladder(q[0], self.seed),
            Twinning::Calcite => {
                let s = dot(q, CALCITE_TWIN_POLE) / (4.0 * self.lamella_um);
                let k = s.floor();
                let h = hash_cell([k as i64, 1, 1], self.seed);
                let place = 0.8 * unit(h);
                u8::from(unit(hash(h)) < 0.6 && s - k > place && s - k < place + 0.13)
            }
        }
    }
}

/// Where a point of the block falls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub grain: u32,
    pub twin: u8,
    /// 0 in the core, 1 at the rim.
    pub zone: f64,
}

impl Block {
    pub fn new(
        rock: &Rock,
        catalog: &Catalog,
        width_um: f64,
        height_um: f64,
        thickness_um: f64,
        seed: u64,
    ) -> Result<Self, RockError> {
        rock.check()?;
        let materials =
            rock.phases.iter().map(|p| Material::new(p, catalog)).collect::<Result<Vec<_>, _>>()?;
        let size = (rock.matrix.size_um * 0.5).clamp(20.0, 120.0);
        let buckets = Buckets {
            size,
            columns: (width_um / size).ceil().max(1.0) as usize,
            rows: (height_um / size).ceil().max(1.0) as usize,
        };
        let count = buckets.columns * buckets.rows;
        let mut block = Self {
            materials,
            grains: Vec::new(),
            thickness_um,
            shapes: Vec::new(),
            cells: Vec::new(),
            shapes_in: vec![Vec::new(); count],
            cells_in: Vec::new(),
            buckets,
            suture: rock.matrix.suture_um,
            suture_scale: (rock.matrix.size_um * 0.35).max(8.0),
            flattening: rock.matrix.flattening,
            seed,
        };
        let mut rng = Rng::new(seed);
        // Probe points measure the volume really taken by each phase.
        let probes = (count * 4).clamp(20_000, 200_000);
        let mut free: Vec<Vec<Vec3>> = vec![Vec::new(); count];
        for _ in 0..probes {
            let p =
                [rng.range(0.0, width_um), rng.range(0.0, height_um), rng.range(0.0, thickness_um)];
            free[block.buckets.index(p[0], p[1])].push(p);
        }
        for m in 0..block.materials.len() {
            if block.materials[m].phase.habit != Habit::Matrix {
                let extent = [width_um, height_um];
                block.place_crystals(m, extent, probes, &mut free, &mut rng, catalog)?;
            }
        }
        block.fill_matrix(rock, [width_um, height_um], probes, &free, &mut rng, catalog)?;
        Ok(block)
    }

    /// Mean number of crystals and matrix cells to test per bucket: the cost of a lookup.
    pub fn density(&self) -> (f64, f64) {
        let mean = |v: &[Vec<u32>]| v.iter().map(Vec::len).sum::<usize>() as f64 / v.len() as f64;
        (mean(&self.shapes_in), mean(&self.cells_in))
    }

    fn place_crystals(
        &mut self,
        m: usize,
        [width, height]: [f64; 2],
        probes: usize,
        free: &mut [Vec<Vec3>],
        rng: &mut Rng,
        catalog: &Catalog,
    ) -> Result<(), RockError> {
        let phase = self.materials[m].phase.clone();
        let target = (phase.fraction * probes as f64).round() as usize;
        let mut taken = 0;
        let mut misses = 0;
        while taken < target && misses < 20_000 {
            let spread = phase.size_spread;
            let size = phase.size_um * (spread * rng.normal().clamp(-2.5, 2.5)).exp();
            let longest = phase.stretch.iter().copied().fold(0.0, f64::max);
            let reach = match phase.habit {
                Habit::Rounded => 0.5 * size * longest * 1.3,
                _ => 0.5 * size,
            };
            let radius = reach + 3.0 * phase.roughness_um;
            let center = [
                rng.range(-radius, width + radius),
                rng.range(-radius, height + radius),
                rng.range(-radius, self.thickness_um + radius),
            ];
            // Growing inside an earlier crystal is not possible.
            if self.shape_at(center).is_some() {
                misses += 1;
                continue;
            }
            let grain = self.materials[m].grain(m, center, size, rng, catalog)?;
            let mut claimed = 0;
            for b in self.buckets.covering(center[0], center[1], radius) {
                free[b].retain(|&p| {
                    let inside = self.inside(&grain, radius, p).is_some();
                    claimed += usize::from(inside);
                    !inside
                });
            }
            misses = if claimed == 0 { misses + 1 } else { 0 };
            taken += claimed;
            let id = self.shapes.len() as u32;
            for b in self.buckets.covering(center[0], center[1], radius) {
                self.shapes_in[b].push(id);
            }
            self.shapes.push(Shape { grain: self.grains.len() as u32, radius });
            self.grains.push(grain);
        }
        Ok(())
    }

    fn fill_matrix(
        &mut self,
        rock: &Rock,
        [width, height]: [f64; 2],
        probes: usize,
        free: &[Vec<Vec3>],
        rng: &mut Rng,
        catalog: &Catalog,
    ) -> Result<(), RockError> {
        let h = rock.matrix.size_um;
        let flat = rock.matrix.flattening;
        let margin = 2.0 * h + 2.0 * self.suture;
        // One random seed per cube, in a frame where flattened grains are round.
        let steps = |low: f64, high: f64| (low / h).floor() as i64..(high / h).ceil() as i64;
        let along = [
            steps(-margin, width + margin),
            steps(-margin, height * flat + margin),
            steps(-margin, self.thickness_um + margin),
        ];
        for k in along[2].clone() {
            for j in along[1].clone() {
                for i in along[0].clone() {
                    let seed = [i, j, k].map(|c| (c as f64 + rng.uniform()) * h);
                    let weight = h * h * rock.matrix.size_spread * rng.uniform();
                    self.cells.push(Cell { seed, weight, grain: u32::MAX });
                }
            }
        }
        // Seeds that can own at least one point of each bucket.
        let reach = 1.9 * self.suture;
        let (buckets, cells) = (&self.buckets, &self.cells);
        let size = buckets.size;
        self.cells_in = (0..buckets.columns * buckets.rows)
            .into_par_iter()
            .map(|b| {
                let (i, j) = ((b % buckets.columns) as f64, (b / buckets.columns) as f64);
                let low = [i * size - reach, (j * size - reach) * flat, -reach];
                let high = [
                    (i + 1.0) * size + reach,
                    ((j + 1.0) * size + reach) * flat,
                    self.thickness_um + reach,
                ];
                let near = |c: &Cell| -> f64 {
                    (0..3)
                        .map(|a| (low[a] - c.seed[a]).max(c.seed[a] - high[a]).max(0.0).powi(2))
                        .sum::<f64>()
                        - c.weight
                };
                let far = |c: &Cell| -> f64 {
                    (0..3)
                        .map(|a| {
                            (c.seed[a] - low[a]).abs().max((high[a] - c.seed[a]).abs()).powi(2)
                        })
                        .sum::<f64>()
                        - c.weight
                };
                // Every point shares its cube with a seed, less than sqrt(3) h away. With weights
                // up to h^2, its owner is therefore less than 2 h away.
                let window: [_; 3] = std::array::from_fn(|a| {
                    let first = ((low[a] / h).floor() as i64 - 2).max(along[a].start);
                    let last = ((high[a] / h).floor() as i64 + 2).min(along[a].end - 1);
                    first..=last
                });
                let count = |a: usize| along[a].end - along[a].start;
                let mut around = Vec::new();
                for k in window[2].clone() {
                    for j in window[1].clone() {
                        for i in window[0].clone() {
                            let row = (k - along[2].start) * count(1) + (j - along[1].start);
                            around.push((row * count(0) + i - along[0].start) as u32);
                        }
                    }
                }
                let bound =
                    around.iter().map(|&c| far(&cells[c as usize])).fold(f64::MAX, f64::min);
                around.retain(|&c| near(&cells[c as usize]) <= bound);
                around
            })
            .collect();
        let mut volume = vec![0usize; self.cells.len()];
        for p in free.iter().flatten() {
            volume[self.cell_at(*p)] += 1;
        }
        let phases: Vec<usize> = (0..self.materials.len())
            .filter(|&m| self.materials[m].phase.habit == Habit::Matrix)
            .collect();
        let mut missing: Vec<f64> =
            phases.iter().map(|&m| self.materials[m].phase.fraction * probes as f64).collect();
        // Largest cells first, so that the small ones correct the balance.
        let mut order: Vec<usize> = (0..self.cells.len()).filter(|&c| volume[c] > 0).collect();
        order.sort_by_key(|&c| std::cmp::Reverse(volume[c]));
        for c in order {
            let total: f64 = missing.iter().map(|v| v.max(0.0)).sum();
            let mut pick = rng.uniform() * total;
            let mut chosen = (0..phases.len())
                .max_by(|&a, &b| missing[a].total_cmp(&missing[b]))
                .expect("a matrix phase");
            for (i, v) in missing.iter().enumerate() {
                pick -= v.max(0.0);
                if pick < 0.0 {
                    chosen = i;
                    break;
                }
            }
            missing[chosen] -= volume[c] as f64;
            self.add_matrix_grain(c, phases[chosen], h, rng, catalog)?;
        }
        // Cells too small to hold a probe.
        for c in 0..self.cells.len() {
            if self.cells[c].grain == u32::MAX {
                self.add_matrix_grain(c, phases[c % phases.len()], h, rng, catalog)?;
            }
        }
        Ok(())
    }

    fn add_matrix_grain(
        &mut self,
        cell: usize,
        m: usize,
        size: f64,
        rng: &mut Rng,
        catalog: &Catalog,
    ) -> Result<(), RockError> {
        let mut center = self.cells[cell].seed;
        center[1] /= self.flattening;
        let grain = self.materials[m].grain(m, center, size, rng, catalog)?;
        self.cells[cell].grain = self.grains.len() as u32;
        self.grains.push(grain);
        Ok(())
    }

    /// Depth (0 core, 1 rim) if the point is inside the crystal.
    fn inside(&self, grain: &Grain, radius: f64, p: Vec3) -> Option<f64> {
        let d = sub(p, grain.center);
        if dot(d, d) > radius * radius {
            return None;
        }
        let material = &self.materials[grain.material];
        let mut q = grain.to_crystal(p);
        let ideal = material.depth(q, grain.size_um, grain.seed);
        let rough = material.phase.roughness_um;
        // Mica sheets end raggedly, each at its own length.
        let ragged = if material.crystal.mottling_deg > 0.0 { 3.0 } else { 1.0 };
        let gap = (ideal - 1.0).abs() * grain.size_um * material.closest_face;
        if gap > 2.5 * rough * ragged {
            return (ideal < 1.0).then_some(ideal);
        }
        if ragged > 1.0 {
            let sheet = [q[0] / 60.0, q[1] / 60.0, q[2] / 2.2];
            let coarse = q.map(|v| v / 45.0);
            for (k, v) in q.iter_mut().enumerate().take(2) {
                let seed = grain.seed ^ k as u64;
                *v += rough * (2.0 * noise(sheet, seed) + 1.6 * noise(coarse, seed ^ 8));
            }
        } else {
            let s = (grain.size_um * 0.16).max(3.0 * rough);
            for (k, v) in q.iter_mut().enumerate() {
                *v += rough * fractal(p.map(|c| c / s), 3, grain.seed ^ k as u64);
            }
        }
        (material.depth(q, grain.size_um, grain.seed) < 1.0).then_some(ideal.min(1.0))
    }

    fn first_inside(&self, shapes: &[u32], p: Vec3) -> Option<(u32, f64)> {
        shapes.iter().find_map(|&id| {
            let shape = &self.shapes[id as usize];
            self.inside(&self.grains[shape.grain as usize], shape.radius, p)
                .map(|depth| (shape.grain, depth))
        })
    }

    fn shape_at(&self, p: Vec3) -> Option<(u32, f64)> {
        self.first_inside(&self.shapes_in[self.buckets.index(p[0], p[1])], p)
    }

    /// Crystals that a vertical ray at (x, y) may meet, first grown first.
    pub fn crystals_near(&self, x: f64, y: f64) -> Vec<u32> {
        self.shapes_in[self.buckets.index(x, y)]
            .iter()
            .copied()
            .filter(|&id| {
                let shape = &self.shapes[id as usize];
                let c = self.grains[shape.grain as usize].center;
                (c[0] - x).powi(2) + (c[1] - y).powi(2) <= shape.radius * shape.radius
            })
            .collect()
    }

    fn cell_at(&self, p: Vec3) -> usize {
        let near = &self.cells_in[self.buckets.index(p[0], p[1])];
        let owner = |mut q: Vec3| {
            q[1] *= self.flattening;
            let mut best = (f64::MAX, 0);
            for &c in near {
                let cell = &self.cells[c as usize];
                let d = sub(q, cell.seed);
                let power = dot(d, d) - cell.weight;
                if power < best.0 {
                    best = (power, c as usize);
                }
            }
            best
        };
        let (power, first) = owner(p);
        if self.suture <= 0.0 {
            return first;
        }
        // Far from every boundary, waviness cannot change the owner.
        let reach = 2.2 * self.suture * self.flattening.max(1.0);
        let flat = [p[0], p[1] * self.flattening, p[2]];
        let inner = near.iter().all(|&c| {
            let cell = &self.cells[c as usize];
            let d = sub(flat, cell.seed);
            let gap = sub(cell.seed, self.cells[first].seed);
            c as usize == first
                || dot(d, d) - cell.weight - power > 2.0 * reach * dot(gap, gap).sqrt()
        });
        if inner {
            return first;
        }
        let s = p.map(|v| v / self.suture_scale);
        let bent: Vec3 = std::array::from_fn(|k| {
            p[k] + self.suture * fractal(s, 4, self.seed ^ (0xC0 + k as u64))
        });
        owner(bent).1
    }

    pub fn locate(&self, p: Vec3) -> Hit {
        self.locate_among(&self.shapes_in[self.buckets.index(p[0], p[1])], p)
    }

    /// Same as [`Self::locate`], testing only the given crystals.
    pub fn locate_among(&self, shapes: &[u32], p: Vec3) -> Hit {
        let (id, zone) = self.first_inside(shapes, p).unwrap_or_else(|| {
            let cell = &self.cells[self.cell_at(p)];
            let d = sub(p, self.grains[cell.grain as usize].center);
            (cell.grain, (dot(d, d).sqrt() / self.grains[cell.grain as usize].size_um).min(1.0))
        });
        let grain = &self.grains[id as usize];
        let material = &self.materials[grain.material];
        let twin = if grain.twinned {
            grain.twin(material.crystal.twinning, grain.to_crystal(p))
        } else {
            0
        };
        // Growth is uneven: thin oscillations over the core-to-rim trend.
        let zone = if material.phase.zoning != 0.0 {
            zone + 0.16 * noise([zone * 14.0, 0.5, 0.5], grain.seed)
        } else {
            0.0
        };
        Hit { grain: id, twin, zone }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bucket lists are a shortcut: the owner must be the one found by testing every cell.
    #[test]
    fn shortcuts_find_the_same_owner_as_an_exhaustive_search() {
        for flattening in [1.0, 1.8] {
            let text = format!(
                "name: t\nmatrix: {{ size_um: 60, size_spread: 1.0, suture_um: 6, \
                 flattening: {flattening} }}\nphases:\n- {{ mineral: quartz, fraction: 1.0 }}\n"
            );
            let rock = Rock::from_yaml(&text).unwrap();
            let block = Block::new(&rock, &Catalog::builtin(), 700.0, 500.0, 30.0, 9).unwrap();
            let mut rng = Rng::new(1);
            for _ in 0..3000 {
                let p = [rng.range(0.0, 700.0), rng.range(0.0, 500.0), rng.range(0.0, 30.0)];
                let s = p.map(|v| v / block.suture_scale);
                let mut q: Vec3 = std::array::from_fn(|k| {
                    p[k] + block.suture * fractal(s, 4, block.seed ^ (0xC0 + k as u64))
                });
                q[1] *= flattening;
                let power = |c: &Cell| {
                    let d = sub(q, c.seed);
                    dot(d, d) - c.weight
                };
                let owner = (0..block.cells.len())
                    .min_by(|&a, &b| power(&block.cells[a]).total_cmp(&power(&block.cells[b])));
                assert_eq!(Some(block.cell_at(p)), owner);
            }
        }
    }
}
