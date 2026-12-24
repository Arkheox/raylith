//! Rock recipe and its 3D grain assembly. Grains are formulas, never meshes: a point asks which
//! grain it belongs to.

use std::cell::Cell;
use std::sync::LazyLock;

use rayon::prelude::*;
use serde::Deserialize;
use thiserror::Error;

use crate::breaks::Breaks;
use crate::catalog::{Catalog, CatalogError};
use crate::crystal::{crystal, optical_axes, Crystal, Exsolution, Twinning, CALCITE_TWIN_POLE};
use crate::math::*;
use crate::optics::{Dispersion, Orientation, Section, Transparent};

/// Index of the epoxy that holds the section and fills pores.
pub const MOUNT_INDEX: f64 = 1.54;
/// Pseudo-mineral: a hole filled with epoxy.
pub const PORE: &str = "pore";
/// Bubble trapped in the resin.
pub const AIR: &str = "air";
/// Volcanic glass: brown, and black between crossed polars.
pub const GLASS: &str = "glass";
/// ESTIMATE: usual values for basaltic glass, not measured on one sample.
const GLASS_INDEX: f64 = 1.59;
/// Blue, green, red.
const GLASS_ABSORPTION_PER_MM: [f64; 3] = [63.0, 50.0, 40.0];
/// Mineral name given to the phases that are pieces of another rock.
pub const FRAGMENT: &str = "fragment";
/// Sides of an angular grain.
const CHIP_SIDES: usize = 13;
/// Directions of those sides, evenly spread.
static CHIP: LazyLock<[Vec3; CHIP_SIDES]> = LazyLock::new(|| {
    std::array::from_fn(|k| {
        let z = 1.0 - (2.0 * k as f64 + 1.0) / CHIP_SIDES as f64;
        let (s, c) = (2.399_963 * k as f64).sin_cos();
        let r = (1.0 - z * z).sqrt();
        [r * c, r * s, z]
    })
});
const ZONES: usize = 48;
/// Depth of the embayments of anhedral grains, relative to their size.
const LOBES: f64 = 0.11;
const LARGEST_PARENT_UM: f64 = 6000.0;
/// Bow of mica sheets, relative to their size.
const CURL: f64 = 0.05;
/// Range of the alpha particles that darken biotite around zircon.
const HALO_UM: f64 = 32.0;
/// Values of [`Hit::twin`] for material of another mineral inside a grain.
const LAMELLA: u8 = 8;
const WORM: u8 = 9;
/// First of the `RIMS` orientations of the mineral that replaces the edges of a grain.
const RIM: u8 = 16;
const RIMS: usize = 6;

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
    /// Lobed and embayed, without faces of its own.
    Anhedral,
    /// Broken chip with flat sides and blunt corners, different for every grain.
    Angular,
}

/// Rock that a phase of fragments comes from.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Source {
    Name(String),
    Recipe(Box<Rock>),
}

impl Source {
    fn rock(&self) -> Result<Rock, RockError> {
        let mut rock = match self {
            Self::Name(name) => Rock::builtin(name)?,
            Self::Recipe(rock) => (**rock).clone(),
        };
        // A piece of rock is taken between the veins.
        let veins: f64 = rock.phases.iter().filter(|p| p.vein).map(|p| p.fraction).sum();
        if veins > 0.0 && veins < 1.0 {
            rock.phases.retain(|p| !p.vein);
            rock.phases.iter_mut().for_each(|p| p.fraction /= 1.0 - veins);
        }
        Ok(rock)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// Left out when the grains are pieces of a rock.
    #[serde(default)]
    pub mineral: String,
    /// Each grain is a piece of this rock: the name of a recipe, or a recipe written in place.
    pub rock: Option<Source>,
    /// Grains keep clear of each other, as sand set in resin.
    #[serde(default)]
    pub loose: bool,
    /// Cuts the whole rock. Left out when the rock is itself broken into fragments.
    #[serde(default)]
    pub vein: bool,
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
    /// White mica flakes in plagioclase, when they differ from the overall alteration.
    pub sericite: Option<f64>,
    /// Holes torn out by polishing, seen in reflected light, 0..1.
    #[serde(default)]
    pub pits: f64,
    /// Share of exsolved lamellae: perthite in potassic feldspar, augite in orthopyroxene.
    pub exsolution: Option<f64>,
    /// Typical width of the twin lamellae. By default it follows the grain size.
    pub twin_width_um: Option<f64>,
    /// How far twin lamellae taper and vanish, 0..1. High in deformed rocks.
    #[serde(default = "default_taper")]
    pub twin_taper: f64,
    /// Worm-like quartz where plagioclase meets potassic feldspar, 0..1.
    #[serde(default)]
    pub myrmekite: f64,
    /// Depth of the embayments of anhedral grains, relative to their size.
    pub lobes: Option<f64>,
    /// Grains less than this apart share one orientation: pieces of a single large crystal.
    pub domain_um: Option<f64>,
    /// Mineral that eats the grain from its edges and cracks.
    pub replaced: Option<Replacement>,
    /// Chance to grow against another clustered crystal, 0..1.
    #[serde(default)]
    pub clustering: f64,
}

/// Reaction rim or alteration.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replacement {
    pub by: String,
    /// Width of the rim. It varies along the edge.
    #[serde(default)]
    pub edge_um: f64,
    /// Width along the fractures of the grain.
    #[serde(default)]
    pub cracks_um: f64,
    /// Share of the edges affected, 0..1.
    #[serde(default = "one")]
    pub share: f64,
}

fn default_taper() -> f64 {
    0.25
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

/// Folds the whole rock after the grains have grown.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fold {
    pub wavelength_um: f64,
    pub amplitude_um: f64,
}

/// Bands where the rock is cracked and crushed.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shear {
    /// Direction of the bands, counted like the angles of the image.
    #[serde(default)]
    pub angle_deg: f64,
    /// Typical distance between two bands.
    pub spacing_um: f64,
    /// 0..1: from cracked to crushed.
    pub crushing: f64,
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
    pub fold: Option<Fold>,
    pub shear: Option<Shear>,
    /// Slope of the foliation in the image.
    #[serde(default)]
    pub tilt_deg: f64,
    /// Brown-stained cracks crossing the grains and specks of dust, 0..1.
    #[serde(default)]
    pub weathering: f64,
    /// Dark open cracks, bundled as in a strained rock, 0..1.
    #[serde(default)]
    pub cracking: f64,
    /// Long, nearly straight breaks that run through several grains, 0..1.
    #[serde(default)]
    pub breaks: f64,
    /// Contacts turned into seams of short dark cracks and powder, wide here and closed there, 0..1.
    #[serde(default)]
    pub crushing: f64,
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
    "lithic_sandstone",
    "foliated_gabbro",
    "marble",
    "mica_schist",
    "quartzite",
    "sand",
    "sandstone",
    "sulfide_ore",
    "muscovite_schist",
    "tholeiitic_basalt"
);

impl Rock {
    pub fn from_yaml(text: &str) -> Result<Self, RockError> {
        let mut rock: Self = yaml_serde::from_str(text)?;
        for p in &mut rock.phases {
            if p.mineral.is_empty() == p.rock.is_none() {
                return Err(RockError::Recipe("a phase needs either a mineral or a rock".into()));
            }
            if let Some(source) = &mut p.rock {
                p.mineral = FRAGMENT.into();
                if let Source::Recipe(inner) = source {
                    for q in &mut inner.phases {
                        if q.mineral.is_empty() && q.rock.is_some() {
                            q.mineral = FRAGMENT.into();
                        }
                    }
                }
            }
        }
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
        let shares = [self.weathering, self.cracking, self.breaks, self.crushing];
        if !shares.iter().all(|v| (0.0..=1.0).contains(v)) {
            return fail(
                "weathering, cracking, breaks and crushing must be between 0 and 1".into(),
            );
        }
        if let Some(f) = self.fold {
            if !positive(f.wavelength_um) || !zero_or_more(f.amplitude_um) {
                return fail("fold sizes must be positive".into());
            }
        }
        if let Some(s) = self.shear {
            if !positive(s.spacing_um) || !(0.0..=1.0).contains(&s.crushing) {
                return fail("shear needs a positive spacing and a crushing in 0..1".into());
            }
        }
        if !self.tilt_deg.is_finite() || self.shear.is_some_and(|s| !s.angle_deg.is_finite()) {
            return fail("angles must be finite".into());
        }
        for p in &self.phases {
            let shares = [
                p.fraction,
                p.alignment,
                p.alteration,
                p.fractures.unwrap_or(0.0),
                p.exsolution.unwrap_or(0.0),
                p.sericite.unwrap_or(0.0),
                p.pits,
                p.twin_taper,
                p.myrmekite,
                p.clustering,
                p.lobes.unwrap_or(0.0),
                p.replaced.as_ref().map_or(0.0, |r| r.share),
            ];
            if shares.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return fail(format!("{}: shares must be between 0 and 1", p.mineral));
            }
            if let Some(source) = &p.rock {
                if p.habit == Habit::Matrix {
                    return fail("fragments of rock need a habit of their own".into());
                }
                let inner = source.rock()?;
                if inner.phases.iter().any(|q| q.rock.is_some()) {
                    return fail(format!("{}: fragments cannot hold fragments", inner.name));
                }
                inner.check()?;
            }
            if let Some(r) = &p.replaced {
                if !zero_or_more(r.edge_um) || !zero_or_more(r.cracks_um) || p.rock.is_some() {
                    return fail(format!("{}: replacement widths must be zero or more", p.mineral));
                }
            }
            if p.domain_um.is_some_and(|d| !positive(d)) {
                return fail(format!("{}: domain_um must be positive", p.mineral));
            }
            if p.twin_width_um.is_some_and(|w| !positive(w)) {
                return fail(format!("{}: twin width must be positive", p.mineral));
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
    /// Linear colours for light vibrating across the axis of the crystal, then along it.
    pub reflectance: Option<[[f64; 3]; 2]>,
    pub crystal: Crystal,
    lamella: Option<(Exsolution, Transparent)>,
    worm: Option<Transparent>,
    /// Replacing mineral, and its rank among the materials.
    rim: Option<(usize, Option<Transparent>)>,
    tilt: f64,
    seed: u64,
    /// Rock that the grains are pieces of.
    inside: Option<Box<Block>>,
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

impl State {
    fn new(optics: &Transparent, axes: &Mat3) -> Self {
        let s = Section::new(optics, &Orientation(*axes), 589.3);
        Self {
            angle: s.slow_angle as f32,
            n_slow: s.n_slow as f32,
            n_fast: s.n_fast as f32,
            absorption_slow: s.absorption_slow_per_mm.map(|v| v as f32),
            absorption_fast: s.absorption_fast_per_mm.map(|v| v as f32),
        }
    }
}

/// Where a fragment was taken in its parent rock.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    /// Number of its first inner grain, unique in the section.
    pub(crate) first: u32,
    origin: [f64; 2],
    /// Rotation about the light path.
    pub turn: f64,
}

#[derive(Clone, Debug)]
pub struct Grain {
    pub material: usize,
    pub center: Vec3,
    /// Crystal frame to microscope frame.
    pub rotation: Mat3,
    pub size_um: f64,
    pub seed: u64,
    pub piece: Option<Piece>,
    /// Fragment that holds this grain.
    pub parent: Option<u32>,
    twinned: bool,
    lamella_um: f64,
    lamella: Option<State>,
    worm: Option<State>,
    /// Orientations of the replacing mineral.
    rims: Vec<State>,
    /// Curvature of mica sheets.
    curl: Option<Curl>,
    /// `ZONES` compositions times 4 twin states; a single entry when nothing varies.
    states: Vec<State>,
}

#[derive(Clone, Copy, Debug)]
struct Curl {
    /// Pole of the sheets, and two directions in them.
    frame: [Vec3; 3],
    height: f64,
    scale: f64,
    seed: u64,
}

impl Curl {
    fn shift(&self, q: Vec3) -> f64 {
        let [_, u, v] = self.frame;
        let p = [dot(q, u) / self.scale, dot(q, v) / self.scale, 0.5];
        self.height * noise(p, self.seed)
    }
}

#[derive(Debug)]
struct Shape {
    grain: u32,
    radius: f64,
}

#[derive(Debug)]
struct Seed {
    seed: Vec3,
    weight: f64,
    grain: u32,
}

/// Uniform buckets in the plane of the section.
#[derive(Debug)]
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
#[derive(Debug)]
pub struct Block {
    pub materials: Vec<Material>,
    pub grains: Vec<Grain>,
    pub thickness_um: f64,
    shapes: Vec<Shape>,
    cells: Vec<Seed>,
    buckets: Buckets,
    shapes_in: Vec<Vec<u32>>,
    zircons_in: Vec<Vec<u32>>,
    cells_in: Vec<Vec<u32>>,
    suture: f64,
    suture_scale: f64,
    side: f64,
    flattening: f64,
    seed: u64,
    pub breaks: Option<Breaks>,
}

/// Turns in which the rounded grains of a rock are placed.
const TURNS: usize = 6;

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
        if matches!(phase.habit, Habit::Crystal | Habit::Anhedral) {
            let radius = corner_radius(&crystal.faces, phase.stretch);
            for face in &mut crystal.faces {
                face.1 *= 0.5 / radius;
            }
        }
        let narrowest = phase.stretch.iter().copied().fold(f64::MAX, f64::min);
        let closest_face = narrowest
            * match phase.habit {
                Habit::Rounded => 0.35,
                Habit::Angular => 0.18,
                _ => crystal.faces.iter().map(|f| f.1).fold(f64::MAX, f64::min),
            };
        let filling = match name {
            PORE | FRAGMENT => Some((MOUNT_INDEX, [0.0; 3])),
            AIR => Some((1.0, [0.0; 3])),
            GLASS => Some((GLASS_INDEX, GLASS_ABSORPTION_PER_MM)),
            _ => None,
        };
        if let Some((index, absorption)) = filling {
            crystal.fractures = 0.0;
            crystal.undulose_deg = 0.0;
            let optics = Transparent {
                indices: [Dispersion::Constant(index); 3],
                absorption_per_mm: [absorption; 3],
            };
            let (optics, reflectance, composition) = (Some(optics), None, None);
            return Ok(Self {
                phase: phase.clone(),
                optics,
                reflectance,
                crystal,
                lamella: None,
                worm: None,
                rim: None,
                tilt: 0.0,
                seed: 0,
                inside: None,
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
        let lamella = match crystal.exsolution {
            Some(mut e) => {
                e.share = phase.exsolution.unwrap_or(e.share);
                let guest = catalog.transparent(e.mineral, e.composition)?;
                (e.share > 0.0).then_some((e, guest))
            }
            None => None,
        };
        let worm =
            if phase.myrmekite > 0.0 { Some(catalog.transparent("quartz", None)?) } else { None };
        Ok(Self {
            phase: phase.clone(),
            optics,
            lamella,
            worm,
            rim: None,
            tilt: 0.0,
            seed: 0,
            inside: None,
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
        let rotation = self.orientation(center, rng);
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
                let optics = if composition.is_none() {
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
                    states.push(State::new(&optics, &mul(&r, &axes)));
                }
            }
        }
        let lamella_um = match self.crystal.twinning {
            Twinning::Tartan => rng.range(5.0, 9.0),
            Twinning::Lamellar100 => size_um * rng.range(0.15, 0.4),
            _ => {
                self.phase.twin_width_um.unwrap_or((size_um * 0.013).clamp(2.5, 20.0))
                    * (0.45 * rng.normal()).exp()
            }
        };
        // Lamellae share the lattice of their host; the quartz of myrmekite does not.
        let lamella = self.lamella.as_ref().map(|(e, optics)| {
            let axes = optical_axes(e.mineral, e.composition.unwrap_or(0.5));
            State::new(optics, &mul(&rotation, &axes))
        });
        let worm = self.worm.as_ref().map(|optics| State::new(optics, &rng.rotation()));
        let seed = rng.next_u64();
        let rims = match &self.rim {
            Some((_, Some(optics))) => {
                // Amphibole inherits the lattice of the pyroxene it replaces, more or less.
                let axes = self.phase.replaced.as_ref().map(|r| optical_axes(&r.by, 0.5));
                let axes = axes.expect("replacing mineral");
                (0..RIMS)
                    .map(|k| {
                        let inherits = k < 4 && self.optics.is_some();
                        let wobble = crate::math::rotation(rng.direction(), 0.12 * rng.normal());
                        let r = if inherits { mul(&wobble, &rotation) } else { rng.rotation() };
                        State::new(optics, &mul(&r, &axes))
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let curl = (self.crystal.mottling_deg > 0.0).then(|| {
            let pole = self.crystal.faces[0].0;
            let u = normalize(cross([0.0, 1.0, 0.0], pole));
            let height = CURL * size_um * rng.normal().clamp(-2.0, 2.0);
            Curl { frame: [pole, u, cross(pole, u)], height, scale: 0.6 * size_um, seed }
        });
        Ok(Grain {
            rims,
            curl,
            material,
            center,
            rotation,
            size_um,
            seed,
            piece: None,
            parent: None,
            twinned,
            lamella_um,
            lamella,
            worm,
            states,
        })
    }

    fn orientation(&self, center: Vec3, rng: &mut Rng) -> Mat3 {
        let Some(domain) = self.phase.domain_um else { return self.free_orientation(rng) };
        // Uneven domains: the place is warped before looking up its cell.
        let warped: Vec3 = std::array::from_fn(|k| {
            let bend = noise(center.map(|c| c / domain), 0xD0 + k as u64);
            // Offset: the corner of the block must not be the corner of a domain.
            center[k] / domain + 0.5 * bend + 0.2 + 0.6 * unit(hash(self.seed ^ k as u64))
        });
        let cell = [warped[0].floor() as i64, warped[1].floor() as i64, 0];
        let shared = self.free_orientation(&mut Rng::new(hash_cell(cell, self.seed)));
        mul(&rotation(rng.direction(), 0.03 * rng.normal()), &shared)
    }

    fn free_orientation(&self, rng: &mut Rng) -> Mat3 {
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
        let flat = mul(&tilt, &mul(&spin, &mul(&to, &transposed)));
        mul(&rotation([0.0, 0.0, 1.0], self.tilt), &flat)
    }

    fn lobes(&self) -> f64 {
        self.phase.lobes.unwrap_or(LOBES)
    }

    fn roughness(&self, size_um: f64) -> f64 {
        // Mica sheets keep their edges: only their ends are ragged.
        if self.phase.habit == Habit::Anhedral && self.crystal.mottling_deg <= 0.0 {
            self.phase.roughness_um.max(self.lobes() * size_um)
        } else {
            self.phase.roughness_um
        }
    }

    /// Mica sheets thin out towards their ends, some more than others. `q` is relative to the size.
    fn lens(&self, mut q: Vec3, seed: u64) -> Vec3 {
        if self.crystal.mottling_deg > 0.0 {
            // Most sheets wedge out to a thin edge, a few end squarely.
            let r = q[0].hypot(q[1]) / 0.57;
            let blunt = 1.0 + 2.6 * unit(hash(seed ^ 0x1E45)).powi(2);
            q[2] /= (1.0 - r.powf(blunt)).max(0.06);
        }
        q
    }

    /// Signed distance to the ideal surface, in micrometres: negative inside, never overestimated.
    fn beyond(&self, p: Vec3, size_um: f64, seed: u64) -> f64 {
        if matches!(self.phase.habit, Habit::Rounded | Habit::Angular) {
            return (self.depth(p, size_um, seed) - 1.0) * size_um * self.closest_face;
        }
        let stretch = self.phase.stretch;
        let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * stretch[k]));
        let q = self.lens(q, seed);
        let signed =
            self.crystal.faces.iter().fold(f64::MIN, |m: f64, (n, d)| m.max(dot(*n, q) - d));
        signed * size_um * stretch[0].min(stretch[1]).min(stretch[2])
    }

    /// Rank of the material met at a hit: the grain's own, or the mineral that replaces it.
    pub fn rank(&self, grain: &Grain, twin: u8) -> usize {
        self.rim.as_ref().filter(|_| twin >= RIM).map_or(grain.material, |r| r.0)
    }

    /// Nearest irregular fracture: distance, its pole in the microscope frame, its name.
    pub fn fracture(&self, grain: &Grain, q: Vec3) -> (f64, Vec3, u64) {
        let scale = (grain.size_um * self.crystal.fracture_spacing).clamp(25.0, 130.0);
        self.network(grain, q, scale, 0.16, grain.seed ^ 0xF1)
    }

    pub fn network(
        &self,
        grain: &Grain,
        q: Vec3,
        scale: f64,
        bend: f64,
        seed: u64,
    ) -> (f64, Vec3, u64) {
        let warp: Vec3 = std::array::from_fn(|k| {
            q[k] / scale + bend * fractal(q.map(|v| 2.2 * v / scale), 2, seed ^ (k as u64 + 1))
        });
        let (distance, normal, name) = nearest_edge(warp, seed);
        (distance * scale, apply(&grain.rotation, normal), name)
    }

    /// Below 1 inside the ideal shape, growing from centre to rim. `p` is in the crystal frame.
    fn depth(&self, p: Vec3, size_um: f64, seed: u64) -> f64 {
        let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * self.phase.stretch[k]));
        if self.phase.habit == Habit::Rounded {
            let r = dot(q, q).sqrt();
            if self.phase.mineral == AIR {
                return 2.0 * r;
            }
            let direction = q.map(|v| 1.3 * v / r.max(1e-9) + 40.0);
            return 2.0 * r / (1.0 + 0.28 * noise(direction, seed));
        }
        if self.phase.habit == Habit::Angular {
            // A ball cut by planes spread around it, each at its own distance. A norm rather than
            // the largest value blunts the corners.
            let blunt = |v: f64| v.max(0.0).powi(20);
            // Some are splinters: never longer than the phase allows, but thinner.
            let thin = |k: u64| 1.0 + 1.1 * unit(hash(seed ^ (0x5B1 + k))).powi(2);
            let q = [q[0], q[1] * thin(1), q[2] * thin(2)];
            let ball = blunt(2.0 * dot(q, q).sqrt());
            let mut sides = 0.0;
            for (k, n) in CHIP.iter().enumerate() {
                let d = 0.24 + 0.32 * unit(hash(seed ^ (0xC41F + k as u64)));
                sides += blunt(dot(*n, q) / d);
            }
            return (ball + sides).powf(0.05);
        }
        let q = self.lens(q, seed);
        self.crystal.faces.iter().fold(0.0, |m: f64, (n, d)| m.max(dot(*n, q) / d))
    }
}

impl Grain {
    pub fn to_crystal(&self, p: Vec3) -> Vec3 {
        let mut q = apply_inverse(&self.rotation, sub(p, self.center));
        if let Some(curl) = &self.curl {
            let shift = curl.shift(q);
            for (v, n) in q.iter_mut().zip(curl.frame[0]) {
                *v += shift * n;
            }
        }
        q
    }

    /// Turn of a curved mica about the light path, radians.
    pub fn curvature(&self, p: Vec3) -> f64 {
        let Some(curl) = &self.curl else { return 0.0 };
        let q = apply_inverse(&self.rotation, sub(p, self.center));
        let [pole, u, v] = curl.frame;
        let step = |d: Vec3| -> f64 {
            let ahead = curl.shift(std::array::from_fn(|k| q[k] + d[k]));
            let behind = curl.shift(std::array::from_fn(|k| q[k] - d[k]));
            0.5 * (ahead - behind)
        };
        let (du, dv) = (step(u), step(v));
        let slope: Vec3 = std::array::from_fn(|k| du * u[k] + dv * v[k]);
        apply(&self.rotation, cross(pole, slope))[2]
    }

    /// `None` where the light is stopped.
    pub fn state(&self, zone: f64, twin: u8) -> Option<State> {
        match (twin, self.lamella, self.worm) {
            (LAMELLA, Some(s), _) | (WORM, _, Some(s)) => return Some(s),
            (RIM.., ..) => return self.rims.get(usize::from(twin - RIM)).copied(),
            _ => {}
        }
        let twins = if self.twinned { 4 } else { 1 };
        let zones = self.states.len() / twins;
        if zones == 0 {
            return None;
        }
        let z = (zone.clamp(0.0, 1.0) * (zones - 1) as f64).round() as usize;
        Some(self.states[z * twins + usize::from(twin) % twins])
    }

    pub fn is_opaque(&self) -> bool {
        self.states.is_empty()
    }

    /// Which twin individual a point (crystal frame) belongs to.
    pub fn twin(&self, twinning: Twinning, taper: f64, q: Vec3) -> u8 {
        if !self.twinned {
            return 0;
        }
        let fade = if taper > 0.0 {
            // Past 0.5 either way, one individual fills the whole lamella pair.
            let s = 0.28 * self.size_um;
            1.5 * taper * fractal(q.map(|v| v / s), 2, self.seed ^ 0x7A)
        } else {
            0.0
        };
        // Lamellae of uneven width: parity of an irregular ladder of planes.
        let ladder = |s: f64, width: f64, seed: u64| {
            // Crowded here, spread out there.
            let s = s / width;
            let s = s + 1.6 * noise([s / 5.0, 0.7, 0.3], seed ^ 13);
            let k = s.floor();
            // Few lamellae of medium width: mostly thin ones next to wide ones.
            let u = unit(hash_cell([k as i64, 0, 0], seed));
            let split = if u < 0.6 { 0.08 + 0.5 * u } else { 0.4 + 0.55 * u };
            // Some stop inside the crystal.
            let l = 0.42 * self.size_um;
            if noise([q[0] / l, q[2] / l, k * 3.7], seed ^ 17) > 0.34 {
                return 0;
            }
            let wide = noise([s / 9.0, 0.3, 0.7], seed ^ 3);
            // A slow modulation makes one individual dominate in places.
            u8::from(s - k < (split + 0.8 * wide + fade).clamp(0.0, 1.0))
        };
        match twinning {
            Twinning::None => 0,
            Twinning::Albite => {
                let sets = hash(self.seed) % 10;
                // Lamellae pinch out along their length.
                let bend = 0.6 * noise(q.map(|v| v / (self.size_um * 0.3)), self.seed ^ 5);
                let mut albite = ladder(q[1] + bend, self.lamella_um, self.seed);
                // Pericline lamellae cross the others in patches of some crystals.
                if hash(self.seed ^ 0x9E1) % 10 < 3 {
                    let l = 0.35 * self.size_um;
                    if noise(q.map(|v| v / l), self.seed ^ 0x9E3) > 0.16 {
                        // Much thinner than the others, or both sets would draw a chessboard.
                        let across = 0.96 * q[2] + 0.28 * q[0];
                        albite ^= ladder(across + bend, 0.3 * self.lamella_um, self.seed ^ 0x9E5);
                    }
                }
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
            Twinning::Lamellar100 => ladder(q[0], self.lamella_um, self.seed),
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

/// A crystal close to a vertical ray, with its outline there once it has been needed.
pub struct Near {
    shape: u32,
    outline: Cell<Option<Vec3>>,
}

fn sheet_ends(q: Vec3, rough: f64, seed: u64) -> Vec3 {
    let sheet = [q[0] / 60.0, q[1] / 60.0, q[2] / 8.0];
    let coarse = q.map(|v| v / 45.0);
    let end = |seed: u64| rough * (1.2 * noise(sheet, seed) + 1.6 * noise(coarse, seed ^ 8));
    [end(seed), end(seed ^ 1), 0.0]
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
        let mut materials =
            rock.phases.iter().map(|p| Material::new(p, catalog)).collect::<Result<Vec<_>, _>>()?;
        for m in 0..materials.len() {
            materials[m].tilt = rock.tilt_deg.to_radians();
            materials[m].seed = hash(seed ^ 0xD0);
            let Some(r) = materials[m].phase.replaced.clone() else { continue };
            // The replacing mineral is a material of its own, never placed as grains.
            let mut phase = materials[m].phase.clone();
            (phase.mineral, phase.fraction, phase.habit) = (r.by, 0.0, Habit::Crystal);
            (phase.replaced, phase.composition, phase.myrmekite) = (None, None, 0.0);
            let rim = Material::new(&phase, catalog)?;
            materials[m].rim = Some((materials.len(), rim.optics));
            materials.push(rim);
        }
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
            zircons_in: vec![Vec::new(); count],
            cells_in: Vec::new(),
            buckets,
            suture: rock.matrix.suture_um,
            suture_scale: (rock.matrix.size_um * 0.35).max(8.0),
            side: width_um,
            flattening: rock.matrix.flattening,
            seed,
            breaks: Breaks::new(rock.breaks, seed),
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
        let extent = [width_um, height_um];
        let target = |block: &Self, m: usize| block.materials[m].phase.fraction * probes as f64;
        let rounded: Vec<usize> = (0..block.materials.len())
            .filter(|&m| block.materials[m].phase.habit == Habit::Rounded)
            .filter(|&m| !block.materials[m].phase.loose && block.materials[m].phase.fraction > 0.0)
            .collect();
        for m in 0..block.materials.len() {
            if block.materials[m].phase.habit == Habit::Matrix {
                continue;
            }
            if rounded.len() < 2 || !rounded.contains(&m) {
                let count = target(&block, m).round() as usize;
                block.place_crystals(m, extent, count, &mut free, &mut rng, catalog)?;
                continue;
            }
            if m != rounded[0] {
                continue;
            }
            // Rounded grains share their contacts, whatever their mineral: each takes a little from
            // those already there. All kinds grow together, and are counted again after each turn.
            let points: Vec<Vec3> = free.iter().flatten().copied().collect();
            let mut held = vec![0usize; block.materials.len()];
            for turn in 1..=TURNS {
                for &k in &rounded {
                    let wanted = target(&block, k) * turn as f64 / TURNS as f64;
                    let missing = (wanted - held[k] as f64).max(0.0).round() as usize;
                    block.place_crystals(k, extent, missing, &mut free, &mut rng, catalog)?;
                }
                held = block.count_crystals(&points);
            }
        }
        block.fill_matrix(rock, [width_um, height_um], probes, &free, &mut rng, catalog)?;
        block.take_fragments(catalog, &mut rng)?;
        Ok(block)
    }

    /// One block of each parent rock, and a random place in it for every fragment.
    fn take_fragments(&mut self, catalog: &Catalog, rng: &mut Rng) -> Result<(), RockError> {
        let mut first = self.grains.len() as u64;
        for m in 0..self.materials.len() {
            let Some(source) = &self.materials[m].phase.rock else { continue };
            let rock = source.rock()?;
            let mut pieces: Vec<(u32, f64)> = Vec::new();
            for shape in &self.shapes {
                if self.grains[shape.grain as usize].material == m {
                    pieces.push((shape.grain, shape.radius));
                }
            }
            let reach = pieces.iter().map(|p| p.1).fold(100.0, f64::max);
            let coarsest =
                rock.phases.iter().map(|p| p.size_um).fold(rock.matrix.size_um, f64::max);
            // Long fragments, such as veins, repeat their parent rock.
            let side = (2.0 * reach + f64::max(2.0 * reach, 2.0 * coarsest)).min(LARGEST_PARENT_UM);
            let inside = Self::new(&rock, catalog, side, side, self.thickness_um, rng.next_u64())?;
            for (grain, radius) in pieces {
                let margin = radius.min(0.5 * side);
                let at = [0; 2].map(|_| rng.range(margin, side - margin));
                let turn = rng.range(0.0, std::f64::consts::TAU);
                self.grains[grain as usize].piece =
                    Some(Piece { first: first as u32, origin: at, turn });
                first += inside.grains.len() as u64;
            }
            self.materials[m].inside = Some(Box::new(inside));
        }
        if first > u64::from(u32::MAX - 1) {
            return Err(RockError::Recipe("too many fragments: cut a smaller section".into()));
        }
        Ok(())
    }

    /// Parent rock of a fragment, and the same point there.
    pub fn enter(&self, fragment: u32, p: Vec3) -> Option<(&Self, Piece, Vec3)> {
        let grain = &self.grains[fragment as usize];
        let piece = grain.piece?;
        let inside = self.materials[grain.material].inside.as_ref()?;
        let (s, c) = piece.turn.sin_cos();
        let (x, y) = (p[0] - grain.center[0], p[1] - grain.center[1]);
        let wrap = |v: f64| v.rem_euclid(inside.side);
        let q =
            [wrap(piece.origin[0] + c * x + s * y), wrap(piece.origin[1] - s * x + c * y), p[2]];
        Some((inside, piece, q))
    }

    /// Replaces the numbers of the inner grains in use by those of real grains of this block, and
    /// drops the parent rocks. `ids` must be sorted. Returns the new number of each, and how far
    /// its materials moved.
    pub fn adopt(&mut self, ids: &[u32]) -> Vec<(u32, u16)> {
        // Materials of the parent rocks come after those of the recipe.
        let mut parents = Vec::new();
        for m in 0..self.materials.len() {
            if let Some(mut inside) = self.materials[m].inside.take() {
                let shift = self.materials.len();
                self.materials.append(&mut inside.materials);
                parents.push((m, shift, inside));
            }
        }
        let mut pieces: Vec<(u32, u32, usize)> = Vec::new();
        for (g, grain) in self.grains.iter().enumerate() {
            if let Some(piece) = grain.piece {
                let parent = parents.iter().position(|p| p.0 == grain.material).expect("parent");
                pieces.push((piece.first, g as u32, parent));
            }
        }
        pieces.sort_unstable();
        ids.iter()
            .map(|&id| {
                let (first, fragment, parent) = pieces[pieces.partition_point(|p| p.0 <= id) - 1];
                let (_, shift, inside) = &parents[parent];
                let mut grain = inside.grains[(id - first) as usize].clone();
                grain.material += shift;
                grain.parent = Some(fragment);
                self.grains.push(grain);
                (self.grains.len() as u32 - 1, *shift as u16)
            })
            .collect()
    }

    /// Mean number of crystals and matrix cells to test per bucket: the cost of a lookup.
    pub fn density(&self) -> (f64, f64) {
        let mean = |v: &[Vec<u32>]| v.iter().map(Vec::len).sum::<usize>() as f64 / v.len() as f64;
        (mean(&self.shapes_in), mean(&self.cells_in))
    }

    /// Number of points held by the crystals of each material.
    fn count_crystals(&self, points: &[Vec3]) -> Vec<usize> {
        let mut held = vec![0; self.materials.len()];
        for &p in points {
            if let Some((id, ..)) = self.crystal_among(&self.crystals_near(p[0], p[1]), p) {
                held[self.grains[id as usize].material] += 1;
            }
        }
        held
    }

    /// Adds crystals of one phase until they hold `target` more probe points.
    fn place_crystals(
        &mut self,
        m: usize,
        [width, height]: [f64; 2],
        target: usize,
        free: &mut [Vec<Vec3>],
        rng: &mut Rng,
        catalog: &Catalog,
    ) -> Result<(), RockError> {
        let phase = self.materials[m].phase.clone();
        let mut taken = 0;
        let mut misses = 0;
        // Clustered crystals of the earlier phases.
        let clustered =
            |g: u32| self.materials[self.grains[g as usize].material].phase.clustering > 0.0;
        let mut hosts: Vec<u32> = (0..self.shapes.len() as u32)
            .filter(|&id| phase.clustering > 0.0 && clustered(self.shapes[id as usize].grain))
            .collect();
        while taken < target && misses < 20_000 {
            let spread = phase.size_spread;
            let size = phase.size_um * (spread * rng.normal().clamp(-2.5, 2.5)).exp();
            let longest = phase.stretch.iter().copied().fold(0.0, f64::max);
            let reach = match phase.habit {
                Habit::Rounded => 0.5 * size * longest * 1.3,
                _ => 0.5 * size,
            };
            let material = &self.materials[m];
            let anhedral = phase.habit == Habit::Anhedral;
            let lobes = if anhedral { 1.8 * material.lobes() * size } else { 0.0 };
            let curl = if material.crystal.mottling_deg > 0.0 { 2.0 * CURL * size } else { 0.0 };
            let radius = reach + (3.0 * phase.roughness_um).max(lobes) + curl;
            let mut center = [
                rng.range(-radius, width + radius),
                rng.range(-radius, height + radius),
                rng.range(-radius, self.thickness_um + radius),
            ];
            if !hosts.is_empty() && rng.uniform() < phase.clustering {
                let host = &self.shapes[hosts[rng.next_u64() as usize % hosts.len()] as usize];
                let from = self.grains[host.grain as usize].center;
                let (s, c) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
                let gap = rng.range(0.45, 0.85) * (host.radius + radius);
                center =
                    [from[0] + gap * c, from[1] + gap * s, from[2] + 0.3 * radius * rng.normal()];
            }
            // Growing inside an earlier crystal is not possible.
            if self.shape_at(center).is_some() {
                misses += 1;
                continue;
            }
            let grain = self.materials[m].grain(m, center, size, rng, catalog)?;
            if phase.loose && self.touches(&grain, radius, rng) {
                misses += 1;
                continue;
            }
            let mut claimed = 0;
            for b in self.buckets.covering(center[0], center[1], radius) {
                free[b].retain(|&p| {
                    let inside = self.inside(&grain, radius, p, &Cell::new(None)).is_some();
                    claimed += usize::from(inside);
                    !inside
                });
            }
            misses = if claimed == 0 { misses + 1 } else { 0 };
            taken += claimed;
            let id = self.shapes.len() as u32;
            if phase.clustering > 0.0 && claimed > 0 {
                hosts.push(id);
            }
            let zircon = phase.mineral == "zircon";
            let halo = if zircon { HALO_UM } else { 0.0 };
            for b in self.buckets.covering(center[0], center[1], radius + halo) {
                self.shapes_in[b].push(id);
                if zircon {
                    self.zircons_in[b].push(id);
                }
            }
            self.shapes.push(Shape { grain: self.grains.len() as u32, radius });
            self.grains.push(grain);
        }
        Ok(())
    }

    /// Tests points taken at random in the grain against the crystals already there.
    fn touches(&self, grain: &Grain, radius: f64, rng: &mut Rng) -> bool {
        (0..240).any(|_| {
            let (sin, cos) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
            let r = radius * rng.uniform().sqrt();
            let z = rng.range(0.0, self.thickness_um);
            let p = [grain.center[0] + r * cos, grain.center[1] + r * sin, z];
            // A little beyond the outline, so that some resin remains between the grains.
            let beyond: Vec3 = [p[0] + 0.12 * r * cos, p[1] + 0.12 * r * sin, z];
            self.inside(grain, radius, p, &Cell::new(None)).is_some()
                && (self.shape_at(p).is_some() || self.shape_at(beyond).is_some())
        })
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
                    self.cells.push(Seed { seed, weight, grain: u32::MAX });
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
                let near = |c: &Seed| -> f64 {
                    (0..3)
                        .map(|a| (low[a] - c.seed[a]).max(c.seed[a] - high[a]).max(0.0).powi(2))
                        .sum::<f64>()
                        - c.weight
                };
                let far = |c: &Seed| -> f64 {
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
        let wanted = missing.clone();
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
                let mut pick = rng.uniform() * wanted.iter().sum::<f64>();
                let chosen = wanted.iter().position(|v| {
                    pick -= v;
                    pick < 0.0
                });
                let m = phases[chosen.unwrap_or(phases.len() - 1)];
                self.add_matrix_grain(c, m, h, rng, catalog)?;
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

    /// Depth (0 core, 1 rim) and distance to the edge if the point is inside the crystal. `outline` keeps the waviness of
    /// the outline, the same at every depth of the section.
    fn inside(
        &self,
        grain: &Grain,
        radius: f64,
        p: Vec3,
        outline: &Cell<Option<Vec3>>,
    ) -> Option<(f64, f64)> {
        let d = sub(p, grain.center);
        if dot(d, d) > radius * radius {
            return None;
        }
        let material = &self.materials[grain.material];
        let q = grain.to_crystal(p);
        // Mica sheets end raggedly, each at its own length.
        let ragged = material.crystal.mottling_deg > 0.0;
        let rough = material.roughness(grain.size_um);
        let reach = 2.5 * rough * if ragged { 3.0 } else { 1.0 };
        let beyond = material.beyond(q, grain.size_um, grain.seed);
        if beyond > reach || (rough <= 0.0 && beyond >= 0.0) {
            return None;
        }
        let depth = material.depth(q, grain.size_um, grain.seed);
        if beyond < -reach {
            return Some((depth, -beyond));
        }
        let shift = outline.get().unwrap_or_else(|| {
            let shift = self.waviness(grain, material, [p[0], p[1], 0.5 * self.thickness_um]);
            outline.set(Some(shift));
            shift
        });
        let q = std::array::from_fn(|k| q[k] + shift[k]);
        let ragged_edge = if ragged { sheet_ends(q, rough, grain.seed) } else { [0.0; 3] };
        let q = std::array::from_fn(|k| q[k] + ragged_edge[k]);
        let beyond = material.beyond(q, grain.size_um, grain.seed);
        (beyond < 0.0).then_some((depth.min(1.0), -beyond))
    }

    fn waviness(&self, grain: &Grain, material: &Material, p: Vec3) -> Vec3 {
        let rough = material.roughness(grain.size_um);
        if material.crystal.mottling_deg > 0.0 {
            return [0.0; 3];
        }
        if material.phase.vein {
            // A vein opens along earlier breaks: straight stretches joined by sharp jogs.
            let q = grain.to_crystal(p);
            let jog = |scale: f64, k: u64| {
                let t = q[0] / scale + 0.4 * q[2] / scale;
                let (i, f) = (t.floor() as i64, t - t.floor());
                let draw = |i: i64, m: i64| unit(hash_cell([i, m, 9], grain.seed ^ k));
                let (start, long) = (0.6 * draw(i, 1), 0.1 + 0.3 * draw(i, 2));
                let step = ((f - start) / long).clamp(0.0, 1.0);
                2.0 * (draw(i, 0) + (draw(i + 1, 0) - draw(i, 0)) * step) - 1.0
            };
            let fine = 9.0 * fractal(p.map(|c| c / 45.0), 3, grain.seed ^ 3);
            return [0.0, rough * (jog(1100.0, 1) + 0.16 * jog(210.0, 2)) + fine, 0.0];
        }
        let (scale, octaves) = if material.phase.habit == Habit::Anhedral {
            (0.3 * grain.size_um, 5)
        } else {
            ((0.16 * grain.size_um).max(3.0 * rough), 3)
        };
        // Straight on one side, jagged on another.
        let side = noise(p.map(|c| c / (0.6 * grain.size_um)), grain.seed ^ 9);
        let rough = rough * (0.4 + 1.0 * smoothstep(-0.35, 0.4, side));
        std::array::from_fn(|k| {
            rough * fractal(p.map(|c| c / scale), octaves, grain.seed ^ k as u64)
        })
    }

    fn shape_at(&self, p: Vec3) -> Option<u32> {
        self.shapes_in[self.buckets.index(p[0], p[1])].iter().copied().find(|&id| {
            let shape = &self.shapes[id as usize];
            let grain = &self.grains[shape.grain as usize];
            self.inside(grain, shape.radius, p, &Cell::new(None)).is_some()
        })
    }

    /// Crystals that a vertical ray at (x, y) may meet, first grown first.
    pub fn crystals_near(&self, x: f64, y: f64) -> Vec<Near> {
        self.shapes_in[self.buckets.index(x, y)]
            .iter()
            .filter(|&&id| {
                let shape = &self.shapes[id as usize];
                let c = self.grains[shape.grain as usize].center;
                (c[0] - x).powi(2) + (c[1] - y).powi(2) <= shape.radius * shape.radius
            })
            .map(|&shape| Near { shape, outline: Cell::new(None) })
            .collect()
    }

    /// Radiation damage around zircons, 0..1.
    pub fn halo(&self, p: Vec3) -> f64 {
        self.zircons_in[self.buckets.index(p[0], p[1])]
            .iter()
            .map(|&id| {
                let grain = &self.grains[self.shapes[id as usize].grain as usize];
                let d = sub(p, grain.center);
                // Rough distance to the surface of the zircon.
                let gap = dot(d, d).sqrt() - 0.3 * grain.size_um;
                1.0 - smoothstep(0.55 * HALO_UM, 0.95 * HALO_UM, gap)
            })
            .fold(0.0, f64::max)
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

    /// Distance from a point of a matrix grain to its neighbours, roughly.
    fn clearance(&self, near: &[Near], at: usize, p: Vec3) -> f64 {
        let s = p.map(|v| v / self.suture_scale);
        let mut q: Vec3 = std::array::from_fn(|k| {
            p[k] + self.suture * fractal(s, 4, self.seed ^ (0xC0 + k as u64))
        });
        q[1] *= self.flattening;
        let power = |c: &Seed| {
            let d = sub(q, c.seed);
            dot(d, d) - c.weight
        };
        let own = &self.cells[at];
        let cells = self.cells_in[self.buckets.index(p[0], p[1])]
            .iter()
            .filter(|&&c| c as usize != at)
            .map(|&c| {
                let other = &self.cells[c as usize];
                let gap = sub(other.seed, own.seed);
                (power(other) - power(own)) / (2.0 * dot(gap, gap).sqrt())
            })
            .fold(f64::MAX, f64::min);
        near.iter()
            .map(|n| {
                let shape = &self.shapes[n.shape as usize];
                let grain = &self.grains[shape.grain as usize];
                let q = grain.to_crystal(p);
                let q = n.outline.get().map_or(q, |o| std::array::from_fn(|k| q[k] + o[k]));
                self.materials[grain.material].beyond(q, grain.size_um, grain.seed)
            })
            .fold(cells, f64::min)
            .max(0.0)
    }

    /// Which crystal of the replacing mineral is here, if any.
    fn replacement(
        &self,
        grain: &Grain,
        material: &Material,
        p: Vec3,
        q: Vec3,
        margin: f64,
    ) -> Option<u8> {
        let r = material.phase.replaced.as_ref()?;
        let wave = fractal(p.map(|v| v / (6.0 + r.edge_um)), 3, grain.seed ^ 0xE7);
        let spot = noise(p.map(|v| v / 110.0), grain.seed ^ 0xE9);
        let present = smoothstep(-0.15, 0.15, 0.75 * (2.0 * r.share - 1.0) + spot);
        let mut eaten = margin < r.edge_um * present * (0.75 + 0.9 * wave);
        if !eaten && r.cracks_um > 0.0 {
            let width = r.cracks_um * (0.5 + 1.1 * wave);
            eaten = width > 0.0
                && match &self.breaks {
                    Some(b) => present > 0.5 && b.beside(p[0], p[1], width),
                    None => material.fracture(grain, q).0 < width,
                };
        }
        eaten.then(|| {
            let grid = 14.0 + 0.4 * r.edge_um;
            let warped: Vec3 = std::array::from_fn(|k| {
                p[k] / grid + 0.45 * noise(p.map(|v| 1.7 * v / grid), 0xEB + k as u64)
            });
            (hash_cell(warped.map(|v| v.floor() as i64), grain.seed) % RIMS as u64) as u8
        })
    }

    /// Quartz worms, in plagioclase bordering potassic feldspar.
    fn is_myrmekite(&self, grain: &Grain, material: &Material, p: Vec3, q: Vec3) -> bool {
        let depth = (1.0 - material.depth(q, grain.size_um, grain.seed))
            * grain.size_um
            * material.closest_face;
        let lobe = fractal(p.map(|v| v / 90.0), 2, grain.seed ^ 0xA1);
        // Separate bulbs rather than a fringe.
        if depth > 260.0 * material.phase.myrmekite * (lobe - 0.12) {
            return false;
        }
        let bend = fractal(q.map(|v| v / 26.0), 2, grain.seed ^ 0xA3);
        let worm = noise([q[0] / 4.0 + bend, q[1] / 4.0 - bend, q[2] / 20.0], grain.seed ^ 0xA5);
        if worm < 0.16 {
            return false;
        }
        // The matrix cell hidden under the crystal is its neighbour here.
        let neighbour = &self.grains[self.cells[self.cell_at(p)].grain as usize];
        let name = &self.materials[neighbour.material].phase.mineral;
        name == "orthoclase" || name == "microcline"
    }

    pub fn locate(&self, p: Vec3) -> Hit {
        self.locate_among(&self.crystals_near(p[0], p[1]), p)
    }

    /// Crystal that holds a point, its zone and the distance to its edge.
    fn crystal_among(&self, near: &[Near], p: Vec3) -> Option<(u32, f64, f64)> {
        let mut found = near.iter().filter_map(|n| {
            let shape = &self.shapes[n.shape as usize];
            self.inside(&self.grains[shape.grain as usize], shape.radius, p, &n.outline)
                .map(|(depth, margin)| (shape.grain, depth, margin))
        });
        // The first crystal wins, but rounded grains flatten against each other.
        let material_of = |hit: &(u32, f64, f64)| self.grains[hit.0 as usize].material;
        found.next().map(|first| {
            let material = material_of(&first);
            if self.materials[material].phase.habit != Habit::Rounded {
                return first;
            }
            let rivals = found
                .filter(|other| self.materials[material_of(other)].phase.habit == Habit::Rounded);
            rivals.fold(first, |best, other| if other.2 > best.2 { other } else { best })
        })
    }

    /// Same as [`Self::locate`], with the crystals of one vertical ray.
    pub fn locate_among(&self, near: &[Near], p: Vec3) -> Hit {
        let crystal = self.crystal_among(near, p);
        let (id, zone, margin) = crystal.unwrap_or_else(|| {
            let at = self.cell_at(p);
            let id = self.cells[at].grain;
            let grain = &self.grains[id as usize];
            let d = sub(p, grain.center);
            let margin = if self.materials[grain.material].rim.is_some() {
                self.clearance(near, at, p)
            } else {
                f64::MAX
            };
            (id, (dot(d, d).sqrt() / grain.size_um).min(1.0), margin)
        });
        let grain = &self.grains[id as usize];
        let material = &self.materials[grain.material];
        let q = grain.to_crystal(p);
        let mut twin = grain.twin(material.crystal.twinning, material.phase.twin_taper, q);
        if let Some((e, _)) = &material.lamella {
            // Long flat lenses, more or less crowded from place to place.
            let across = dot(q, e.normal);
            let along = q[2] * e.normal[0] - q[0] * e.normal[2];
            // Finer in one crystal than in another.
            let width = e.width_um * (0.45 + 0.9 * unit(hash(grain.seed ^ 0xE3)));
            let l = [across / width, q[1] / e.length_um, along / e.length_um];
            let crowd = 0.25 * noise(q.map(|v| v / 160.0), grain.seed ^ 0xE1);
            if noise(l, grain.seed ^ 0xE5) + crowd > 0.42 - 0.9 * e.share {
                twin = LAMELLA;
            }
        }
        if let Some(k) = self.replacement(grain, material, p, q, margin) {
            return Hit { grain: id, twin: RIM + k, zone: 0.0 };
        }
        if material.worm.is_some() && self.is_myrmekite(grain, material, p, q) {
            twin = WORM;
        }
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
                let power = |c: &Seed| {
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
