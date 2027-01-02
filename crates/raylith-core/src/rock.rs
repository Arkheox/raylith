//! The 3D grain assembly of a rock. Grains are formulas, never meshes: a point asks which
//! grain it belongs to.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::{Arc, LazyLock, OnceLock};

use rayon::prelude::*;

use crate::breaks::Breaks;
use crate::catalog::Catalog;
use crate::crystal::{Crystal, Exsolution, Twinning};
use crate::lattice;
use crate::math::*;
use crate::optics::{Dispersion, Orientation, Section, Transparent};
use crate::progress::{tick, Step};
use crate::recipe::{Composition, Habit, Phase, Rock, RockError, Source};
use crate::settings::Settings;
use grown::Layers;
use oblique::Lump;
use wrap::Wrap;

mod around;
mod grown;
mod oblique;
mod wrap;

pub use around::{Around, Body, Owner};
pub(crate) use oblique::Oblique;
pub use oblique::Plane;

/// Pseudo-mineral: a hole filled with epoxy.
pub const PORE: &str = "pore";
/// Bubble trapped in the resin.
pub const AIR: &str = "air";
/// Volcanic glass: brown, and black between crossed polars.
pub const GLASS: &str = "glass";
/// Mineral name given to the phases that are pieces of another rock.
pub const FRAGMENT: &str = "fragment";
/// Sides of an angular grain.
/// Largest slope of the noise is 3.4 per unit of length, found over ten million draws.
const NOISE_SLOPE: f64 = 4.0;
/// It stays within 1.09, found the same way.
const NOISE_MOST: f64 = 1.25;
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
/// Values of [`Hit::twin`] for material of another mineral inside a grain.
pub(crate) const LAMELLA: u8 = 8;
pub(crate) const WORM: u8 = 9;
/// First of the `RIMS` orientations of the mineral that replaces the edges of a grain.
pub(crate) const RIM: u8 = 16;
const RIMS: usize = 6;
/// First of the `GUESTS` orientations of the small crystals held inside a grain.
pub(crate) const GUEST: u8 = 64;
const GUESTS: usize = 24;

/// Rough number of grains that a block of rock holds.
fn expected_grains(rock: &Rock, width_um: f64, height_um: f64, thickness_um: f64) -> f64 {
    let held = |size: f64, share: f64| {
        let around = 2.0 * size;
        share * (width_um + around) * (height_um + around) * (thickness_um + around) / size.powi(3)
    };
    let grains = rock.phases.iter().filter(|p| p.habit != Habit::Mosaic);
    let share = |p: &Phase| if p.fraction.is_finite() { p.fraction } else { 0.0 };
    held(rock.mosaic.size_um, 1.0) + grains.map(|p| held(p.size_um, share(p))).sum::<f64>()
}

/// Everything the grains of one phase share.
#[derive(Clone, Debug)]
pub struct Material {
    pub phase: Phase,
    /// `None` for opaque minerals.
    pub optics: Option<Transparent>,
    /// Linear colours for light vibrating across the axis of the crystal, then along it.
    pub reflectance: Option<[[f64; 3]; 2]>,
    pub crystal: Crystal,
    lamella: Option<(Exsolution, Transparent, Mat3)>,
    worm: Option<Transparent>,
    /// Sections of the tiny crystals that a grain is made of, all with the same chance.
    crumbs: Vec<State>,
    /// Replacing mineral, and its rank among the materials.
    rim: Option<(usize, Option<(Transparent, Mat3)>)>,
    /// Mineral of the small crystals held inside, and its rank among the materials.
    guest: Option<(usize, Option<(Transparent, Mat3)>)>,
    tilt: f64,
    /// Angle of the lineation from the plane of the image, radians.
    lineation: f64,
    seed: u64,
    /// Rock that the grains are pieces of.
    inside: Option<Box<Block>>,
    /// Default, and limits.
    pub(crate) composition: Option<(f64, [f64; 2])>,
    /// Shortest distance from the centre to a face, for a unit-size grain.
    closest_face: f64,
    set: Arc<Settings>,
    pub(crate) catalog: Arc<Catalog>,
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

impl Piece {
    /// Any place in a parent rock of this side, so that the disc seen around `middle` stays in it.
    fn draw(side: f64, center: Vec3, middle: [f64; 2], radius: f64, rng: &mut Rng) -> Self {
        let margin = radius.min(0.5 * side);
        let at = [0; 2].map(|_| rng.range(margin, side - margin));
        let turn = rng.range(0.0, std::f64::consts::TAU);
        let (s, c) = turn.sin_cos();
        // What is seen falls on the place drawn, wherever the centre of the fragment is.
        let (x, y) = (middle[0] - center[0], middle[1] - center[1]);
        let origin = [at[0] - c * x - s * y, at[1] + s * x - c * y];
        Self { first: 0, origin, turn }
    }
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
    /// With its lattice, like `rims`.
    worm: Option<Box<(State, Mat3)>>,
    /// Orientations of the replacing mineral.
    rims: Vec<(State, Mat3)>,
    /// Orientations of the small crystals held inside.
    guests: Vec<(State, Mat3)>,
    /// Curvature of mica sheets.
    curl: Option<Box<Curl>>,
    /// Crystal frame to that of the outline, when it is turned on its own.
    outline: Option<Box<Mat3>>,
    /// For angular fragments.
    chip: Option<Box<Chip>>,
    /// For a curved grain: the axis of the outline along which it bends, and how much, per micrometre.
    bow: Option<(usize, f64)>,
    /// The other crystals of a cross: none, one or two.
    others: Box<[Second]>,
    /// Mean composition, for a solid solution.
    pub(crate) mean: Option<f64>,
    /// See [`Material::states`]. Most grains are never crossed by a ray.
    states: OnceLock<Vec<State>>,
}

/// Second or third crystal of a cross.
#[derive(Clone, Copy, Debug)]
struct Second {
    /// Its value of [`Hit::twin`].
    twin: u8,
    /// Half turn that takes the first crystal to it.
    turn: Mat3,
    /// Its size over that of the first, 1 at most.
    size: f64,
    /// Its centre in its own frame, for a size of 1. It stays inside the crystal that a size of 1 would make at the
    /// centre of the grain: what lies out of that one is out of this one.
    center: Vec3,
}

/// How an angular fragment departs from a ball, for a size of 1.
#[derive(Clone, Debug)]
struct Chip {
    /// How much thinner it is along b and c.
    thin: [f64; 2],
    /// Distance of its sides, in the directions of [`CHIP`].
    sides: [f64; CHIP_SIDES],
    /// How much deeper or shallower one gets at most by 1 um of a vertical ray, once a ray asked for it.
    way: OnceLock<f64>,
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

#[derive(Clone, Debug)]
struct Shape {
    grain: u32,
    radius: f64,
    /// That of the grain, kept here too: most crystals are ruled out by it alone, without reading the grain.
    center: Vec3,
}

#[derive(Clone, Debug)]
struct Seed {
    seed: Vec3,
    weight: f64,
    grain: u32,
}

/// Where a point is, compared to the outline of a crystal.
enum Side {
    In,
    /// The irregular outline decides.
    Edge,
    Out,
}

/// Whether nearby rays meet a crystal.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Meets {
    Never,
    Maybe,
    /// All of them do, over the whole thickness.
    Fills,
}

/// Uniform buckets in the plane of the section.
#[derive(Clone, Debug)]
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
#[derive(Clone, Debug)]
pub struct Block {
    pub materials: Vec<Material>,
    /// Shared by the slides of one rock, as are its crystals and cells.
    pub grains: Arc<Vec<Grain>>,
    pub thickness_um: f64,
    /// Height of the bottom of the slide: 0, but for slides cut deeper in the same rock.
    pub base_um: f64,
    /// Height at which the outlines of the crystals are drawn for the whole slide.
    level_um: f64,
    /// Heights between which every crystal is known.
    known: [f64; 2],
    /// Number of materials before those of the parent rocks of the fragments.
    own: usize,
    /// Rank, among the grains of this block, of the grains inside fragments: by fragment and number in the parent rock.
    adopted: HashMap<(u32, u32), u32>,
    /// Crystals within this distance matter to the grains of the matrix, which altered minerals line.
    lining_um: f64,
    /// Some grains flatten against each other.
    rounded: bool,
    shapes: Arc<Vec<Shape>>,
    cells: Arc<Vec<Seed>>,
    /// Cubes that hold them along each axis, x first.
    along: [Range<i64>; 3],
    buckets: Buckets,
    shapes_in: Vec<Vec<u32>>,
    zircons_in: Vec<Vec<u32>>,
    cells_in: Vec<Vec<u32>>,
    suture: f64,
    suture_scale: f64,
    side: f64,
    flattening: f64,
    /// Side of the cubes that hold one seed of the matrix each, and spread of their weights.
    cube: f64,
    cube_spread: f64,
    seed: u64,
    pub breaks: Option<Breaks>,
    /// Resin in the open contacts: its grain, and the largest width on each side.
    gap: Option<(u32, f64)>,
    /// Where every phase but the hard grains is drawn, when the rock flowed around them.
    wrap: Option<Wrap>,
    layers: Option<Layers>,
    /// For a slide cut across another one: the rock as that one knows it.
    pub(crate) oblique: Option<Arc<Oblique>>,
    pub set: Arc<Settings>,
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
    /// Name of the mineral, or of the rock of the fragments.
    pub fn name(&self) -> &str {
        match &self.phase.rock {
            Some(Source::Name(name)) => name,
            Some(Source::Recipe(rock)) => &rock.name,
            None => &self.phase.mineral,
        }
    }

    /// Whether its grains are masses of tiny crystals.
    pub(crate) fn is_aggregate(&self) -> bool {
        !self.crumbs.is_empty()
    }

    /// What is left of the dots that one draw of tiny crystals gives between crossed polars, 1 for all, at a place that light
    /// reaches as a cone: it goes through many crystals side by side, and their light adds up. Crystals that delay the light too little
    /// to give colours keep their dots.
    pub(crate) fn dots(&self, step_um: f64, thickness_um: f64) -> f64 {
        let set = &self.set.aggregate;
        let size = self.phase.inside.aggregate_um.unwrap_or(1.0);
        let delay = self.crumbs.iter().map(|s| s.n_slow - s.n_fast).fold(0.0, f32::max);
        if !self.is_aggregate()
            || (self.is_grown() && !self.is_fibrous())
            || f64::from(delay) * size * 1e3 < set.mixed_nm
        {
            return 1.0;
        }
        size / (size * size + step_um.powi(2) + (set.cone * thickness_um).powi(2)).sqrt()
    }

    /// Sections and thicknesses, in micrometres, of the tiny crystals that light meets in an aggregate, from `z0` to
    /// `z1` at a place of the slide.
    pub(crate) fn crumbs(
        &self,
        [x, y]: [f64; 2],
        [z0, z1]: [f64; 2],
        seed: u64,
    ) -> impl Iterator<Item = (State, f64)> + '_ {
        let set = &self.set.aggregate;
        let size = self.phase.inside.aggregate_um.unwrap_or(1.0);
        let crossed = ((z1 - z0) / size).max(1.0);
        let count = crossed.ceil().min(set.most_layers as f64);
        let together = crossed / count;
        let place = move |scale: f64, k: u64| {
            let q = [x / scale, y / scale, k as f64 + 0.5];
            let bend = |axis: u64| set.bend * noise([q[0], q[1], 0.5], seed ^ axis);
            hash_cell(
                [(q[0] + bend(1)).floor() as i64, (q[1] + bend(2)).floor() as i64, k as i64],
                seed,
            )
        };
        // Here and there, one crystal is as thick as the grain.
        let coarse = place(size * set.coarse_size, u64::from(u32::MAX));
        let alone = unit(coarse) < set.coarse;
        let first = (z0 / size).floor() as u64;
        (0..if alone { 1 } else { count as u64 }).map(move |k| {
            let h = if alone { hash(coarse) } else { place(size, first + k) };
            let mut state = self.crumbs[(h % self.crumbs.len() as u64) as usize];
            state.angle = (unit(hash(h)) * std::f64::consts::PI) as f32;
            if alone {
                return (state, z1 - z0);
            }
            // A layer stands for several crystals. Their path differences add up as the steps of a random walk: as
            // the square root of their number.
            let mean = 0.5 * (state.n_slow + state.n_fast);
            let half = 0.5 * (state.n_slow - state.n_fast) / together.sqrt() as f32;
            (state.n_slow, state.n_fast) = (mean + half, mean - half);
            (state, (z1 - z0) / count)
        })
    }

    pub fn is_void(&self) -> bool {
        [PORE, AIR].contains(&self.phase.mineral.as_str())
    }

    pub(crate) fn is_crystal(&self) -> bool {
        ![PORE, AIR, GLASS, FRAGMENT].contains(&self.phase.mineral.as_str()) && !self.is_aggregate()
    }

    fn new(phase: &Phase, catalog: &Arc<Catalog>, set: &Arc<Settings>) -> Result<Self, RockError> {
        let name = phase.mineral.as_str();
        let mut crystal = if [PORE, AIR, GLASS, FRAGMENT].contains(&name) {
            Crystal::default()
        } else {
            catalog.crystal(name)?
        };
        // A vein has the shape of its crack.
        if phase.habit != Habit::Crystal || phase.placement.vein {
            crystal.hemmed_in();
        }
        if matches!(phase.habit, Habit::Crystal | Habit::Anhedral) {
            let radius = corner_radius(&crystal.faces, phase.shape.stretch);
            for face in &mut crystal.faces {
                face.1 *= 0.5 / radius;
            }
        }
        let narrowest = phase.shape.stretch.iter().copied().fold(f64::MAX, f64::min);
        let closest_face = narrowest
            * match phase.habit {
                Habit::Rounded => 0.35,
                Habit::Angular => 0.18,
                _ => crystal.faces.iter().map(|f| f.1).fold(f64::MAX, f64::min),
            };
        let filling = match name {
            PORE => Some((set.mount.index, set.mount.absorption_per_mm)),
            FRAGMENT => Some((set.mount.index, [0.0; 3])),
            AIR => Some((1.0, [0.0; 3])),
            GLASS => Some((set.glass.index, set.glass.absorption_per_mm)),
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
                crumbs: Vec::new(),
                rim: None,
                guest: None,
                tilt: 0.0,
                lineation: 0.0,
                seed: 0,
                inside: None,
                composition,
                closest_face,
                set: set.clone(),
                catalog: catalog.clone(),
            });
        }
        crystal.fractures = phase.inside.fractures.unwrap_or(crystal.fractures);
        crystal.undulose_deg = phase.inside.undulose_deg.unwrap_or(crystal.undulose_deg);
        let optics = if catalog.is_transparent(name)? {
            Some(catalog.colored(name, phase.composition.value(), &phase.color)?)
        } else {
            None
        };
        let mut crumbs = Vec::new();
        if let (Some(optics), Some(_)) = (&optics, phase.inside.aggregate_um) {
            let axes = crystal.optical_axes(phase.composition.value());
            let mut rng = Rng::new(0xA66);
            crumbs = (0..set.aggregate.draws)
                .map(|_| State::new(optics, &mul(&rng.rotation(), &axes)))
                .collect();
            crystal.lose_unity();
            crystal.fractures = phase.inside.fractures.unwrap_or(0.0);
        }
        let composition = catalog
            .composition_range(name)?
            .map(|(default, range)| (phase.composition.value().unwrap_or(default), range));
        let lamella = match crystal.exsolution.clone() {
            Some(mut e) => {
                e.share = phase.inside.exsolution.unwrap_or(e.share);
                let guest = catalog.transparent(&e.mineral, e.composition)?;
                let axes = catalog.crystal(&e.mineral)?.optical_axes(e.composition);
                (e.share > 0.0).then_some((e, guest, axes))
            }
            None => None,
        };
        let worm = if phase.inside.myrmekite > 0.0 {
            Some(catalog.transparent("quartz", None)?)
        } else {
            None
        };
        Ok(Self {
            phase: phase.clone(),
            optics,
            lamella,
            worm,
            crumbs,
            rim: None,
            guest: None,
            tilt: 0.0,
            lineation: 0.0,
            seed: 0,
            inside: None,
            reflectance: catalog.reflected_linear(name)?,
            crystal,
            composition,
            closest_face,
            set: set.clone(),
            catalog: catalog.clone(),
        })
    }

    fn grain(&self, material: usize, center: Vec3, size_um: f64, rng: &mut Rng) -> Grain {
        let set = &*self.set;
        let rotation = self.orientation(center, rng);
        let mean = self.composition.map(|(c, range)| {
            (c + self.phase.composition.spread * rng.normal()).clamp(range[0], range[1])
        });
        let twins = self.phase.twins;
        let mut chance = |usual: f64| rng.uniform() < twins.share.unwrap_or(usual);
        let twinned = match self.crystal.twinning {
            Twinning::None => false,
            Twinning::Albite => chance(set.twin.albite_chance),
            Twinning::Tartan => twins.share.is_none() || chance(1.0),
            Twinning::Carlsbad => chance(set.twin.carlsbad_chance[1]),
            Twinning::Lamellar => chance(set.twin.lamellar_chance),
            Twinning::Strain => chance(set.twin.strain_chance),
            Twinning::Cross => self.phase.can_cross() && chance(set.twin.cross_chance),
        };
        let mut others = Vec::new();
        if twinned && self.crystal.twinning == Twinning::Cross {
            let laws = &self.crystal.crosses;
            let mut left = rng.uniform() * laws.iter().map(|l| l.share).sum::<f64>();
            let drawn = laws.iter().position(|l| {
                left -= l.share;
                left < 0.0
            });
            let asked = twins.cross_deg.and_then(|angle| self.crystal.nearest_cross(angle));
            let law = asked.or(drawn).unwrap_or(0);
            let grown = |twin: u8, turn: Mat3, rng: &mut Rng| {
                let size = rng.range(set.twin.cross_size[0], set.twin.cross_size[1]);
                // From the centre to a face, anywhere on the way.
                let way = rng.direction();
                let faces = self.crystal.faces.iter();
                let edge = 1.0 / faces.fold(1e-9, |m: f64, (n, d)| m.max(dot(*n, way) / d));
                let place = (1.0 - size) * edge * rng.uniform();
                Second { twin, turn, size, center: way.map(|v| place * v) }
            };
            others.push(grown(law as u8 + 1, self.crystal.cross(law), rng));
            let place = center.iter().fold(0x3C, |h, v| hash(h ^ v.to_bits()));
            let mut own = Rng::new(place);
            if law == 0 && self.crystal.has_third() && own.uniform() < set.twin.third_chance {
                others.push(grown(3, self.crystal.third(), &mut own));
            }
        }
        let others = others.into_boxed_slice();
        let lamella_um = match self.crystal.twinning {
            Twinning::Tartan => rng.range(set.twin.tartan_um[0], set.twin.tartan_um[1]),
            Twinning::Lamellar => {
                size_um * rng.range(set.twin.lamellar_size[0], set.twin.lamellar_size[1])
            }
            _ => {
                self.phase.twins.width_um.unwrap_or(
                    (size_um * set.twin.width)
                        .clamp(set.twin.width_limits_um[0], set.twin.width_limits_um[1]),
                ) * (set.twin.width_spread * rng.normal()).exp()
            }
        };
        // Lamellae share the lattice of their host; the quartz of myrmekite does not.
        let lamella = self
            .lamella
            .as_ref()
            .map(|(_, optics, axes)| State::new(optics, &mul(&rotation, axes)));
        let worm = self.worm.as_ref().map(|optics| {
            let r = rng.rotation();
            (State::new(optics, &r), r)
        });
        let seed = rng.next_u64();
        let rims = match &self.rim {
            Some((_, Some((optics, axes)))) => {
                // Amphibole inherits the lattice of the pyroxene it replaces, more or less.
                (0..RIMS)
                    .map(|k| {
                        let inherits = k < 4 && self.optics.is_some();
                        let wobble = crate::math::rotation(
                            rng.direction(),
                            set.replacement.wobble_rad * rng.normal(),
                        );
                        let r = if inherits { mul(&wobble, &rotation) } else { rng.rotation() };
                        (State::new(optics, &mul(&r, axes)), r)
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let guests = match &self.guest {
            Some((_, Some((optics, axes)))) => {
                // Draws of its own: what follows falls as it would without them.
                let mut rng = Rng::new(hash(seed ^ 0x6E7));
                (0..GUESTS)
                    .map(|_| {
                        let r = rng.rotation();
                        (State::new(optics, &mul(&r, axes)), r)
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let curl = (self.crystal.mottling_deg > 0.0).then(|| {
            let pole = self.crystal.faces[0].0;
            let u = normalize(cross([0.0, 1.0, 0.0], pole));
            let height = set.mica.curl
                * size_um
                * rng.normal().clamp(-set.mica.curl_limit, set.mica.curl_limit);
            Curl {
                frame: [pole, u, cross(pole, u)],
                height,
                scale: set.mica.curl_length * size_um,
                seed,
            }
        });
        let outline = self.phase.shape.alignment.map(|alignment| {
            let turn = self.outline_turn(alignment, rng);
            let back: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| turn[j][i]));
            mul(&back, &rotation)
        });
        let chip = (self.phase.habit == Habit::Angular).then(|| Box::new(self.chip(seed)));
        let bow = (self.phase.shape.bow > 0.0).then(|| {
            (self.phase.shape.shortest_axis(), self.phase.shape.bow / (size_um * self.longest()))
        });
        Grain {
            outline: outline.map(Box::new),
            chip,
            bow,
            rims,
            curl: curl.map(Box::new),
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
            guests,
            worm: worm.map(Box::new),
            others,
            mean,
            states: OnceLock::new(),
        }
    }

    fn is_zoned(&self, grain: &Grain) -> bool {
        self.phase.composition.zoning != 0.0 && grain.mean.is_some()
    }

    fn composition_at(&self, grain: &Grain, zone: f64) -> Option<f64> {
        let (mean, (_, [low, high])) = grain.mean.zip(self.composition)?;
        let t = if self.is_zoned(grain) { 0.5 - zone } else { 0.0 };
        Some((mean + self.phase.composition.zoning * t).clamp(low, high))
    }

    /// Composition met at a hit, as the light sees it: by steps, like the optical states. None for a
    /// fixed composition, and in lamellae and myrmekite.
    pub(crate) fn composition(&self, grain: &Grain, hit: &Hit) -> Option<f64> {
        if hit.twin >= LAMELLA {
            return None;
        }
        let last = (self.set.precision.zones - 1) as f64;
        self.composition_at(grain, (hit.zone.clamp(0.0, 1.0) * last).round() / last)
    }

    /// Optical states of a grain: `set.precision.zones` compositions times 4 twins, or fewer when
    /// nothing varies. None for an opaque mineral.
    fn states(&self, grain: &Grain) -> Vec<State> {
        let Some(default_optics) = self.optics else { return Vec::new() };
        let last = self.set.precision.zones - 1;
        let zoned = self.is_zoned(grain);
        let mut states = Vec::new();
        for zone in 0..if zoned { last + 1 } else { 1 } {
            let composition = self.composition_at(grain, zone as f64 / last as f64);
            let optics = composition
                .and_then(|c| {
                    self.catalog.colored(&self.phase.mineral, Some(c), &self.phase.color).ok()
                })
                .unwrap_or(default_optics);
            let axes = self.crystal.optical_axes(composition);
            for twin in 0..if grain.twinned { 4 } else { 1 } {
                let r = self.crystal.twin(&grain.rotation, twin);
                states.push(State::new(&optics, &mul(&r, &axes)));
            }
        }
        states
    }

    /// `None` where the light is stopped.
    pub fn state(&self, grain: &Grain, zone: f64, twin: u8) -> Option<State> {
        match (twin, grain.lamella, grain.worm.as_ref().map(|w| w.0)) {
            (LAMELLA, Some(s), _) | (WORM, _, Some(s)) => return Some(s),
            (GUEST.., ..) => return grain.guests.get(usize::from(twin - GUEST)).map(|r| r.0),
            (RIM.., ..) => return grain.rims.get(usize::from(twin - RIM)).map(|r| r.0),
            _ => {}
        }
        let states = grain.states.get_or_init(|| self.states(grain));
        let twins = if grain.twinned { 4 } else { 1 };
        let zones = states.len() / twins;
        if zones == 0 {
            return None;
        }
        let z = (zone.clamp(0.0, 1.0) * (zones - 1) as f64).round() as usize;
        Some(states[z * twins + usize::from(twin) % twins])
    }

    fn orientation(&self, center: Vec3, rng: &mut Rng) -> Mat3 {
        let set = &*self.set;
        let Some(domain) = self.phase.placement.domain_um else {
            return self.free_orientation(rng);
        };
        // Uneven domains: the place is warped before looking up its cell.
        let warped: Vec3 = std::array::from_fn(|k| {
            let bend = noise(center.map(|c| c / domain), 0xD0 + k as u64);
            // Offset: the corner of the block must not be the corner of a domain.
            center[k] / domain
                + set.shape.domain_bend * bend
                + 0.2
                + 0.6 * unit(hash(self.seed ^ k as u64))
        });
        let cell = [warped[0].floor() as i64, warped[1].floor() as i64, 0];
        let shared = self.free_orientation(&mut Rng::new(hash_cell(cell, self.seed)));
        mul(&rotation(rng.direction(), set.shape.domain_wobble_rad * rng.normal()), &shared)
    }

    fn free_orientation(&self, rng: &mut Rng) -> Mat3 {
        if let Some(m) = lattice::draw(&self.phase.lattice, &self.crystal, rng) {
            let lineation = rotation([0.0, 1.0, 0.0], -self.lineation);
            return mul(&rotation([0.0, 0.0, 1.0], self.tilt), &mul(&lineation, &m));
        }
        if self.phase.placement.alignment <= 0.0 {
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
        let wobble =
            (1.0 - self.phase.placement.alignment) * std::f64::consts::FRAC_PI_2 * rng.normal();
        let tilt = rotation(rng.direction(), wobble);
        let flat = mul(&tilt, &mul(&spin, &mul(&to, &transposed)));
        mul(&rotation([0.0, 0.0, 1.0], self.tilt), &flat)
    }

    /// Turn of an outline that ignores its crystal: short side on the pole of the foliation, long side on the lineation.
    fn outline_turn(&self, alignment: f64, rng: &mut Rng) -> Mat3 {
        if alignment <= 0.0 {
            return rng.rotation();
        }
        let stretch = self.phase.shape.stretch;
        let mut order = [0, 1, 2];
        order.sort_by(|&a, &b| stretch[a].total_cmp(&stretch[b]));
        let [short, _, long] = order;
        let axis = |k: usize| -> Vec3 { std::array::from_fn(|i| f64::from(u8::from(i == k))) };
        let (from_long, from_short) = (axis(long), axis(short));
        let from = from_columns(from_long, from_short, cross(from_long, from_short));
        let back: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| from[j][i]));
        let wobble = (1.0 - alignment) * std::f64::consts::FRAC_PI_2 * rng.normal();
        let flat = mul(&rotation(rng.direction(), wobble), &back);
        let lineation = rotation([0.0, 1.0, 0.0], -self.lineation);
        mul(&rotation([0.0, 0.0, 1.0], self.tilt), &mul(&lineation, &flat))
    }

    fn lobes(&self) -> f64 {
        self.phase.shape.lobes.unwrap_or(self.set.shape.lobes)
    }

    fn longest(&self) -> f64 {
        self.phase.shape.stretch.iter().copied().fold(0.0, f64::max)
    }

    /// Of a ball around the centre that holds the whole crystal.
    fn radius(&self, size: f64) -> f64 {
        let phase = &self.phase;
        let longest = self.longest();
        let reach = match phase.habit {
            Habit::Rounded => 0.5 * size * longest * 1.3 * 1f64.hypot(0.5 * phase.shape.bow),
            _ => 0.5 * size,
        };
        let anhedral = phase.habit == Habit::Anhedral;
        let lobes = if anhedral { 1.8 * self.lobes() * size } else { 0.0 };
        let curl = if self.crystal.mottling_deg > 0.0 {
            self.set.mica.curl_limit * self.set.mica.curl * size
        } else {
            0.0
        };
        reach + (3.0 * phase.shape.roughness_um).max(lobes) + curl
    }

    fn roughness(&self, size_um: f64) -> f64 {
        // Mica sheets keep their edges: only their ends are ragged.
        if self.phase.habit == Habit::Anhedral && self.crystal.mottling_deg <= 0.0 {
            self.phase.shape.roughness_um.max(self.lobes() * size_um)
        } else {
            self.phase.shape.roughness_um
        }
    }

    /// Size of the waves of an outline, and how many finer ones they carry.
    fn waves(&self, size_um: f64) -> (f64, u32) {
        let set = &self.set.shape;
        if self.phase.habit == Habit::Anhedral {
            (set.lobe_size * size_um, 5)
        } else {
            let rough = self.roughness(size_um);
            ((set.rough_size * size_um).max(set.rough_min * rough), 3)
        }
    }

    /// Mica sheets thin out towards their ends, some more than others. `q` is relative to the size.
    fn lens(&self, mut q: Vec3, seed: u64) -> Vec3 {
        let set = &*self.set;
        if self.crystal.mottling_deg > 0.0 {
            // Most sheets wedge out to a thin edge, a few end squarely.
            let r = q[0].hypot(q[1]) / set.mica.wedge_radius;
            let blunt = 1.0 + set.mica.wedge_blunt * unit(hash(seed ^ 0x1E45)).powi(2);
            q[2] /= (1.0 - r.powf(blunt)).max(set.mica.thin_edge);
        }
        q
    }

    /// Quick test: true only if [`Self::beyond`] is more than `reach`. `p` is in the crystal frame.
    fn surely_beyond(&self, p: Vec3, grain: &Grain, reach: f64) -> bool {
        let (p, size_um) = (grain.to_outline(p), grain.size_um);
        let least = match self.phase.habit {
            // The bumps are noises, which stay within 1.23.
            Habit::Rounded => 1.0 / (1.0 + 1.25 * self.set.shape.bump.abs()),
            Habit::Angular => 1.0,
            _ => return false,
        };
        let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * self.phase.shape.stretch[k]));
        (2.0 * dot(q, q).sqrt() * least - 1.0) * size_um * self.closest_face
            > reach + 1e-6 * size_um
    }

    /// Signed distance to the ideal surface, in micrometres: negative inside, never overestimated.
    fn beyond(&self, p: Vec3, grain: &Grain) -> f64 {
        let (p, size_um, seed) = (grain.to_outline(p), grain.size_um, grain.seed);
        if matches!(self.phase.habit, Habit::Rounded | Habit::Angular) {
            return (self.depth_in(p, grain) - 1.0) * size_um * self.closest_face;
        }
        let stretch = self.phase.shape.stretch;
        let signed = |p: Vec3, size: f64, center: Vec3| {
            let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * stretch[k]) - center[k]);
            let q = self.lens(q, seed);
            let faces = self.crystal.faces.iter();
            faces.fold(f64::MIN, |m: f64, (n, d)| m.max(dot(*n, q) - size * d))
        };
        let others = grain.others.iter().map(|s| signed(apply(&s.turn, p), s.size, s.center));
        let other = others.fold(f64::MAX, f64::min);
        let least = stretch[0].min(stretch[1]).min(stretch[2]);
        let beyond = signed(p, 1.0, [0.0; 3]).min(other) * size_um * least;
        if self.has_gulfs(seed) {
            let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * stretch[k]));
            return beyond.max(self.eaten(q, seed) * size_um * least);
        }
        beyond
    }

    /// Whether the melt has eaten in this crystal.
    fn has_gulfs(&self, seed: u64) -> bool {
        self.phase.habit == Habit::Crystal
            && !self.phase.placement.vein
            && unit(hash(seed ^ 0x601F)) < self.crystal.gulfs
    }

    /// How deep a point lies in the gulfs that the melt has eaten in a crystal, in grain sizes: above zero, inside one.
    /// Each is a rounded channel that starts outside and goes in, not quite towards the centre.
    fn eaten(&self, q: Vec3, seed: u64) -> f64 {
        let set = &self.set.flaw;
        let draw = |k: u64, m: i64| unit(hash_cell([k as i64, m, 5], seed ^ 0x601F));
        let count = 1 + (draw(99, 0) * set.gulf_count) as u64;
        // Bends in the channel, then in its sides.
        let q: Vec3 = std::array::from_fn(|i| {
            let bend = |scale: f64, k: u64| {
                noise(q.map(|v| v / scale), seed ^ (0x6A1F + 7 * k + i as u64))
            };
            q[i] + set.gulf_bend[0] * bend(0.22, 0) + set.gulf_bend[1] * bend(0.06, 1)
        });
        let deepest = (0..count).map(|k| {
            let towards = |m: i64| -> Vec3 { std::array::from_fn(|i| draw(k, m + i as i64) - 0.5) };
            let way = normalize(towards(0));
            let start = way.map(|v| 0.62 * v);
            let end_at = 0.44 - set.gulf_depth[0] - set.gulf_depth[1] * draw(k, 7);
            let end: Vec3 = std::array::from_fn(|i| end_at * way[i] + 0.25 * towards(3)[i]);
            let along = sub(end, start);
            let from = sub(q, start);
            let t = (dot(from, along) / dot(along, along)).clamp(0.0, 1.0);
            let off: Vec3 = std::array::from_fn(|i| from[i] - t * along[i]);
            // Open at the mouth, narrower and rounded at the bottom, with uneven sides.
            let half = (set.gulf_width[0] + set.gulf_width[1] * draw(k, 8)) * (1.8 - 1.1 * t);
            half - dot(off, off).sqrt()
        });
        deepest.fold(f64::MIN, f64::max)
    }

    /// Rank of the material met at a hit: the grain's own, the mineral that replaces it or the one held inside.
    pub fn rank(&self, grain: &Grain, twin: u8) -> usize {
        let other = match twin {
            GUEST.. => &self.guest,
            RIM.. => &self.rim,
            _ => &None,
        };
        other.as_ref().map_or(grain.material, |r| r.0)
    }

    /// Nearest irregular fracture: distance, its pole in the microscope frame, its name.
    pub fn fracture(&self, grain: &Grain, q: Vec3) -> (f64, Vec3, u64) {
        let set = &*self.set;
        let scale = (grain.size_um * self.crystal.fracture_spacing)
            .clamp(set.fracture.spacing_um[0], set.fracture.spacing_um[1]);
        self.network(grain, q, scale, set.fracture.bend, grain.seed ^ 0xF1)
    }

    pub fn network(
        &self,
        grain: &Grain,
        q: Vec3,
        scale: f64,
        bend: f64,
        seed: u64,
    ) -> (f64, Vec3, u64) {
        let set = &*self.set;
        let warp: Vec3 = std::array::from_fn(|k| {
            q[k] / scale
                + bend
                    * fractal(
                        q.map(|v| set.fracture.bend_rate * v / scale),
                        2,
                        seed ^ (k as u64 + 1),
                    )
        });
        let (distance, normal, name) = nearest_edge(warp, seed);
        (distance * scale, apply(&grain.rotation, normal), name)
    }

    /// Shape of an angular fragment, drawn once.
    fn chip(&self, seed: u64) -> Chip {
        let set = &self.set.shape;
        let [least, spread] = set.chip_side;
        Chip {
            thin: [1, 2]
                .map(|axis: u64| 1.0 + set.chip_flat * unit(hash(seed ^ (0x5B1 + axis))).powi(2)),
            sides: std::array::from_fn(|k| least + spread * unit(hash(seed ^ (0xC41F + k as u64)))),
            way: OnceLock::new(),
        }
    }

    /// Below 1 inside the ideal shape, growing from centre to rim. `p` is in the crystal frame.
    fn depth(&self, p: Vec3, grain: &Grain) -> f64 {
        self.depth_in(grain.to_outline(p), grain)
    }

    /// The same in the frame of the outline.
    pub(crate) fn depth_in(&self, p: Vec3, grain: &Grain) -> f64 {
        let set = &*self.set;
        let (size_um, seed) = (grain.size_um, grain.seed);
        let q: Vec3 = std::array::from_fn(|k| p[k] / (size_um * self.phase.shape.stretch[k]));
        if self.phase.habit == Habit::Rounded {
            let r = dot(q, q).sqrt();
            if self.phase.mineral == AIR {
                return 2.0 * r;
            }
            let direction = q.map(|v| set.shape.bump_rate * v / r.max(1e-9) + 40.0);
            return 2.0 * r / (1.0 + set.shape.bump * noise(direction, seed));
        }
        if let Some(chip) = &grain.chip {
            // A ball cut by planes spread around it, each at its own distance. A norm rather than
            // the largest value blunts the corners.
            let corner = set.shape.chip_corner;
            let q = [q[0], q[1] * chip.thin[0], q[2] * chip.thin[1]];
            return self.chipped(q, chip).powf(1.0 / corner as f64);
        }
        self.deepest(p, grain).0
    }

    /// The same for the crystal of a cross that holds the point the deepest, and which one it is: its value of
    /// [`Hit::twin`].
    fn deepest(&self, p: Vec3, grain: &Grain) -> (f64, u8) {
        let depth = |p: Vec3, size: f64, center: Vec3| {
            let stretch = self.phase.shape.stretch;
            let q = std::array::from_fn(|k| p[k] / (grain.size_um * stretch[k]) - center[k]);
            let q = self.lens(q, grain.seed);
            self.crystal.faces.iter().fold(0.0, |m: f64, (n, d)| m.max(dot(*n, q) / (size * d)))
        };
        grain.others.iter().fold((depth(p, 1.0, [0.0; 3]), 0), |best, s| {
            let other = depth(apply(&s.turn, p), s.size, s.center);
            if other < best.0 {
                (other, s.twin)
            } else {
                best
            }
        })
    }

    /// Which twin a point (crystal frame) belongs to. In a cross, the crystal that holds it the deepest.
    fn twin(&self, grain: &Grain, q: Vec3) -> u8 {
        if grain.others.is_empty() {
            return grain.twin(&self.set, &self.crystal, self.phase.twins.taper, q);
        }
        self.deepest(q, grain).1
    }

    /// Where a point is, for an outline that may move by `reach`. Same answer as comparing
    /// [`Self::beyond`] with it, without the exact distance when it is not needed.
    fn side(&self, p: Vec3, grain: &Grain, reach: f64) -> Side {
        let judge = |beyond: f64| match beyond {
            b if b > reach => Side::Out,
            b if b < -reach => Side::In,
            _ => Side::Edge,
        };
        let habit = self.phase.habit;
        if !matches!(habit, Habit::Rounded | Habit::Angular) || self.phase.mineral == AIR {
            return judge(self.beyond(p, grain));
        }
        let more = reach / (grain.size_um * self.closest_face);
        let (inner, outer) = (1.0 - more, 1.0 + more);
        let q = grain.to_outline(p);
        let q: Vec3 = std::array::from_fn(|k| q[k] / (grain.size_um * self.phase.shape.stretch[k]));
        if let Some(chip) = &grain.chip {
            let q = [q[0], q[1] * chip.thin[0], q[2] * chip.thin[1]];
            // Beyond the ball, or beyond one side: no need for the others.
            let far = outer * (1.0 + 1e-9);
            let past = |(n, side): (&Vec3, &f64)| dot(*n, q) > far * side;
            if 4.0 * dot(q, q) > far * far || CHIP.iter().zip(&chip.sides).any(past) {
                return Side::Out;
            }
            let corner = self.set.shape.chip_corner as i32;
            let power = self.chipped(q, chip);
            return if power > outer.powi(corner) {
                Side::Out
            } else if inner > 0.0 && power < inner.powi(corner) {
                Side::In
            } else {
                Side::Edge
            };
        }
        // The bumps are noises, which stay within 1.23.
        let bump = 1.25 * self.set.shape.bump.abs();
        let r = 2.0 * dot(q, q).sqrt();
        let (least, most) = (r / (1.0 + bump), r / (1.0 - bump));
        if bump < 1.0 {
            const ROUNDING: f64 = 1e-9;
            if least > outer + ROUNDING {
                return Side::Out;
            }
            if most < inner - ROUNDING {
                return Side::In;
            }
            if least > inner + ROUNDING && most < outer - ROUNDING {
                return Side::Edge;
            }
        }
        judge(self.beyond(p, grain))
    }

    /// Norm of a ball cut by planes, not yet brought back from its power. `q` is relative to the size.
    fn chipped(&self, q: Vec3, chip: &Chip) -> f64 {
        let corner = self.set.shape.chip_corner;
        // The ball, then the sides, raised to that power all together: far quicker than one by one.
        let chips = &*CHIP;
        let mut base: [f64; CHIP_SIDES + 1] = std::array::from_fn(|k| match k {
            0 => 2.0 * dot(q, q).sqrt(),
            k => (dot(chips[k - 1], q) / chip.sides[k - 1]).max(0.0),
        });
        let mut power = [1.0; CHIP_SIDES + 1];
        let mut left = corner as u32;
        loop {
            if left & 1 == 1 {
                (0..=CHIP_SIDES).for_each(|k| power[k] *= base[k]);
            }
            left /= 2;
            if left == 0 {
                break;
            }
            (0..=CHIP_SIDES).for_each(|k| base[k] *= base[k]);
        }
        let sides = power[1..].iter().fold(0.0, |sum, v| sum + v);
        power[0] + sides
    }
}

impl Grain {
    /// From the frame of the crystal to that of the outline, where a curved grain is straight.
    pub(crate) fn to_outline(&self, p: Vec3) -> Vec3 {
        let mut q = self.flat_outline(p);
        if let Some((thin, bow)) = self.bow {
            let aside = dot(q, q) - q[thin] * q[thin];
            q[thin] += bow * aside;
        }
        q
    }

    /// The same, where a curved grain is curved.
    fn flat_outline(&self, p: Vec3) -> Vec3 {
        self.outline.as_ref().map_or(p, |m| apply(m, p))
    }

    /// Frame of the outline to that of the microscope.
    fn outline_rotation(&self) -> Mat3 {
        self.outline.as_ref().map_or(self.rotation, |m| {
            let back: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]));
            mul(&self.rotation, &back)
        })
    }

    /// Frame of the faces to that of the microscope, for each crystal of a cross, taken as large as the first.
    fn outlines(&self) -> impl Iterator<Item = Mat3> + '_ {
        let own = self.outline_rotation();
        std::iter::once(own).chain(self.others.iter().map(move |s| mul(&own, &s.turn)))
    }

    /// Half turn that takes the first crystal of a cross to the one that a twin number names.
    pub(crate) fn turn_of(&self, twin: u8) -> Option<Mat3> {
        self.others.iter().find(|s| s.twin == twin).map(|s| s.turn)
    }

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

    /// Crystal frame to microscope frame at a hit, before bending.
    pub fn lattice(&self, twin: u8, crystal: &Crystal) -> Mat3 {
        match twin {
            GUEST.. => self.guests.get(usize::from(twin - GUEST)).map_or(self.rotation, |r| r.1),
            RIM.. => self.rims.get(usize::from(twin - RIM)).map_or(self.rotation, |r| r.1),
            WORM => self.worm.as_ref().map_or(self.rotation, |w| w.1),
            LAMELLA => self.rotation,
            _ => crystal.twin(&self.rotation, twin),
        }
    }

    /// Which twin individual a point (crystal frame) belongs to.
    pub fn twin(&self, set: &Settings, crystal: &Crystal, taper: f64, q: Vec3) -> u8 {
        if !self.twinned {
            return 0;
        }
        let fade = if taper > 0.0 {
            // Past 0.5 either way, one individual fills the whole lamella pair.
            let s = set.twin.fade_size * self.size_um;
            set.twin.fade * taper * fractal(q.map(|v| v / s), 2, self.seed ^ 0x7A)
        } else {
            0.0
        };
        // Lamellae of uneven width: parity of an irregular ladder of planes.
        let ladder = |s: f64, width: f64, seed: u64| {
            // Crowded here, spread out there.
            let s = s / width;
            let s = s + set.twin.waver * noise([s / set.twin.waver_length, 0.7, 0.3], seed ^ 13);
            let k = s.floor();
            // Few lamellae of medium width: mostly thin ones next to wide ones.
            let u = unit(hash_cell([k as i64, 0, 0], seed));
            let split = if u < set.twin.split[0] {
                set.twin.split[1] + set.twin.split[2] * u
            } else {
                set.twin.split[3] + set.twin.split[4] * u
            };
            // Some stop inside the crystal.
            let l = set.twin.stop_size * self.size_um;
            if noise([q[0] / l, q[2] / l, k * 3.7], seed ^ 17) > set.twin.stop_level {
                return 0;
            }
            let wide = noise([s / set.twin.wide_length, 0.3, 0.7], seed ^ 3);
            // A slow modulation makes one individual dominate in places.
            u8::from(s - k < (split + set.twin.wide * wide + fade).clamp(0.0, 1.0))
        };
        match crystal.twinning {
            // Those of a cross are told by their faces: see [`Material::twin`].
            Twinning::None | Twinning::Cross => 0,
            Twinning::Albite => {
                let draw = (hash(self.seed) % 10) as f64;
                let carlsbad = draw < 10.0 * set.twin.carlsbad_chance[0];
                // Lamellae pinch out along their length.
                let bend = set.twin.bend_um
                    * noise(q.map(|v| v / (self.size_um * set.twin.bend_size)), self.seed ^ 5);
                let mut albite = ladder(q[1] + bend, self.lamella_um, self.seed);
                // Pericline lamellae cross the others in patches of some crystals.
                if ((hash(self.seed ^ 0x9E1) % 10) as f64) < 10.0 * set.twin.pericline_chance {
                    let l = set.twin.pericline_size * self.size_um;
                    if noise(q.map(|v| v / l), self.seed ^ 0x9E3) > set.twin.pericline_level {
                        // Much thinner than the others, or both sets would draw a chessboard.
                        let across =
                            set.twin.pericline_plane[1] * q[2] + set.twin.pericline_plane[0] * q[0];
                        albite ^= ladder(
                            across + bend,
                            set.twin.pericline_width * self.lamella_um,
                            self.seed ^ 0x9E5,
                        );
                    }
                }
                let carlsbad = u8::from(
                    carlsbad
                        && q[1]
                            > (unit(self.seed) - 0.5) * set.twin.carlsbad_offset[0] * self.size_um,
                );
                albite | (carlsbad << 1)
            }
            Twinning::Carlsbad => u8::from(
                q[1] > (unit(self.seed) - 0.5) * set.twin.carlsbad_offset[1] * self.size_um,
            ),
            Twinning::Tartan => {
                // Two crossed sets of lamellae that pinch and swell. Each place shows mostly one set, some places both.
                let l = self.lamella_um;
                let set_of = |across: f64, along: f64, side: f64, seed: u64| {
                    let long = set.twin.tartan_length[1] * l;
                    let at = |k: f64| [k * across / l, along / long, k * side / long];
                    noise(at(1.0), seed) + set.twin.tartan_bend * noise(at(2.3), seed ^ 1)
                };
                // The pericline lamellae hold b; the cell says where they cut (010).
                let [px, pz] = set.twin.tartan_plane;
                let across = px * q[0] + pz * q[2];
                let up = px * q[2] - pz * q[0];
                let patch = |seed: u64| {
                    let s = set.twin.tartan_patch * l;
                    noise([q[1] / s, across / s, up / (3.0 * s)], seed)
                };
                let share = (0.5 + set.twin.tartan_share * patch(self.seed ^ 11)).clamp(0.0, 1.0);
                let albite = share * set_of(q[1], across, up, self.seed ^ 7);
                let pericline = (1.0 - share) * set_of(across, q[1], up, self.seed ^ 9);
                // One individual can fill a place.
                let calm = set.twin.tartan_calm * patch(self.seed ^ 13);
                u8::from(albite + pericline + calm > 0.0)
            }
            Twinning::Lamellar => ladder(q[0], self.lamella_um, self.seed),
            Twinning::Strain => {
                // Three planes can slip, 120 degrees from each other about c: one set of lamellae, often a second across.
                let set_of = |[x, y, z]: Vec3, side: u64| {
                    let s = (q[0] * x + q[1] * y + q[2] * z)
                        / (set.twin.strain_spacing * self.lamella_um);
                    let k = s.floor();
                    let h = hash_cell([k as i64, 1, side as i64], self.seed);
                    let place = set.twin.strain_place * unit(h);
                    let spread = set.twin.strain_width_spread * (2.0 * unit(hash(h ^ 0x51)) - 1.0);
                    unit(hash(h)) < set.twin.strain_present
                        && s - k > place
                        && s - k < place + set.twin.strain_width * (1.0 + spread)
                };
                if set_of(crystal.twin_pole, 1) {
                    1
                } else if unit(hash(self.seed ^ 0x2E)) < set.twin.strain_second
                    && set_of(crystal.second_pole(), 2)
                {
                    2
                } else {
                    0
                }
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
    /// Where the ray passes, for this crystal.
    at: [f64; 2],
    outline: Cell<Option<Vec3>>,
    /// Height at which this outline is drawn.
    level: f64,
    /// The ray is surely out of the crystal beyond these heights.
    outer: [f64; 2],
    /// The ray is surely inside between these heights.
    inner: [f64; 2],
    /// The ray does not even pass close to it.
    aside: bool,
    /// Where the ray meets the faces, for a crystal cut by planes.
    path: Option<Path>,
    /// The same for a rounded grain.
    round: Option<Round>,
}

/// What a [`Block::patch`] of rays may meet: crystals, and cells of the matrix.
pub struct Patch {
    crystals: Vec<u32>,
    cells: Rc<[u32]>,
    /// Disc that holds the same rays before the rock flowed, if it did.
    from: Option<([f64; 2], f64)>,
    /// For a slide cut across another one.
    lump: Option<Rc<Lump>>,
}

/// The same for one ray, which knows how it crosses the crystals.
pub struct Nearby {
    crystals: Vec<Near>,
    /// Without them, those of the bucket.
    cells: Option<Rc<[u32]>>,
    /// See [`Block::before`].
    from: [f64; 2],
    /// For a slide cut across another one, instead of all the rest.
    lump: Option<Rc<Lump>>,
}

impl Nearby {
    fn of(lump: Rc<Lump>) -> Self {
        Self { crystals: Vec::new(), cells: None, from: [0.0; 2], lump: Some(lump) }
    }
}

impl Near {
    /// The same height on the ray, where this crystal is drawn.
    fn point(&self, p: Vec3) -> Vec3 {
        [self.at[0], self.at[1], p[2]]
    }
}

/// Everywhere along a ray.
const ANYWHERE: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];

/// Path of a vertical ray through a crystal cut by planes. The outline is the same at every height, so
/// that one calculation replaces [`Block::inside`] at each of them.
struct Path {
    start: Vec3,
    climb: Vec3,
    /// Heights between which it is inside, once the irregular outline is known.
    real: Cell<Option<[f64; 2]>>,
}

/// Path of a vertical ray through a rounded or angular grain. Its outline changes little from one height to another:
/// known once, with how much it can change, it settles most heights without being computed again.
struct Round {
    start: Vec3,
    climb: Vec3,
    /// How much the outline can move, for a size of 1.
    more: f64,
    /// Heights that are surely out, then surely in, as in [`Near`]. First without the irregular outline, which many
    /// rays do not need, then with it.
    known: Cell<Option<[[f64; 2]; 2]>>,
    /// Depth of the middle of the slide in an angular fragment.
    still: Cell<Option<f64>>,
    finer: Cell<Option<[[f64; 2]; 2]>>,
}

impl Round {
    /// Heights where the path, moved by `shift`, is closer to the centre than `radius`.
    fn ball(&self, shift: Vec3, radius: f64) -> [f64; 2] {
        let start: Vec3 = std::array::from_fn(|k| self.start[k] + shift[k]);
        let (a, b) = (dot(self.climb, self.climb), dot(start, self.climb));
        let inside = b * b - a * (dot(start, start) - radius * radius);
        if inside < 0.0 || radius <= 0.0 {
            return NOWHERE;
        }
        [(-b - inside.sqrt()) / a, (-b + inside.sqrt()) / a]
    }
}

const NOWHERE: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];

fn between(z: f64, heights: [f64; 2]) -> bool {
    z >= heights[0] && z <= heights[1]
}

/// Part of `heights` where a ray is behind every plane, each moved outwards by `more`.
fn clip(
    mut heights: [f64; 2],
    planes: impl Iterator<Item = (Vec3, f64)>,
    start: Vec3,
    climb: Vec3,
    more: f64,
) -> [f64; 2] {
    for (n, d) in planes {
        let (gap, slope) = (d + more - dot(n, start), dot(n, climb));
        if slope.abs() < 1e-12 {
            if gap < 0.0 {
                return NOWHERE;
            }
        } else if slope > 0.0 {
            heights[1] = heights[1].min(gap / slope);
        } else {
            heights[0] = heights[0].max(gap / slope);
        }
        if heights[0] > heights[1] {
            return NOWHERE;
        }
    }
    heights
}

/// Same as [`clip`] for a sheet of mica, which bends along its pole and thins out along z: a face
/// counts only on its own side of the sheet, where thinning brings it closer.
fn sheet_heights(
    mut heights: [f64; 2],
    grain: &Grain,
    material: &Material,
    size: Vec3,
    start: Vec3,
    climb: Vec3,
    more: f64,
) -> [f64; 2] {
    // The noise that bends the sheets stays within 1.23.
    let bend: Vec3 = grain.curl.as_ref().map_or([0.0; 3], |c| {
        std::array::from_fn(|k| 1.25 * (c.height * c.frame[0][k] / size[k]).abs())
    });
    for (n, d) in &material.crystal.faces {
        let play: f64 = (0..3).map(|k| n[k].abs() * bend[k]).sum();
        let (gap, slope) = (d + more + play + 1e-9 - dot(*n, start), dot(*n, climb));
        if slope.abs() < 1e-9 {
            continue;
        }
        let mut end = gap / slope;
        if n[2].abs() > 1e-9 {
            // Where the point leaves the side of the face.
            let (gap, side) = (bend[2] + 1e-9 - n[2].signum() * start[2], n[2].signum() * climb[2]);
            if side.abs() < 1e-9 || (side > 0.0) != (slope > 0.0) {
                continue;
            }
            let other = gap / side;
            end = if slope > 0.0 { end.max(other) } else { end.min(other) };
        }
        if slope > 0.0 {
            heights[1] = heights[1].min(end);
        } else {
            heights[0] = heights[0].max(end);
        }
    }
    heights
}

fn sheet_ends(set: &Settings, q: Vec3, rough: f64, seed: u64) -> Vec3 {
    let sheet =
        [q[0] / set.mica.frill_um[0], q[1] / set.mica.frill_um[1], q[2] / set.mica.frill_um[2]];
    let coarse = q.map(|v| v / set.mica.fray_um);
    let frill = noises(sheet, [seed, seed ^ 1]);
    let fray = noises(coarse, [seed ^ 8, seed ^ 9]);
    let end = |k: usize| rough * (set.mica.frill * frill[k] + set.mica.fray * fray[k]);
    [end(0), end(1), 0.0]
}

impl Block {
    /// Crystal of a mineral of the rock or of its fragments, as the catalogue describes it.
    pub(crate) fn crystal(&self, mineral: &str) -> Option<Crystal> {
        self.materials.iter().find_map(|m| match &m.inside {
            Some(inside) => inside.crystal(mineral),
            None => (m.is_crystal() && m.phase.mineral == mineral).then(|| m.crystal.clone()),
        })
    }

    pub fn new(
        rock: &Rock,
        catalog: &Catalog,
        width_um: f64,
        height_um: f64,
        thickness_um: f64,
        seed: u64,
    ) -> Result<Self, RockError> {
        rock.check(catalog)?;
        let set = Arc::new(rock.settings.clone());
        let known = Arc::new(catalog.clone());
        // Told before it fills the memory of the computer.
        let grains = expected_grains(rock, width_um, height_um, thickness_um);
        if grains.is_nan() || grains > set.precision.most_grains {
            return Err(RockError::Recipe(format!(
                "this section of {:.4} x {:.4} mm would hold about {:.3} million grains, too many for the memory of most computers: \
                 lower pixel_um or the size of the image, or raise the setting precision.most_grains (now {:.3} million)",
                1e-3 * width_um,
                1e-3 * height_um,
                1e-6 * grains,
                1e-6 * set.precision.most_grains
            )));
        }
        let mut materials = rock
            .phases
            .iter()
            .map(|p| Material::new(p, &known, &set))
            .collect::<Result<Vec<_>, _>>()?;
        for m in 0..materials.len() {
            materials[m].tilt = rock.foliation.tilt_deg.to_radians();
            materials[m].lineation = rock.foliation.lineation_deg.to_radians();
            materials[m].seed = hash(seed ^ 0xD0);
            if let Some(held) = materials[m].phase.inclusions.clone().filter(|h| h.share > 0.0) {
                let phase = Phase { mineral: held.mineral, ..Phase::void("") };
                let guest = Material::new(&phase, &known, &set)?;
                materials[m].guest = Some((
                    materials.len(),
                    guest.optics.map(|o| (o, guest.crystal.optical_axes(None))),
                ));
                materials.push(guest);
            }
            let Some(r) = materials[m].phase.alteration.replaced.clone() else { continue };
            // The replacing mineral is a material of its own, never placed as grains.
            let mut phase = materials[m].phase.clone();
            (phase.mineral, phase.fraction, phase.habit) = (r.by, 0.0, Habit::Crystal);
            (phase.alteration.replaced, phase.inside.myrmekite) = (None, 0.0);
            phase.inclusions = None;
            phase.color = Default::default();
            phase.composition = Composition { mean: None, ..phase.composition };
            let rim = Material::new(&phase, &known, &set)?;
            materials[m].rim =
                Some((materials.len(), rim.optics.map(|o| (o, rim.crystal.optical_axes(None)))));
            materials.push(rim);
        }
        let gap_um = 0.5 * rock.damage.open_contacts_um;
        let resin = materials.len();
        if gap_um > 0.0 {
            // One material and one grain hold the resin of all the open contacts; they are never placed.
            let phase = Phase::void(PORE);
            materials.push(Material::new(&phase, &known, &set)?);
        }
        let own = materials.len();
        let size = (rock.mosaic.size_um * 0.5).clamp(20.0, 120.0);
        let buckets = Buckets {
            size,
            columns: (width_um / size).ceil().max(1.0) as usize,
            rows: (height_um / size).ceil().max(1.0) as usize,
        };
        let count = buckets.columns * buckets.rows;
        let mut block = Self {
            lining_um: materials
                .iter()
                .filter(|m| m.phase.habit == Habit::Mosaic)
                .filter_map(|m| m.phase.alteration.replaced.as_ref())
                // The noise that modulates it stays within 2.2.
                .map(|r| {
                    let [mean, spread] = set.replacement.edge;
                    r.edge_um * (mean.abs() + 2.2 * spread.abs())
                })
                .fold(gap_um * (1.0 + 2.2 * set.gap.uneven), f64::max),
            rounded: materials.iter().any(|m| m.phase.habit == Habit::Rounded),
            materials,
            grains: Arc::default(),
            thickness_um,
            base_um: 0.0,
            level_um: 0.5 * thickness_um,
            known: [0.0, thickness_um],
            own,
            adopted: HashMap::new(),
            shapes: Arc::default(),
            cells: Arc::default(),
            along: [0..0, 0..0, 0..0],
            shapes_in: vec![Vec::new(); count],
            zircons_in: vec![Vec::new(); count],
            cells_in: Vec::new(),
            buckets,
            suture: rock.mosaic.suture_um,
            suture_scale: (rock.mosaic.size_um * set.mosaic.suture_size)
                .max(set.mosaic.suture_min_um),
            side: width_um,
            flattening: rock.mosaic.flattening,
            cube: rock.mosaic.size_um,
            cube_spread: rock.mosaic.size_spread,
            seed,
            breaks: Breaks::new(rock.damage.breaks, seed, set.clone()),
            gap: None,
            wrap: None,
            layers: (rock.foliation.layers.as_ref())
                .map(|l| Layers::new(l, rock.foliation.tilt_deg.to_radians(), &set, seed)),
            oblique: None,
            set: set.clone(),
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
        let wanted: usize = (0..block.materials.len())
            .filter(|&m| block.materials[m].phase.habit != Habit::Mosaic)
            .map(|m| target(&block, m).round() as usize)
            .sum();
        let step = Step::new("crystals", wanted as u64);
        let rounded: Vec<usize> = (0..block.materials.len())
            .filter(|&m| block.materials[m].phase.habit == Habit::Rounded)
            .filter(|&m| {
                let phase = &block.materials[m].phase;
                !phase.placement.loose && !phase.placement.wrapped && phase.fraction > 0.0
            })
            .collect();
        let wrapped = |block: &Self, m: usize| block.materials[m].phase.placement.wrapped;
        // The hard grains first: the rest flowed around them.
        for m in (0..own).filter(|&m| wrapped(&block, m)).collect::<Vec<_>>() {
            let count = target(&block, m).round() as usize;
            block.place_crystals(m, extent, count, &mut free, &mut rng);
        }
        block.flow(extent, rock.foliation.tilt_deg.to_radians(), &mut free);
        for m in 0..block.materials.len() {
            if block.materials[m].phase.habit == Habit::Mosaic || wrapped(&block, m) {
                continue;
            }
            if rounded.len() < 2 || !rounded.contains(&m) {
                let count = target(&block, m).round() as usize;
                block.place_crystals(m, extent, count, &mut free, &mut rng);
                continue;
            }
            if m != rounded[0] {
                continue;
            }
            // Rounded grains share their contacts, whatever their mineral: each takes a little from
            // those already there. All kinds grow together, and are counted again after each turn.
            let points: Vec<Vec3> = free.iter().flatten().copied().collect();
            let mut held = vec![0usize; block.materials.len()];
            for turn in 1..=set.precision.fill_turns {
                for &k in &rounded {
                    let wanted = target(&block, k) * turn as f64 / set.precision.fill_turns as f64;
                    let missing = (wanted - held[k] as f64).max(0.0).round() as usize;
                    block.place_crystals(k, extent, missing, &mut free, &mut rng);
                }
                held = block.count_crystals(&points);
            }
        }
        // Placing also looks above and below the slide; from here on, only the slide matters.
        let mut shapes_in = std::mem::take(&mut block.shapes_in);
        shapes_in.par_iter_mut().enumerate().for_each(|(b, ids)| {
            ids.retain(|&id| {
                let grain = block.shapes[id as usize].grain;
                !block.misses(&block.grains[grain as usize], b)
            });
        });
        block.shapes_in = shapes_in;
        block.fill_matrix(rock, [width_um, height_um], probes, &free, &mut rng);
        if gap_um > 0.0 {
            let mut own = Rng::new(hash(seed ^ 0x6A9));
            let middle = [0.5 * width_um, 0.5 * height_um, 0.5 * thickness_um];
            let grain = block.materials[resin].grain(resin, middle, width_um, &mut own);
            block.gap = Some((block.grains.len() as u32, gap_um));
            Arc::make_mut(&mut block.grains).push(grain);
        }
        step.made(block.grains.len());
        drop(step);
        block.take_fragments(catalog, extent, &mut rng)?;
        Ok(block)
    }

    /// One block of each parent rock, and a random place in it for every fragment.
    /// Only what the slide shows of them is needed: a fragment wider than the image takes no more than it.
    fn take_fragments(
        &mut self,
        catalog: &Catalog,
        extent: [f64; 2],
        rng: &mut Rng,
    ) -> Result<(), RockError> {
        let set = self.set.clone();
        let mut plans = Vec::new();
        for m in 0..self.materials.len() {
            let Some(source) = &self.materials[m].phase.rock else { continue };
            let mut rock = source.rock()?;
            // It keeps its own settings and minerals, on top of those of the whole rock.
            rock.settings = set.with(&rock.settings.changes())?;
            // Each fragment, the middle of what is seen of it, and the radius of a disc that holds it.
            let mut pieces: Vec<(u32, [f64; 2], f64)> = Vec::new();
            let mut largest: f64 = 100.0;
            for shape in self.shapes.iter() {
                if self.grains[shape.grain as usize].material == m {
                    let center = self.grains[shape.grain as usize].center;
                    let ends = [0, 1].map(|k| {
                        let end = |v: f64| v.clamp(0.0, extent[k]);
                        [end(center[k] - shape.radius), end(center[k] + shape.radius)]
                    });
                    let half = ends.map(|e| 0.5 * (e[1] - e[0]));
                    let radius = half[0].hypot(half[1]).min(shape.radius);
                    pieces.push((shape.grain, ends.map(|e| 0.5 * (e[0] + e[1])), radius));
                    largest = largest.max(shape.radius);
                }
            }
            // The size of a mineral of the mosaic is that of the mosaic.
            let grown = rock.phases.iter().filter(|p| p.habit != Habit::Mosaic);
            let coarsest = grown.map(|p| p.size_um).fold(rock.mosaic.size_um, f64::max);
            // Enough crystals to keep the proportions, and room for the fragments not to look alike.
            let widest = pieces.iter().map(|p| 2.0 * p.2).fold(100.0, f64::max);
            let area = self.materials[m].phase.fraction * extent[0] * extent[1];
            let needed = widest
                .max(set.precision.fragment_crystals * coarsest)
                .max((set.precision.fragment_room * area).sqrt());
            // Long fragments, such as veins, repeat their parent rock.
            let side = needed
                .min(2.0 * largest + f64::max(2.0 * largest, 2.0 * coarsest))
                .min(set.precision.largest_fragment_um);
            let seed = rng.next_u64();
            for (grain, middle, radius) in &pieces {
                let grain = &mut Arc::make_mut(&mut self.grains)[*grain as usize];
                grain.piece = Some(Piece::draw(side, grain.center, *middle, *radius, rng));
            }
            plans.push((m, rock, side, seed, pieces));
        }
        if plans.is_empty() {
            return Ok(());
        }
        let step = Step::new("fragments", plans.len() as u64);
        step.made(plans.iter().map(|p| p.4.len()).sum());
        let parents: Vec<Result<Self, RockError>> = plans
            .par_iter()
            .map(|(_, rock, side, seed, _)| {
                let changed = (!rock.minerals.is_empty())
                    .then(|| catalog.with(&rock.minerals))
                    .transpose()?;
                let catalog = changed.as_ref().unwrap_or(catalog);
                step.tick(0);
                let inside = Self::new(rock, catalog, *side, *side, self.thickness_um, *seed);
                step.tick(1);
                inside
            })
            .collect();
        for ((m, ..), inside) in plans.iter().zip(parents) {
            self.materials[*m].inside = Some(Box::new(inside?));
        }
        self.number_pieces()
    }

    /// Gives each fragment a range of numbers for the grains of its parent rock, after those of this block.
    fn number_pieces(&mut self) -> Result<(), RockError> {
        let mut first = self.grains.len() as u64;
        if self.materials.iter().all(|m| m.inside.is_none()) {
            return Ok(());
        }
        for grain in Arc::make_mut(&mut self.grains) {
            let Some(piece) = &mut grain.piece else { continue };
            if let Some(inside) = &self.materials[grain.material].inside {
                piece.first = first as u32;
                first += inside.grains.len() as u64;
            }
        }
        if first > u64::from(u32::MAX - 1) {
            return Err(RockError::Recipe("too many fragments: cut a smaller section".into()));
        }
        Ok(())
    }

    /// Place in the section of the points of the parent rock of a fragment, around the image that holds `near`: a
    /// parent rock repeats itself in a long fragment. The other way round is [`Self::enter`].
    pub(crate) fn leave(&self, fragment: u32, near: Vec3) -> Option<impl Fn(Vec3) -> Option<Vec3>> {
        let grain = &self.grains[fragment as usize];
        let (center, piece) = (grain.center, grain.piece?);
        let side = self.materials[grain.material].inside.as_ref()?.side;
        let (s, c) = piece.turn.sin_cos();
        let (x, y) = (near[0] - center[0], near[1] - center[1]);
        let start = [piece.origin[0] + c * x + s * y, piece.origin[1] - s * x + c * y]
            .map(|v| (v / side).floor() * side);
        Some(move |q: Vec3| {
            let inside = (0..2).all(|k| (0.0..side).contains(&q[k]));
            let u = q[0] + start[0] - piece.origin[0];
            let v = q[1] + start[1] - piece.origin[1];
            inside.then(|| [center[0] + c * u - s * v, center[1] + s * u + c * v, q[2]])
        })
    }

    /// Parent rock of a fragment, and the same point there.
    pub fn enter(&self, fragment: u32, p: Vec3) -> Option<(&Self, Piece, Vec3)> {
        self.enter_grain(&self.grains[fragment as usize], p)
    }

    pub(crate) fn enter_grain(&self, grain: &Grain, p: Vec3) -> Option<(&Self, Piece, Vec3)> {
        let piece = grain.piece?;
        let inside = self.materials[grain.material].inside.as_ref()?;
        let (s, c) = piece.turn.sin_cos();
        let (x, y) = (p[0] - grain.center[0], p[1] - grain.center[1]);
        let wrap = |v: f64| v.rem_euclid(inside.side);
        let q =
            [wrap(piece.origin[0] + c * x + s * y), wrap(piece.origin[1] - s * x + c * y), p[2]];
        Some((inside, piece, q))
    }

    /// Bottom and top of the slide.
    fn slide(&self) -> [f64; 2] {
        [self.base_um, self.base_um + self.thickness_um]
    }

    fn middle(&self) -> f64 {
        self.base_um + 0.5 * self.thickness_um
    }

    /// Fragment that holds a grain of [`Self::adopt`], and its number in the parent rock.
    pub(crate) fn adopted_from(&self) -> HashMap<u32, (u32, u32)> {
        self.adopted.iter().map(|(&from, &rank)| (rank, from)).collect()
    }

    /// Rank among the grains of this block of a grain of a parent rock, if a slide met it.
    pub(crate) fn adopted_as(&self, fragment: u32, inner: u32) -> Option<u32> {
        self.adopted.get(&(fragment, inner)).copied()
    }

    /// The parent rocks of the fragments: rank of the fragments among the materials, and of its first material.
    pub(crate) fn parents(&self) -> impl Iterator<Item = (usize, usize, &Self)> {
        let mut shift = self.own;
        self.materials[..self.own].iter().enumerate().filter_map(move |(m, material)| {
            let inside = material.inside.as_deref()?;
            let first = shift;
            shift += inside.materials.len();
            Some((m, first, inside))
        })
    }

    /// Size of a parent rock along x and y.
    pub(crate) fn sides(&self) -> [f64; 2] {
        [self.side; 2]
    }

    /// Replaces the numbers of the inner grains in use by those of real grains of this block.
    /// `ids` must be sorted. Returns the new number of each, and how far its materials moved.
    pub fn adopt(&mut self, ids: &[u32]) -> Vec<(u32, u16)> {
        // Materials of the parent rocks come after those of the recipe.
        let mut parents = Vec::new();
        for m in 0..self.materials.len() {
            if let Some(inside) = &self.materials[m].inside {
                let (shift, more) = (self.materials.len(), inside.materials.clone());
                self.materials.extend(more);
                parents.push((m, shift));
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
        for inside in self.materials[..self.own].iter_mut().filter_map(|m| m.inside.as_mut()) {
            // No ray will cross them again: only their grains are of use.
            (inside.shapes_in, inside.cells_in) = (Vec::new(), Vec::new());
        }
        ids.iter()
            .map(|&id| {
                let (first, fragment, parent) = pieces[pieces.partition_point(|p| p.0 <= id) - 1];
                let (m, shift) = parents[parent];
                // Another slide of the same rock may have met it.
                let known = self.adopted.get(&(fragment, id - first)).copied();
                let rank = known.unwrap_or_else(|| {
                    let inside = self.materials[m].inside.as_ref().expect("parent");
                    let mut grain = inside.grains[(id - first) as usize].clone();
                    grain.material += shift;
                    grain.parent = Some(fragment);
                    Arc::make_mut(&mut self.grains).push(grain);
                    let rank = self.grains.len() as u32 - 1;
                    self.adopted.insert((fragment, id - first), rank);
                    rank
                });
                (rank, shift as u16)
            })
            .collect()
    }

    /// Mean number of crystals and matrix cells to test per bucket: the cost of a lookup.
    pub fn density(&self) -> (f64, f64) {
        let mean = |v: &[Vec<u32>]| v.iter().map(Vec::len).sum::<usize>() as f64 / v.len() as f64;
        (mean(&self.shapes_in), mean(&self.cells_in))
    }

    /// Whether a material is one of the hard grains, drawn where they are.
    fn is_hard(&self, material: usize) -> bool {
        self.wrap.is_some() && self.materials[material].phase.placement.wrapped
    }

    /// Bends the rock around its hard grains, all of them placed. The points of `free` move with it.
    fn flow(&mut self, extent: [f64; 2], tilt: f64, free: &mut [Vec<Vec3>]) {
        if !self.materials.iter().any(|m| m.phase.placement.wrapped) {
            return;
        }
        let set = &self.set.wrap;
        let mut wrap = Wrap::new(set.reach, set.least, extent, tilt);
        for shape in self.shapes.iter() {
            let grain = &self.grains[shape.grain as usize];
            wrap.add(grain.center, &grain.outline_rotation(), self.half_axes(grain), None);
        }
        self.wrap = Some(wrap);
        let points: Vec<Vec3> = free.iter_mut().flat_map(std::mem::take).collect();
        for p in points {
            let [x, y] = self.before([p[0], p[1]]);
            free[self.buckets.index(x, y)].push([x, y, p[2]]);
        }
    }

    fn half_axes(&self, grain: &Grain) -> Vec3 {
        let stretch = self.materials[grain.material].phase.shape.stretch;
        stretch.map(|s| 0.5 * s * grain.size_um)
    }

    /// Where the rock under a point of the slide was before it flowed around its hard grains.
    fn before(&self, at: [f64; 2]) -> [f64; 2] {
        self.wrap.as_ref().map_or(at, |w| w.undo(at, self.level_um))
    }

    /// The point where a grain is drawn, for a point of the slide, and how much the rock turned there, in radians.
    pub fn drawn(&self, grain: u32, p: Vec3) -> (Vec3, f64) {
        if let Some(oblique) = &self.oblique {
            return oblique.drawn(grain, p);
        }
        let Some(wrap) = &self.wrap else { return (p, 0.0) };
        if self.is_hard(self.grains[grain as usize].material) {
            return (p, 0.0);
        }
        let [x, y] = self.before([p[0], p[1]]);
        ([x, y, p[2]], wrap.turn([p[0], p[1]], self.level_um))
    }

    /// Number of points held by the crystals of each material.
    fn count_crystals(&self, points: &[Vec3]) -> Vec<usize> {
        let holders: Vec<Option<usize>> = points
            .par_iter()
            .with_min_len(256)
            .map(|p| {
                let own = |id: &u32| self.wrap.is_none() || !self.is_hard_shape(*id);
                let ids = self.shapes_in[self.buckets.index(p[0], p[1])].iter().copied();
                let near = self.crossed(ids.filter(own), [p[0], p[1]], [p[0], p[1]]);
                let id = self.crystal_among(&near, *p)?;
                Some(self.grains[id as usize].material)
            })
            .collect();
        let mut held = vec![0; self.materials.len()];
        for m in holders.into_iter().flatten() {
            held[m] += 1;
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
    ) {
        let set = self.set.clone();
        let phase = self.materials[m].phase.clone();
        let mut taken = 0;
        let mut misses = 0;
        // Clustered crystals of the earlier phases.
        let clustered = |g: u32| {
            self.materials[self.grains[g as usize].material].phase.placement.clustering > 0.0
        };
        let mut hosts: Vec<u32> = (0..self.shapes.len() as u32)
            .filter(|&id| {
                phase.placement.clustering > 0.0 && clustered(self.shapes[id as usize].grain)
            })
            .collect();
        let mut branches: Vec<(Grain, f64)> = Vec::new();
        while !branches.is_empty() || (taken < target && misses < 20_000) {
            if let Some((grain, radius)) = branches.pop() {
                taken += self.add_crystal(grain, radius, free, usize::MAX).map_or(0, |(n, _)| n);
                continue;
            }
            let spread = phase.shape.size_spread;
            let limit = self.set.shape.size_limit;
            let size = phase.size_um * (spread * rng.normal().clamp(-limit, limit)).exp();
            let material = &self.materials[m];
            let radius = material.radius(size);
            let mut center = [
                rng.range(-radius, width + radius),
                rng.range(-radius, height + radius),
                rng.range(-radius, self.thickness_um + radius),
            ];
            if !hosts.is_empty() && rng.uniform() < phase.placement.clustering {
                let host = &self.shapes[hosts[rng.next_u64() as usize % hosts.len()] as usize];
                let from = self.grains[host.grain as usize].center;
                let (s, c) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
                let gap =
                    rng.range(set.cluster.gap[0], set.cluster.gap[1]) * (host.radius + radius);
                center = [
                    from[0] + gap * c,
                    from[1] + gap * s,
                    from[2] + set.cluster.depth * radius * rng.normal(),
                ];
            }
            // Growing inside an earlier crystal is not possible.
            if self.is_taken(center) || self.is_unwelcome(m, center, rng) {
                misses += 1;
                continue;
            }
            let grain = self.materials[m].grain(m, center, size, rng);
            if phase.placement.loose && self.touches(&grain, radius, rng) {
                misses += 1;
                continue;
            }
            if phase.placement.branches > 0 {
                branches = self.branches(&grain, [width, height], phase.placement.branches);
            }
            // The last crystal holds more than what is missing. It is kept with the chance that makes the share right
            // on average: always kept, large crystals would be too many in small images.
            let mut own = Rng::new(hash(self.seed ^ 0x1A57 ^ (self.shapes.len() as u64) << 24));
            let most = ((target - taken) as f64 / own.uniform().max(1e-9)) as usize;
            let Some((claimed, id)) = self.add_crystal(grain, radius, free, most) else { break };
            if claimed == 0 {
                // A vein that misses the slide shows no branch.
                branches.clear();
            }
            misses = if claimed == 0 { misses + 1 } else { 0 };
            taken += claimed;
            tick(claimed as u64);
            if phase.placement.clustering > 0.0 && claimed > 0 {
                hosts.push(id);
            }
        }
    }

    /// Whether a crystal is refused at a place, because its phase prefers the other layers.
    fn is_unwelcome(&self, material: usize, p: Vec3, rng: &mut Rng) -> bool {
        let layering = self.materials[material].phase.placement.layering;
        self.layers
            .as_ref()
            .filter(|_| layering != 0.0)
            .is_some_and(|l| rng.uniform() >= l.welcome(p, layering))
    }

    /// How much each phase of the matrix is at home at a place, from 0 to 1.
    fn at_home(&self, material: usize, p: Vec3) -> f64 {
        let layering = self.materials[material].phase.placement.layering;
        self.layers.as_ref().map_or(1.0, |l| l.welcome(p, layering))
    }

    /// Adds a crystal to the block, and takes the points of `free` that it holds. Gives how many, and its rank.
    /// It is left out when it holds more than `most`.
    fn add_crystal(
        &mut self,
        grain: Grain,
        radius: f64,
        free: &mut [Vec<Vec3>],
        most: usize,
    ) -> Option<(usize, u32)> {
        let center = grain.center;
        let mut held: Vec<(usize, Vec3)> = Vec::new();
        for b in self.buckets.covering(center[0], center[1], radius) {
            if self.misses(&grain, b) {
                continue;
            }
            free[b].retain(|&p| {
                let inside = self.holds(&grain, radius, p, self.level_um, &Cell::new(None));
                if inside {
                    held.push((b, p));
                }
                !inside
            });
        }
        if held.len() > most {
            held.into_iter().for_each(|(b, p)| free[b].push(p));
            return None;
        }
        let id = self.shapes.len() as u32;
        let zircon = self.materials[grain.material].crystal.radioactive;
        let halo = if zircon { self.set.halo.radius_um } else { 0.0 };
        for b in self.buckets.covering(center[0], center[1], radius + halo) {
            self.shapes_in[b].push(id);
            if zircon {
                self.zircons_in[b].push(id);
            }
        }
        Arc::make_mut(&mut self.shapes).push(Shape {
            grain: self.grains.len() as u32,
            radius,
            center,
        });
        Arc::make_mut(&mut self.grains).push(grain);
        Some((held.len(), id))
    }

    /// Thinner veins that leave a vein, or each other, each from a place of the image: grain and radius.
    fn branches(&self, vein: &Grain, [width, height]: [f64; 2], count: u32) -> Vec<(Grain, f64)> {
        let set = &self.set.vein;
        let material = &self.materials[vein.material];
        let stretch = material.phase.shape.stretch;
        // From the centre of a sheet to its tip.
        let tip = |grain: &Grain, way: Vec3| {
            1.0 / material.deepest(apply_inverse(&grain.rotation, way), grain).0.max(1e-9)
        };
        let mut rng = Rng::new(hash(vein.seed ^ 0xB4A9));
        let mut out: Vec<(Grain, f64)> = Vec::new();
        for _ in 0..200 {
            if out.len() >= count as usize {
                break;
            }
            // One in three leaves another branch.
            let from = match out.len() {
                0 => vein,
                _ if rng.uniform() < 0.67 => vein,
                n => &out[rng.next_u64() as usize % n].0,
            };
            let pole = apply(&from.rotation, [0.0, 1.0, 0.0]);
            let flat = pole[0].hypot(pole[1]);
            if flat < 0.2 {
                break;
            }
            // Trace of the vein in the slide.
            let way = [-pole[1] / flat, pole[0] / flat, 0.0];
            let z = self.middle();
            let drop = (from.center[2] - z) * pole[2] / flat;
            let foot =
                [from.center[0] + drop * pole[0] / flat, from.center[1] + drop * pole[1] / flat, z];
            let t = 0.95 * tip(from, way) * (2.0 * rng.uniform() - 1.0);
            let mut start: Vec3 = std::array::from_fn(|k| foot[k] + t * way[k]);
            if !((0.0..width).contains(&start[0]) && (0.0..height).contains(&start[1])) {
                continue;
            }
            let wave = self.waviness(from, material, start)[1];
            start = std::array::from_fn(|k| start[k] - wave * pole[k]);
            let [least, most] = set.branch_size;
            let size = from.size_um * rng.range(least, most);
            let [low, high] = set.branch_angle_deg.map(f64::to_radians);
            let side = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            let turn = rotation([0.0, 0.0, 1.0], side * rng.range(low, high));
            let ahead = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            let way = apply(&turn, way).map(|v| ahead * v);
            let mut grain = material.grain(vein.material, start, size, &mut rng);
            grain.rotation = mul(&turn, &from.rotation);
            // It starts on the wall of its vein, whatever its own steps.
            let pole = apply(&grain.rotation, [0.0, 1.0, 0.0]);
            let far = tip(&grain, way) - 0.5 * stretch[1] * from.size_um;
            grain.center = std::array::from_fn(|k| start[k] + far * way[k]);
            let wave = self.waviness(&grain, material, start)[1];
            grain.center = std::array::from_fn(|k| grain.center[k] + wave * pole[k]);
            out.push((grain, material.radius(size)));
        }
        out.reverse();
        out
    }

    /// Tests points taken at random in the grain against the crystals already there.
    fn touches(&self, grain: &Grain, radius: f64, rng: &mut Rng) -> bool {
        (0..240).any(|_| {
            let (sin, cos) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
            let r = radius * rng.uniform().sqrt();
            let z = rng.range(0.0, self.thickness_um);
            let p = [grain.center[0] + r * cos, grain.center[1] + r * sin, z];
            // A little beyond the outline, so that some resin remains between the grains.
            let gap = self.set.shape.clearance * r;
            let beyond: Vec3 = [p[0] + gap * cos, p[1] + gap * sin, z];
            self.holds(grain, radius, p, self.level_um, &Cell::new(None))
                && (self.is_taken(p) || self.is_taken(beyond))
        })
    }

    fn fill_matrix(
        &mut self,
        rock: &Rock,
        [width, height]: [f64; 2],
        probes: usize,
        free: &[Vec<Vec3>],
        rng: &mut Rng,
    ) {
        let h = rock.mosaic.size_um;
        let flat = rock.mosaic.flattening;
        let margin = 2.0 * h + 2.0 * self.suture;
        // One random seed per cube, in a frame where flattened grains are round.
        let steps = |low: f64, high: f64| (low / h).floor() as i64..(high / h).ceil() as i64;
        let along = [
            steps(-margin, width + margin),
            steps(-margin, height * flat + margin),
            steps(-margin, self.thickness_um + margin),
        ];
        self.along = along.clone();
        for k in along[2].clone() {
            for j in along[1].clone() {
                for i in along[0].clone() {
                    let seed = [i, j, k].map(|c| (c as f64 + rng.uniform()) * h);
                    let weight = h * h * rock.mosaic.size_spread * rng.uniform();
                    Arc::make_mut(&mut self.cells).push(Seed { seed, weight, grain: u32::MAX });
                }
            }
        }
        self.list_cells(rock.damage.open_contacts_um > 0.0);
        let mut volume = vec![0usize; self.cells.len()];
        let owners: Vec<Vec<usize>> = free
            .par_iter()
            .map(|points| points.iter().map(|p| self.cell_at(*p)).collect())
            .collect();
        for c in owners.into_iter().flatten() {
            volume[c] += 1;
        }
        let phases: Vec<usize> = (0..self.materials.len())
            .filter(|&m| self.materials[m].phase.habit == Habit::Mosaic)
            .collect();
        let mut missing: Vec<f64> =
            phases.iter().map(|&m| self.materials[m].phase.fraction * probes as f64).collect();
        let wanted = missing.clone();
        // Largest cells first, so that the small ones correct the balance.
        let mut order: Vec<usize> = (0..self.cells.len()).filter(|&c| volume[c] > 0).collect();
        order.sort_by_key(|&c| std::cmp::Reverse(volume[c]));
        for c in order {
            let mut place = self.cells[c].seed;
            place[1] /= flat;
            let lacks: Vec<f64> = (phases.iter().zip(&missing))
                .map(|(&m, v)| v.max(0.0) * self.at_home(m, place))
                .collect();
            let total: f64 = lacks.iter().sum();
            let mut pick = rng.uniform() * total;
            let mut chosen = (0..phases.len())
                .max_by(|&a, &b| missing[a].total_cmp(&missing[b]))
                .expect("a matrix phase");
            for (i, v) in lacks.iter().enumerate() {
                pick -= v;
                if pick < 0.0 {
                    chosen = i;
                    break;
                }
            }
            missing[chosen] -= volume[c] as f64;
            self.add_matrix_grain(c, phases[chosen], h, rng);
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
                self.add_matrix_grain(c, m, h, rng);
            }
        }
    }

    /// Seeds that can own at least one point of each bucket.
    fn list_cells(&mut self, opens: bool) {
        let flat = self.flattening;
        let mut reach = 1.9 * self.suture;
        if opens {
            // A contact opens on both sides of the edge of a bucket.
            reach += self.lining_um;
        }
        let buckets = &self.buckets;
        let size = buckets.size;
        self.cells_in = (0..buckets.columns * buckets.rows)
            .into_par_iter()
            .map(|b| {
                let (i, j) = ((b % buckets.columns) as f64, (b / buckets.columns) as f64);
                let [bottom, top] = self.slide();
                let low = [i * size - reach, (j * size - reach) * flat, bottom - reach];
                let high =
                    [(i + 1.0) * size + reach, ((j + 1.0) * size + reach) * flat, top + reach];
                self.cells_of(low, high)
            })
            .collect();
    }

    /// The same for a box, in the frame where flattened grains are round.
    fn cells_of(&self, low: Vec3, high: Vec3) -> Vec<u32> {
        let (h, along, cells) = (self.cube, &self.along, &self.cells);
        let near = |c: &Seed| -> f64 {
            (0..3)
                .map(|a| (low[a] - c.seed[a]).max(c.seed[a] - high[a]).max(0.0).powi(2))
                .sum::<f64>()
                - c.weight
        };
        let far = |c: &Seed| -> f64 {
            (0..3)
                .map(|a| (c.seed[a] - low[a]).abs().max((high[a] - c.seed[a]).abs()).powi(2))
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
        let most = window.iter().map(|w| w.clone().count()).product();
        // Closest and farthest distances at once: the bound is known at the end.
        let mut around: Vec<(u32, f64)> = Vec::with_capacity(most);
        let mut bound = f64::MAX;
        for k in window[2].clone() {
            for j in window[1].clone() {
                for i in window[0].clone() {
                    let row = (k - along[2].start) * count(1) + (j - along[1].start);
                    let c = (row * count(0) + i - along[0].start) as u32;
                    let cell = &cells[c as usize];
                    let close = near(cell);
                    if close <= bound {
                        bound = bound.min(far(cell));
                        around.push((c, close));
                    }
                }
            }
        }
        around.iter().filter(|c| c.1 <= bound).map(|c| c.0).collect()
    }

    fn add_matrix_grain(&mut self, cell: usize, m: usize, size: f64, rng: &mut Rng) {
        let mut center = self.cells[cell].seed;
        center[1] /= self.flattening;
        let grain = self.materials[m].grain(m, center, size, rng);
        Arc::make_mut(&mut self.cells)[cell].grain = self.grains.len() as u32;
        Arc::make_mut(&mut self.grains).push(grain);
    }

    /// How far the ideal surface can lie from the real one: (roughness, distance).
    fn reach(material: &Material, size_um: f64) -> (f64, f64) {
        let rough = material.roughness(size_um);
        // Mica sheets end raggedly, each at its own length.
        (rough, 2.5 * rough * if material.crystal.mottling_deg > 0.0 { 3.0 } else { 1.0 })
    }

    /// True if a crystal cut by planes surely stays out of a bucket: one of its faces says so.
    fn misses(&self, grain: &Grain, bucket: usize) -> bool {
        let material = &self.materials[grain.material];
        if matches!(material.phase.habit, Habit::Rounded | Habit::Angular)
            || material.crystal.mottling_deg > 0.0
        {
            return false;
        }
        let half = 0.5 * self.buckets.size;
        let (i, j) = (bucket % self.buckets.columns, bucket / self.buckets.columns);
        // Those at the edge also serve the points outside.
        if i == 0 || j == 0 || i + 1 == self.buckets.columns || j + 1 == self.buckets.rows {
            return false;
        }
        let middle = [
            (2.0 * i as f64 + 1.0) * half - grain.center[0],
            (2.0 * j as f64 + 1.0) * half - grain.center[1],
            self.middle() - grain.center[2],
        ];
        let size = material.phase.shape.stretch.map(|s| s * grain.size_um);
        let shortest = size[0].min(size[1]).min(size[2]);
        let more = (Self::reach(material, grain.size_um).1 + self.lining_um) / shortest + 1e-6;
        grain.outlines().all(|turn| {
            material.crystal.faces.iter().any(|(n, d)| {
                let n = apply(&turn, std::array::from_fn(|k| n[k] / size[k]));
                let spread =
                    half * (n[0].abs() + n[1].abs()) + 0.5 * self.thickness_um * n[2].abs();
                dot(n, middle) - spread > d + more
            })
        })
    }

    /// Crystals that vertical rays may meet in a disc seen from above, first grown first. Rays that
    /// are close together share this list: sorting them out once is much quicker than for each.
    pub fn patch(&self, at: [f64; 2], radius: f64) -> Patch {
        if let Some(oblique) = &self.oblique {
            let lump = Some(Rc::new(oblique.lump(at, radius)));
            return Patch { crystals: Vec::new(), cells: Rc::new([]), from: None, lump };
        }
        if self.wrap.is_none() {
            return self.patch_of(at, radius, |_| true);
        }
        let from = self.before(at);
        let ring = (0..8).map(|k| {
            let (s, c) = (0.25 * std::f64::consts::PI * k as f64).sin_cos();
            let [x, y] = self.before([at[0] + radius * c, at[1] + radius * s]);
            (x - from[0]).hypot(y - from[1])
        });
        // The few rays that go farther look by themselves.
        let wide = 1.1 * ring.fold(0.0, f64::max);
        let mut hard = self.patch_of(at, radius, |id| self.is_hard_shape(id));
        let soft = self.patch_of(from, wide, |id| !self.is_hard_shape(id));
        hard.crystals.extend(soft.crystals);
        Patch { crystals: hard.crystals, cells: soft.cells, from: Some((from, wide)), lump: None }
    }

    fn patch_of(&self, [x, y]: [f64; 2], radius: f64, own: impl Fn(u32) -> bool) -> Patch {
        let mut listed: Vec<u32> = Vec::new();
        let mut buckets = 0;
        for b in self.buckets.covering(x, y, radius) {
            listed.extend_from_slice(&self.shapes_in[b]);
            buckets += 1;
        }
        if buckets > 1 {
            listed.sort_unstable();
            listed.dedup();
        }
        let mut kept = Vec::with_capacity(8);
        for id in listed.into_iter().filter(|&id| own(id)) {
            match self.meets(id, [x, y], radius) {
                Meets::Never => {}
                Meets::Maybe => kept.push(id),
                Meets::Fills => {
                    kept.push(id);
                    // Nothing that grew later can be seen, but rounded grains share their contacts.
                    if !self.rounded {
                        break;
                    }
                }
            }
        }
        let cells = self.cells_around([x, y], radius).into();
        Patch { crystals: kept, cells, from: None, lump: None }
    }

    /// Cells of the matrix that vertical rays may meet in a disc.
    fn cells_around(&self, [x, y]: [f64; 2], radius: f64) -> Vec<u32> {
        let mut listed: Vec<u32> = Vec::new();
        let mut buckets = 0;
        for b in self.buckets.covering(x, y, radius) {
            listed.extend_from_slice(&self.cells_in[b]);
            buckets += 1;
        }
        if buckets > 1 {
            listed.sort_unstable();
            listed.dedup();
        }
        let flat = self.flattening.max(1.0);
        // A noise of four octaves stays within 2.05 along each axis.
        let reach = radius * flat + 3.6 * self.suture * flat + 1e-6;
        let power = |c: u32, z: f64| {
            let cell = &self.cells[c as usize];
            let d = sub([x, y * self.flattening, z], cell.seed);
            dot(d, d) - cell.weight
        };
        let half = self.middle();
        let Some(first) =
            listed.iter().copied().min_by(|&a, &b| power(a, half).total_cmp(&power(b, half)))
        else {
            return listed;
        };
        // Along the ray the difference of two powers is a straight line: a cell farther than another at both ends is
        // farther everywhere.
        let ends = self.slide().map(|z| (z, power(first, z)));
        listed.retain(|&c| {
            let gap = sub(self.cells[c as usize].seed, self.cells[first as usize].seed);
            let most = 2.0 * reach * dot(gap, gap).sqrt();
            c == first || ends.iter().any(|&(z, least)| power(c, z) - least <= most)
        });
        listed
    }

    /// Whether the vertical rays of a disc meet a crystal.
    fn meets(&self, id: u32, [x, y]: [f64; 2], radius: f64) -> Meets {
        let shape = &self.shapes[id as usize];
        let half = 0.5 * self.thickness_um;
        let center = shape.center;
        let middle = [x - center[0], y - center[1], self.middle() - center[2]];
        let far = (shape.radius + radius) * (1.0 + 1e-9);
        if middle[0].powi(2) + middle[1].powi(2) > far * far * (1.0 + 1e-9) {
            return Meets::Never;
        }
        let aside = middle[0].hypot(middle[1]);
        if aside > far {
            return Meets::Never;
        }
        let grain = &self.grains[shape.grain as usize];
        let material = &self.materials[grain.material];
        if material.crystal.mottling_deg > 0.0 || grain.bow.is_some() {
            return Meets::Maybe;
        }
        let habit = material.phase.habit;
        let mut size = material.phase.shape.stretch.map(|s| s * grain.size_um);
        let shortest = size[0].min(size[1]).min(size[2]);
        let (_, reach) = Self::reach(material, grain.size_um);
        let lining = self.lining_um / shortest;
        let turn = grain.outline_rotation();
        // A plane of the crystal, seen from the disc: place of its middle, and how far the disc extends.
        let seen = |n: Vec3, size: Vec3| {
            let n = apply(&turn, std::array::from_fn(|k| n[k] / size[k]));
            (dot(n, middle), radius * n[0].hypot(n[1]) + half * n[2].abs())
        };
        if matches!(habit, Habit::Rounded | Habit::Angular) {
            let around = (reach / (grain.size_um * material.closest_face) + 1.0) * (1.0 + 1e-6);
            let bump = if habit == Habit::Rounded { 1.25 * self.set.shape.bump.abs() } else { 0.0 };
            if let Some(chip) = &grain.chip {
                size[1] /= chip.thin[0];
                size[2] /= chip.thin[1];
            }
            let nearest: Vec3 = std::array::from_fn(|k| {
                let axis = std::array::from_fn(|a| if a == k { 1.0 } else { 0.0 });
                let (place, extent) = seen(axis, size);
                (place.abs() - extent).max(0.0)
            });
            let lining = lining * 1.0f64.max(shortest / size[0].min(size[1]).min(size[2]));
            let far = dot(nearest, nearest).sqrt() > 0.5 * around * (1.0 + bump) + lining + 1e-6;
            let chipped = grain.chip.as_ref().is_some_and(|chip| {
                CHIP.iter().zip(chip.sides).any(|(n, side)| {
                    let (place, extent) = seen(*n, size);
                    place - extent > side * around + lining + 1e-6
                })
            });
            return if far || chipped { Meets::Never } else { Meets::Maybe };
        }
        if !grain.others.is_empty() {
            // Out of both crystals of a cross, or no answer.
            let out = |turn: Mat3| {
                material.crystal.faces.iter().any(|(n, d)| {
                    let n = apply(&turn, std::array::from_fn(|k| n[k] / size[k]));
                    let extent = radius * n[0].hypot(n[1]) + half * n[2].abs();
                    dot(n, middle) - extent > d + reach / shortest + lining + 1e-6
                })
            };
            return if grain.outlines().all(out) { Meets::Never } else { Meets::Maybe };
        }
        // With the outline displaced by `shift`, give or take `more`.
        let ball = (aside + radius).hypot(middle[2].abs() + half) < shape.radius;
        let judge = |shift: Vec3, more: f64| {
            let mut fills = ball;
            for (n, d) in &material.crystal.faces {
                let (place, extent) = seen(*n, size);
                let place = place + (0..3).map(|k| n[k] * shift[k] / size[k]).sum::<f64>();
                if place - extent > d + more + lining + 1e-6 {
                    return Meets::Never;
                }
                fills &= place + extent < d - more - 1e-6;
            }
            if fills {
                Meets::Fills
            } else {
                Meets::Maybe
            }
        };
        let rough = judge([0.0; 3], reach / shortest);
        let drift = self.drift(grain, material, radius);
        if rough != Meets::Maybe || drift >= reach || grain.outline.is_some() {
            return rough;
        }
        judge(self.waviness(grain, material, [x, y, self.level_um]), drift / shortest)
    }

    /// How much the waviness of an outline can change within this distance.
    fn drift(&self, grain: &Grain, material: &Material, distance: f64) -> f64 {
        let set = &self.set.shape;
        let steep = set.side_limits[1] - set.side_limits[0];
        if material.phase.placement.vein || steep <= 0.0 {
            return f64::MAX;
        }
        let rough = material.roughness(grain.size_um);
        let (scale, octaves) = material.waves(grain.size_um);
        let (mut change, mut most, mut part) = (0.0, 0.0, 1.0);
        for _ in 0..octaves {
            // Each octave is twice as fine and half as strong: the same slope.
            change += (NOISE_SLOPE * distance / scale).min(2.0 * NOISE_MOST * part);
            most += NOISE_MOST * part;
            part *= 0.5;
        }
        let side = 1.5 / steep * NOISE_SLOPE * distance / (set.side_size * grain.size_um);
        let along_an_axis = (set.side_smooth + 1.0) * change + side.min(1.0) * most;
        3.0f64.sqrt() * rough * along_an_axis
    }

    /// Prepares the crossing of a crystal by the vertical ray at (x, y).
    fn near(&self, id: u32, x: f64, y: f64) -> Near {
        let shape = &self.shapes[id as usize];
        let grain = &self.grains[shape.grain as usize];
        let material = &self.materials[grain.material];
        let c = grain.center;
        let half = (shape.radius.powi(2) - (c[0] - x).powi(2) - (c[1] - y).powi(2)).max(0.0).sqrt();
        let mut near = Near {
            shape: id,
            at: [x, y],
            outline: Cell::new(None),
            level: self.level_um,
            outer: [c[2] - half - 1e-6, c[2] + half + 1e-6],
            inner: NOWHERE,
            aside: false,
            path: None,
            round: None,
        };
        if grain.bow.is_some() {
            // No shortcut for a curved grain: each height is asked, see [`Self::holds`].
            return near;
        }
        let set = &*self.set;
        let mut size = material.phase.shape.stretch.map(|s| s * grain.size_um);
        let shortest = size[0].min(size[1]).min(size[2]);
        let reach = Self::reach(material, grain.size_um).1;
        let habit = material.phase.habit;
        // A little more than needed, against rounding.
        let around = (reach / (grain.size_um * material.closest_face) + 1.0) * (1.0 + 1e-6);
        if let Some(chip) = &grain.chip {
            size[1] /= chip.thin[0];
            size[2] /= chip.thin[1];
        }
        let m = &grain.outline_rotation();
        let (dx, dy) = (x - c[0], y - c[1]);
        let start: Vec3 =
            std::array::from_fn(|k| (m[0][k] * dx + m[1][k] * dy - m[2][k] * c[2]) / size[k]);
        let climb: Vec3 = std::array::from_fn(|k| m[2][k] / size[k]);
        if matches!(habit, Habit::Rounded | Habit::Angular) {
            let within = (2.0 - around) * (1.0 - 1e-6);
            let bump = if habit == Habit::Rounded && material.phase.mineral != AIR {
                1.25 * set.shape.bump.abs()
            } else {
                0.0
            };
            // The corners of an angular fragment are blunted by 14^0.05 at most.
            let blunt = if habit == Habit::Angular { 1.142 } else { 1.0 };
            // |start + z climb| = radius
            let (a, b) = (dot(climb, climb), dot(start, climb));
            let ball = |radius: f64| {
                let inside = b * b - a * (dot(start, start) - radius * radius);
                if inside < 0.0 || radius <= 0.0 {
                    return NOWHERE;
                }
                [(-b - inside.sqrt()) / a, (-b + inside.sqrt()) / a]
            };
            let ball_heights = ball(0.5 * around * (1.0 + bump));
            near.outer = [near.outer[0].max(ball_heights[0]), near.outer[1].min(ball_heights[1])];
            near.inner = ball(0.5 * within / blunt * (1.0 - bump));
            if let Some(chip) = &grain.chip {
                let sides = |scale: f64| {
                    CHIP.iter().zip(chip.sides).map(move |(n, side)| (*n, side * scale))
                };
                near.outer = clip(near.outer, sides(around), start, climb, 0.0);
                near.inner = clip(near.inner, sides(within / blunt), start, climb, 0.0);
            }
            if near.outer[0] > near.outer[1] {
                near.inner = NOWHERE;
            } else if reach > 0.0
                && material.phase.mineral != AIR
                // The sheets of a mica end at their own length at each height.
                && material.crystal.mottling_deg <= 0.0
            {
                let more = reach / (grain.size_um * material.closest_face);
                near.round = Some(Round {
                    start,
                    climb,
                    more,
                    known: Cell::new(None),
                    still: Cell::new(None),
                    finer: Cell::new(None),
                });
            }
            near.aside = self.lining_um <= 0.0 && !self.in_slide(near.outer);
            return near;
        }
        let faces = || material.crystal.faces.iter().copied();
        let more = reach / shortest;
        if material.crystal.mottling_deg > 0.0 {
            near.outer = sheet_heights(near.outer, grain, material, size, start, climb, more);
            near.aside = self.lining_um <= 0.0 && !self.in_slide(near.outer);
            return near;
        }
        if !grain.others.is_empty() || material.has_gulfs(grain.seed) {
            // A cross, or a crystal with gulfs, is not cut by planes alone: each height is asked, see [`Self::holds`].
            return near;
        }
        // Only what the slide holds matters.
        let [bottom, top] = self.slide();
        let slide = [near.outer[0].max(bottom - 1e-6), near.outer[1].min(top + 1e-6)];
        near.outer = clip(slide, faces(), start, climb, more + 1e-9);
        near.aside = near.outer[0] > near.outer[1];
        if near.aside && self.lining_um > 0.0 {
            let wide = more + self.lining_um / shortest + 1e-9;
            near.aside = !self.in_slide(clip(ANYWHERE, faces(), start, climb, wide));
        }
        if near.outer[0] <= near.outer[1] {
            near.inner = clip(ANYWHERE, faces(), start, climb, -more);
            near.path = Some(Path { start, climb, real: Cell::new(None) });
        }
        near
    }

    fn in_slide(&self, [low, high]: [f64; 2]) -> bool {
        low <= high && low <= self.slide()[1] && high >= self.base_um
    }

    /// Whether the ray is in the crystal at this height.
    fn crosses(&self, near: &Near, p: Vec3) -> bool {
        let p = near.point(p);
        if !between(p[2], near.outer) {
            return false;
        }
        let shape = &self.shapes[near.shape as usize];
        let grain = &self.grains[shape.grain as usize];
        if between(p[2], near.inner) {
            return true;
        }
        let Some(path) = &near.path else {
            if let Some(round) = &near.round {
                let settled = |heights: [[f64; 2]; 2]| match heights {
                    [maybe, _] if !between(p[2], maybe) => Some(false),
                    [_, sure] => between(p[2], sure).then_some(true),
                };
                let settle = |known: &Cell<Option<[[f64; 2]; 2]>>, outline| {
                    let heights =
                        known.get().unwrap_or_else(|| self.settle(round, grain, p, outline));
                    known.set(Some(heights));
                    settled(heights)
                };
                let answer = settle(&round.known, None)
                    .or_else(|| settle(&round.finer, Some(&near.outline)));
                if let Some(answer) = answer {
                    return answer;
                }
            }
            return self.holds(grain, shape.radius, p, near.level, &near.outline);
        };
        let real = path.real.get().unwrap_or_else(|| {
            let material = &self.materials[grain.material];
            let shift = self.outline(grain, material, p, self.level_um, &near.outline);
            let stretch = material.phase.shape.stretch;
            let start =
                std::array::from_fn(|k| path.start[k] + shift[k] / (grain.size_um * stretch[k]));
            let faces = material.crystal.faces.iter().copied();
            let real = clip(ANYWHERE, faces, start, path.climb, 0.0);
            path.real.set(Some(real));
            real
        });
        between(p[2], real)
    }

    /// Heights of a ray that are surely out of a rounded grain, those beyond the first pair, and surely in it,
    /// between the second: as [`Self::holds`] would say. Without `outline`, only those that do not need it.
    fn settle(
        &self,
        round: &Round,
        grain: &Grain,
        p: Vec3,
        outline: Option<&Cell<Option<Vec3>>>,
    ) -> [[f64; 2]; 2] {
        const ROUNDING: f64 = 1e-6;
        let material = &self.materials[grain.material];
        let set = &self.set.shape;
        let half = 0.5 * self.thickness_um;
        let shift = outline.map_or([0.0; 3], |outline| {
            grain.to_outline(self.outline(grain, material, p, self.level_um, outline))
        });
        let shift: Vec3 =
            std::array::from_fn(|k| shift[k] / (grain.size_um * material.phase.shape.stretch[k]));
        let q: Vec3 = std::array::from_fn(|k| round.start[k] + self.middle() * round.climb[k]);
        let (inner, outer) = (1.0 - round.more, 1.0 + round.more);
        if let Some(chip) = &grain.chip {
            // A norm: along the ray, it changes by less than that of the way.
            // The start and the climb already hold the thinness of the fragment.
            let norm = |q: Vec3| material.chipped(q, chip).powf(1.0 / set.chip_corner as f64);
            let shift = [shift[0], shift[1] * chip.thin[0], shift[2] * chip.thin[1]];
            let way =
                *chip.way.get_or_init(|| norm(round.climb).max(norm(round.climb.map(|v| -v))));
            let change = half * way + ROUNDING;
            let still = round.still.get().unwrap_or_else(|| norm(q));
            round.still.set(Some(still));
            let [bottom, top] = self.slide();
            let whole = [[bottom - ROUNDING, top + ROUNDING], NOWHERE];
            if still - change > outer {
                return [NOWHERE, NOWHERE];
            }
            if still + change < inner {
                return [whole[0], whole[0]];
            }
            if outline.is_some() {
                let moved = norm(std::array::from_fn(|k| q[k] + shift[k]));
                if moved - change > 1.0 && still - change > inner {
                    return [NOWHERE, NOWHERE];
                }
                if moved + change < 1.0 && still + change < outer {
                    return [whole[0], whole[0]];
                }
            }
            return whole;
        }
        let r = dot(q, q).sqrt();
        // Bumps in the middle of the slide, and how far those of the other points can be: a direction turns by
        // less than the way along it over the distance to the centre.
        let away = half * dot(round.climb, round.climb).sqrt() + dot(shift, shift).sqrt();
        let turn = if r > 2.0 * away { away / (r - away) } else { 2.0 };
        let bump = noise(q.map(|v| set.bump_rate * v / r.max(1e-9) + 40.0), grain.seed);
        let change = NOISE_SLOPE * set.bump_rate.abs() * turn;
        let limits = [bump - change, bump + change].map(|v| v.clamp(-1.25, 1.25) * set.bump);
        let least = 0.5 * (1.0 + limits[0].min(limits[1])) * (1.0 - ROUNDING);
        let most = 0.5 * (1.0 + limits[0].max(limits[1])) * (1.0 + ROUNDING);
        let still = |radius: f64| round.ball([0.0; 3], radius);
        let moved = |radius: f64| round.ball(shift, radius);
        let both = |a: [f64; 2], b: [f64; 2]| [a[0].max(b[0]), a[1].min(b[1])];
        let hull = |a: [f64; 2], b: [f64; 2]| [a[0].min(b[0]), a[1].max(b[1])];
        if outline.is_none() {
            return [still(outer * most), still(inner * least)];
        }
        // Out: too far whatever the outline, or out of the moved one and not deep enough to do without it.
        let maybe = both(still(outer * most), hull(moved(most), still(inner * most)));
        // In: deep enough whatever the outline, or within the moved one and close enough to use it.
        let deep = still(inner * least);
        let close = both(moved(least), still(outer * least));
        let sure = match (deep[0] <= deep[1], close[0] <= close[1]) {
            (true, true) if deep[0] <= close[1] && close[0] <= deep[1] => hull(deep, close),
            (true, _) => deep,
            (false, true) => close,
            _ => NOWHERE,
        };
        [maybe, sure]
    }

    fn outline(
        &self,
        grain: &Grain,
        material: &Material,
        p: Vec3,
        level: f64,
        known: &Cell<Option<Vec3>>,
    ) -> Vec3 {
        known.get().unwrap_or_else(|| {
            let shift = self.waviness(grain, material, [p[0], p[1], level]);
            known.set(Some(shift));
            shift
        })
    }

    /// Distance to the edge if the point is inside the crystal. `outline` keeps the waviness of the
    /// outline, the same at every depth of the section.
    fn inside(
        &self,
        grain: &Grain,
        radius: f64,
        p: Vec3,
        outline: &Cell<Option<Vec3>>,
    ) -> Option<f64> {
        self.inside_at(grain, radius, p, self.level_um, outline)
    }

    /// Same as [`Self::inside`], with the outline that the crystal has at the height `level`.
    fn inside_at(
        &self,
        grain: &Grain,
        radius: f64,
        p: Vec3,
        level: f64,
        outline: &Cell<Option<Vec3>>,
    ) -> Option<f64> {
        let set = &*self.set;
        let d = sub(p, grain.center);
        if dot(d, d) > radius * radius {
            return None;
        }
        let material = &self.materials[grain.material];
        let q = grain.to_crystal(p);
        let ragged = material.crystal.mottling_deg > 0.0;
        let (rough, reach) = Self::reach(material, grain.size_um);
        if material.surely_beyond(q, grain, reach) {
            return None;
        }
        let beyond = material.beyond(q, grain);
        if beyond > reach || (rough <= 0.0 && beyond >= 0.0) {
            return None;
        }
        if beyond < -reach {
            return Some(-beyond);
        }
        let shift = self.outline(grain, material, p, level, outline);
        let q = std::array::from_fn(|k| q[k] + shift[k]);
        let ragged_edge = if ragged { sheet_ends(set, q, rough, grain.seed) } else { [0.0; 3] };
        let q = std::array::from_fn(|k| q[k] + ragged_edge[k]);
        let beyond = material.beyond(q, grain);
        (beyond < 0.0).then_some(-beyond)
    }

    /// Whether the point is inside the crystal: same answer as [`Self::inside`], quicker.
    fn holds(
        &self,
        grain: &Grain,
        radius: f64,
        p: Vec3,
        level: f64,
        outline: &Cell<Option<Vec3>>,
    ) -> bool {
        let d = sub(p, grain.center);
        if dot(d, d) > radius * radius {
            return false;
        }
        let material = &self.materials[grain.material];
        let q = grain.to_crystal(p);
        let (rough, reach) = Self::reach(material, grain.size_um);
        if rough <= 0.0 {
            return material.beyond(q, grain) < 0.0;
        }
        match material.side(q, grain, reach) {
            Side::In => return true,
            Side::Out => return false,
            Side::Edge => {}
        }
        let shift = self.outline(grain, material, p, level, outline);
        let mut q: Vec3 = std::array::from_fn(|k| q[k] + shift[k]);
        if material.crystal.mottling_deg > 0.0 {
            let ragged = sheet_ends(&self.set, q, rough, grain.seed);
            q = std::array::from_fn(|k| q[k] + ragged[k]);
        }
        matches!(material.side(q, grain, 0.0), Side::In)
    }

    fn waviness(&self, grain: &Grain, material: &Material, p: Vec3) -> Vec3 {
        let set = &*self.set;
        let rough = material.roughness(grain.size_um);
        if material.crystal.mottling_deg > 0.0 {
            return [0.0; 3];
        }
        if material.phase.placement.vein {
            // A vein opens along earlier breaks: straight stretches joined by sharp jogs.
            let q = grain.to_crystal(p);
            let jog = |scale: f64, k: u64| {
                let t = q[0] / scale + set.vein.jog_slant * q[2] / scale;
                let (i, f) = (t.floor() as i64, t - t.floor());
                let draw = |i: i64, m: i64| unit(hash_cell([i, m, 9], grain.seed ^ k));
                let (start, long) = (
                    set.vein.jog_place * draw(i, 1),
                    set.vein.jog_length[0] + set.vein.jog_length[1] * draw(i, 2),
                );
                let step = ((f - start) / long).clamp(0.0, 1.0);
                2.0 * (draw(i, 0) + (draw(i + 1, 0) - draw(i, 0)) * step) - 1.0
            };
            let fine = set.vein.fine_um
                * fractal(p.map(|c| c / set.vein.fine_scale_um), 3, grain.seed ^ 3);
            return [
                0.0,
                rough
                    * (jog(set.vein.jog_um[0], 1)
                        + set.vein.jog_small * jog(set.vein.jog_um[1], 2))
                    + fine,
                0.0,
            ];
        }
        let (scale, octaves) = material.waves(grain.size_um);
        // Straight on one side, jagged on another.
        let side = noise(p.map(|c| c / (set.shape.side_size * grain.size_um)), grain.seed ^ 9);
        let rough = rough
            * (set.shape.side_smooth
                + 1.0 * smoothstep(set.shape.side_limits[0], set.shape.side_limits[1], side));
        let seeds = [0, 1, 2].map(|k| grain.seed ^ k);
        three_fractals(p.map(|c| c / scale), octaves, seeds).map(|v| rough * v)
    }

    fn is_hard_shape(&self, id: u32) -> bool {
        self.is_hard(self.grains[self.shapes[id as usize].grain as usize].material)
    }

    /// Whether a crystal already holds the point.
    fn is_taken(&self, p: Vec3) -> bool {
        self.shapes_in[self.buckets.index(p[0], p[1])].iter().any(|&id| {
            // They are not drawn in the same place, see [`Self::before`].
            if self.wrap.is_some() && self.is_hard_shape(id) {
                return false;
            }
            let shape = &self.shapes[id as usize];
            let d = sub(p, shape.center);
            dot(d, d) <= shape.radius * shape.radius && {
                let grain = &self.grains[shape.grain as usize];
                self.holds(grain, shape.radius, p, self.level_um, &Cell::new(None))
            }
        })
    }

    /// Crystals that a vertical ray at (x, y) may meet, first grown first.
    pub fn crystals_near(&self, x: f64, y: f64) -> Nearby {
        if let Some(oblique) = &self.oblique {
            return Nearby::of(Rc::new(oblique.lump([x, y], 0.0)));
        }
        let from = self.before([x, y]);
        let of = |at: [f64; 2]| self.shapes_in[self.buckets.index(at[0], at[1])].iter().copied();
        let crystals = if self.wrap.is_some() {
            let hard = of([x, y]).filter(|&id| self.is_hard_shape(id));
            let soft = of(from).filter(|&id| !self.is_hard_shape(id));
            self.crossed(hard.chain(soft), [x, y], from)
        } else {
            self.crossed(of([x, y]), [x, y], from)
        };
        Nearby { crystals, cells: None, from, lump: None }
    }

    /// The same among the crystals listed for a [`Self::patch`] that holds the ray.
    pub fn crystals_among(&self, patch: &Patch, x: f64, y: f64) -> Nearby {
        if let Some(lump) = &patch.lump {
            return Nearby::of(lump.clone());
        }
        let from = self.before([x, y]);
        if let Some((middle, radius)) = patch.from {
            if (from[0] - middle[0]).hypot(from[1] - middle[1]) > radius {
                return self.crystals_near(x, y);
            }
        }
        let crystals = self.crossed(patch.crystals.iter().copied(), [x, y], from);
        Nearby { crystals, cells: Some(patch.cells.clone()), from, lump: None }
    }

    /// `from`: where the ray passed before the rock flowed, see [`Self::before`].
    fn crossed(&self, ids: impl Iterator<Item = u32>, at: [f64; 2], from: [f64; 2]) -> Vec<Near> {
        let mut found = Vec::with_capacity(8);
        for id in ids {
            let shape = &self.shapes[id as usize];
            let [x, y] = if self.wrap.is_some() && self.is_hard_shape(id) { at } else { from };
            let c = shape.center;
            if (c[0] - x).powi(2) + (c[1] - y).powi(2) > shape.radius * shape.radius {
                continue;
            }
            let near = self.near(id, x, y);
            if near.aside {
                continue;
            }
            // Nothing that grew later can be seen through a crystal as thick as the slide.
            let fills = {
                let low = near.inner[0].max(near.outer[0]);
                let high = near.inner[1].min(near.outer[1]);
                low < self.base_um && high > self.slide()[1]
            };
            found.push(near);
            if fills && !self.rounded {
                break;
            }
        }
        found
    }

    /// Radiation damage around zircons, 0..1.
    pub fn halo(&self, p: Vec3) -> f64 {
        let set = &*self.set;
        let zircons = match &self.oblique {
            Some(oblique) => oblique.zircons(p),
            None => &self.zircons_in[self.buckets.index(p[0], p[1])],
        };
        zircons
            .iter()
            .map(|&id| {
                let grain = &self.grains[self.shapes[id as usize].grain as usize];
                let d = sub(p, grain.center);
                // Rough distance to the surface of the zircon.
                let gap = dot(d, d).sqrt() - set.halo.core * grain.size_um;
                1.0 - smoothstep(
                    set.halo.edge[0] * set.halo.radius_um,
                    set.halo.edge[1] * set.halo.radius_um,
                    gap,
                )
            })
            .fold(0.0, f64::max)
    }

    fn cell_at(&self, p: Vec3) -> usize {
        self.cell_among(&self.cells_in[self.buckets.index(p[0], p[1])], p)
    }

    /// Cell of the matrix that holds a point, among those that may.
    fn cell_among(&self, near: &[u32], p: Vec3) -> usize {
        let power = |q: Vec3, c: u32| {
            let cell = &self.cells[c as usize];
            let d = sub(q, cell.seed);
            dot(d, d) - cell.weight
        };
        let flat = [p[0], p[1] * self.flattening, p[2]];
        // The powers are used twice: kept on the way, for lists of a usual length.
        const KEPT: usize = 256;
        let mut kept = [0.0; KEPT];
        let (mut least, mut first) = (f64::MAX, 0);
        for (k, &c) in near.iter().enumerate() {
            let power = power(flat, c);
            if power < least {
                (least, first) = (power, c as usize);
            }
            if k < KEPT {
                kept[k] = power;
            }
        }
        if self.suture <= 0.0 {
            return first;
        }
        // Far from every boundary, waviness cannot change the owner.
        let reach = 2.2 * self.suture * self.flattening.max(1.0);
        let wide = (2.0 * reach).powi(2);
        let own = self.cells[first].seed;
        let inner = near.iter().enumerate().all(|(k, &c)| {
            let more = if k < KEPT { kept[k] } else { power(flat, c) } - least;
            let gap = sub(self.cells[c as usize].seed, own);
            c as usize == first || more * more > wide * dot(gap, gap)
        });
        if inner {
            return first;
        }
        let mut q = self.bent(p);
        q[1] *= self.flattening;
        let mut best = (f64::MAX, 0);
        for &c in near {
            let power = power(q, c);
            if power < best.0 {
                best = (power, c as usize);
            }
        }
        best.1
    }

    /// A point moved by the waviness of the contacts of the matrix.
    fn bent(&self, p: Vec3) -> Vec3 {
        let seeds = [0xC0, 0xC1, 0xC2].map(|k| self.seed ^ k);
        let shift = three_fractals(p.map(|v| v / self.suture_scale), 4, seeds);
        std::array::from_fn(|k| p[k] + self.suture * shift[k])
    }

    /// The grain of resin, and how far from its edge a grain gave way to it around this point.
    fn opening(&self, size_um: f64, material: &Material, p: Vec3) -> Option<(u32, f64)> {
        let set = &self.set.gap;
        let (resin, gap_um) = self.gap?;
        if material.is_void() || !self.comes_apart(size_um) {
            return None;
        }
        let patch = noise(p.map(|v| v / set.patch_um), self.seed ^ 0x6A);
        let open = smoothstep(set.limits[0], set.limits[1], patch);
        if open <= 0.0 {
            return None;
        }
        let uneven = fractal(p.map(|v| v / set.uneven_um), 3, self.seed ^ 0x6B);
        let widest = gap_um.min(set.most_width * size_um);
        Some((resin, widest * open * (1.0 + set.uneven * uneven)))
    }

    /// Small crystals stay held in their host.
    fn comes_apart(&self, size_um: f64) -> bool {
        size_um > self.set.gap.least_size * self.cube
    }

    /// Whether a crystal large enough to come apart is closer than `limit`. `level` as in
    /// [`Self::inside_at`].
    fn is_close(
        &self,
        grain: &Grain,
        radius: f64,
        p: Vec3,
        level: f64,
        outline: &Cell<Option<Vec3>>,
        limit: f64,
    ) -> bool {
        let d = sub(p, grain.center);
        if !self.comes_apart(grain.size_um) || dot(d, d) > radius * radius {
            return false;
        }
        let material = &self.materials[grain.material];
        let q = grain.to_crystal(p);
        if material.beyond(q, grain) > limit + Self::reach(material, grain.size_um).1 {
            return false;
        }
        let shift = self.outline(grain, material, p, level, outline);
        material.beyond(std::array::from_fn(|k| q[k] + shift[k]), grain) < limit
    }

    /// Whether a point of a matrix grain is closer than `limit` to a cell or a crystal around it.
    fn is_apart(&self, near: &[Near], cells: &[u32], at: usize, p: Vec3, limit: f64) -> bool {
        self.is_near_cell(cells, at, p, limit)
            || near.iter().any(|n| {
                let shape = &self.shapes[n.shape as usize];
                let grain = &self.grains[shape.grain as usize];
                self.is_close(grain, shape.radius, n.point(p), n.level, &n.outline, limit)
            })
    }

    /// Whether a point of a cell of the matrix is closer than `limit` to another cell, among those around it.
    fn is_near_cell(&self, cells: &[u32], at: usize, p: Vec3, limit: f64) -> bool {
        let own = &self.cells[at];
        let near_cell = |mut q: Vec3, limit: f64| {
            q[1] *= self.flattening;
            let power = |c: &Seed| {
                let d = sub(q, c.seed);
                dot(d, d) - c.weight
            };
            let mine = power(own);
            cells.iter().filter(|&&c| c as usize != at).any(|&c| {
                let other = &self.cells[c as usize];
                let gap = sub(other.seed, own.seed);
                (power(other) - mine) / (2.0 * dot(gap, gap).sqrt()) < limit
            })
        };
        // Waviness moves a point by this much at most: far from the cells, it changes nothing.
        let reach = 2.2 * self.suture * self.flattening.max(1.0);
        near_cell(p, limit + reach) && near_cell(self.bent(p), limit)
    }

    /// Whether a point of a matrix grain is closer than `limit` to its neighbours, roughly.
    fn is_lining(&self, near: &[Near], cells: &[u32], at: usize, p: Vec3, limit: f64) -> bool {
        self.is_near_cell(cells, at, p, limit)
            || near.iter().any(|n| {
                let shape = &self.shapes[n.shape as usize];
                let grain = &self.grains[shape.grain as usize];
                let q = grain.to_crystal(n.point(p));
                let q = n.outline.get().map_or(q, |o| std::array::from_fn(|k| q[k] + o[k]));
                self.materials[grain.material].beyond(q, grain) < limit
            })
    }

    /// Which crystal of the replacing mineral is here, if any.
    fn replacement(
        &self,
        grain: &Grain,
        material: &Material,
        p: Vec3,
        q: Vec3,
        edge_within: impl Fn(f64) -> bool,
    ) -> Option<u8> {
        let set = &*self.set;
        let r = material.phase.alteration.replaced.as_ref()?;
        let wave =
            fractal(p.map(|v| v / (set.replacement.wave_min_um + r.edge_um)), 3, grain.seed ^ 0xE7);
        let spot = noise(p.map(|v| v / set.replacement.spot_um), grain.seed ^ 0xE9);
        let present = smoothstep(
            set.replacement.limits[0],
            set.replacement.limits[1],
            set.replacement.share_gain * (2.0 * r.share - 1.0) + spot,
        );
        let mut eaten = edge_within(
            r.edge_um * present * (set.replacement.edge[0] + set.replacement.edge[1] * wave),
        );
        if !eaten && r.cracks_um > 0.0 {
            let width =
                r.cracks_um * (set.replacement.crack_width + set.replacement.crack_uneven * wave);
            eaten = width > 0.0
                && match &self.breaks {
                    Some(b) => present > 0.5 && b.beside(p[0], p[1], width),
                    None => material.fracture(grain, q).0 < width,
                };
        }
        eaten.then(|| {
            let grid = set.replacement.grid_um + set.replacement.grid_gain * r.edge_um;
            let warped: Vec3 = std::array::from_fn(|k| {
                p[k] / grid
                    + set.replacement.grid_bend
                        * noise(p.map(|v| set.replacement.grid_rate * v / grid), 0xEB + k as u64)
            });
            (hash_cell(warped.map(|v| v.floor() as i64), grain.seed) % RIMS as u64) as u8
        })
    }

    /// Which of the small crystals held inside is here, if any: one in each cell of a grid fixed to the grain, anywhere in
    /// it, of its own size and shape.
    fn inclusion(&self, grain: &Grain, material: &Material, q: Vec3) -> Option<u8> {
        let (held, _) = (material.phase.inclusions.as_ref()?, material.guest.as_ref()?);
        let set = &self.set.inclusion;
        if held.core < 1.0 {
            let uneven =
                set.core_uneven * noise(q.map(|v| v / (0.25 * grain.size_um)), grain.seed ^ 0x6E1);
            if material.depth(q, grain) > held.core * (1.0 + uneven) {
                return None;
            }
        }
        // The cell that gives the share asked, for a size that goes from `low` to `high` evenly.
        let [low, high] = set.size;
        let cube = 0.25 * (low + high) * (low * low + high * high);
        let filled = std::f64::consts::FRAC_PI_6 * cube * set.flat * set.crowd;
        let side = held.size_um * (filled / held.share).cbrt();
        let u = q.map(|v| v / side);
        let middle = u.map(|v| v.floor() as i64);
        let edge =
            1.0 + set.uneven * noise(q.map(|v| v / (0.35 * held.size_um)), grain.seed ^ 0x6E5);
        let reach = (0.5 * high * held.size_um * (1.0 + set.uneven) / side).ceil() as i64;
        let (s, c) = material.tilt.sin_cos();
        let pole = apply_inverse(&grain.rotation, [-s, c, 0.0]);
        for i in -reach..=reach {
            for j in -reach..=reach {
                for k in -reach..=reach {
                    let cell = [middle[0] + i, middle[1] + j, middle[2] + k];
                    let name = hash_cell(cell, grain.seed ^ 0x6E3);
                    let draw = |n: u64| unit(hash(name ^ n));
                    if draw(0) > set.crowd {
                        continue;
                    }
                    let d: Vec3 =
                        std::array::from_fn(|a| u[a] - cell[a] as f64 - draw(1 + a as u64));
                    let radius = 0.5 * held.size_um / side * (low + (high - low) * draw(4)) * edge;
                    // Flattened along a direction of its own, drawn to the pole of the foliation.
                    let z = 2.0 * draw(5) - 1.0;
                    let (s, c) = (std::f64::consts::TAU * draw(6)).sin_cos();
                    let w = (1.0 - z * z).sqrt();
                    let own = [w * c, w * s, z];
                    let side = if dot(own, pole) < 0.0 { -1.0 } else { 1.0 };
                    let flat = normalize(std::array::from_fn(|a| {
                        (1.0 - held.aligned) * side * own[a] + held.aligned * pole[a]
                    }));
                    let along = dot(d, flat);
                    let stretched = dot(d, d) + along * along * (1.0 / (set.flat * set.flat) - 1.0);
                    if stretched < radius * radius {
                        return Some((hash(name ^ 7) % GUESTS as u64) as u8);
                    }
                }
            }
        }
        None
    }

    /// Quartz worms, in plagioclase bordering potassic feldspar.
    fn is_myrmekite(
        &self,
        grain: &Grain,
        material: &Material,
        cells: &[u32],
        p: Vec3,
        q: Vec3,
    ) -> bool {
        let set = &*self.set;
        let depth = (1.0 - material.depth(q, grain)) * grain.size_um * material.closest_face;
        let lobe = fractal(p.map(|v| v / set.myrmekite.patch_um), 2, grain.seed ^ 0xA1);
        // Separate bulbs rather than a fringe.
        if depth
            > set.myrmekite.depth_um
                * material.phase.inside.myrmekite
                * (lobe - set.myrmekite.level)
        {
            return false;
        }
        let bend = fractal(q.map(|v| v / set.myrmekite.bend_um), 2, grain.seed ^ 0xA3);
        let worm = noise(
            [
                q[0] / set.myrmekite.worm_um + bend,
                q[1] / set.myrmekite.worm_um - bend,
                q[2] / set.myrmekite.worm_length_um,
            ],
            grain.seed ^ 0xA5,
        );
        if worm < set.myrmekite.worm_level {
            return false;
        }
        // The matrix cell hidden under the crystal is its neighbour here.
        let neighbour = &self.grains[self.cells[self.cell_among(cells, p)].grain as usize];
        self.materials[neighbour.material].crystal.grows_myrmekite
    }

    pub fn locate(&self, p: Vec3) -> Hit {
        self.locate_among(&self.crystals_near(p[0], p[1]), p)
    }

    /// Crystal that holds a point.
    fn crystal_among(&self, near: &[Near], p: Vec3) -> Option<u32> {
        let mut found = near.iter().filter(|n| self.crosses(n, p));
        let grain_of = |n: &Near| self.shapes[n.shape as usize].grain;
        let rounded = |n: &Near| {
            let material = self.grains[grain_of(n) as usize].material;
            self.materials[material].phase.habit == Habit::Rounded && !self.is_hard(material)
        };
        // The first crystal wins, but rounded grains flatten against each other.
        let first = found.next()?;
        if !rounded(first) {
            return Some(grain_of(first));
        }
        let mut best = (first, None);
        for other in found.filter(|n| rounded(n)) {
            let deepest = best.1.unwrap_or_else(|| self.margin(best.0, p));
            let margin = self.margin(other, p);
            best = if margin > deepest { (other, Some(margin)) } else { (best.0, Some(deepest)) };
        }
        Some(grain_of(best.0))
    }

    /// Distance from a point of a crystal to its edge.
    fn margin(&self, near: &Near, p: Vec3) -> f64 {
        let p = near.point(p);
        let shape = &self.shapes[near.shape as usize];
        let grain = &self.grains[shape.grain as usize];
        self.inside_at(grain, shape.radius, p, near.level, &near.outline).unwrap_or(0.0)
    }

    /// Same as [`Self::locate`], with the crystals of one vertical ray.
    pub fn locate_among(&self, nearby: &Nearby, p: Vec3) -> Hit {
        if let Some(oblique) = &self.oblique {
            return oblique.locate(nearby.lump.as_deref(), p);
        }
        let near = &nearby.crystals[..];
        let set = &*self.set;
        let crystal = self.crystal_among(near, p);
        let hard = crystal.is_some_and(|id| self.is_hard(self.grains[id as usize].material));
        let p = if hard { p } else { [nearby.from[0], nearby.from[1], p[2]] };
        let cell = match (&nearby.cells, crystal) {
            (_, Some(_)) => 0,
            (Some(cells), None) => self.cell_among(cells, p),
            (None, None) => self.cell_at(p),
        };
        let id = crystal.unwrap_or_else(|| self.cells[cell].grain);
        let grain = &self.grains[id as usize];
        let material = &self.materials[grain.material];
        // Without a slide around it, a point comes with its own cells.
        let around = match &nearby.cells {
            Some(cells) if self.cells_in.is_empty() => &cells[..],
            _ => &self.cells_in[self.buckets.index(p[0], p[1])][..],
        };
        let q = grain.to_crystal(p);
        let mut twin = material.twin(grain, q);
        if let Some((e, ..)) = &material.lamella {
            // Long flat lenses, more or less crowded from place to place.
            let across = dot(q, e.normal);
            let along = q[2] * e.normal[0] - q[0] * e.normal[2];
            // Finer in one crystal than in another.
            let width = e.width_um
                * (set.exsolution.width[0]
                    + set.exsolution.width[1] * unit(hash(grain.seed ^ 0xE3)));
            let l = [across / width, q[1] / e.length_um, along / e.length_um];
            let crowd = set.exsolution.crowd
                * noise(q.map(|v| v / set.exsolution.crowd_um), grain.seed ^ 0xE1);
            if noise(l, grain.seed ^ 0xE5) + crowd
                > set.exsolution.level[0] - set.exsolution.level[1] * e.share
            {
                twin = LAMELLA;
            }
        }
        // Whether the edge of the grain is closer than a distance.
        let edge_within = |limit: f64| {
            if limit <= 0.0 {
                return false;
            }
            if crystal.is_none() {
                return self.is_lining(near, around, cell, p, limit);
            }
            let held = near.iter().find(|n| self.shapes[n.shape as usize].grain == id);
            held.is_none_or(|n| self.margin(n, p) < limit)
        };
        if let Some((resin, width)) = self.opening(grain.size_um, material, p) {
            let open = match near.iter().find(|n| self.shapes[n.shape as usize].grain == id) {
                Some(n) => self.margin(n, p) < width,
                None => self.is_apart(near, around, cell, p, width),
            };
            if open {
                return Hit { grain: resin, twin: 0, zone: 0.0 };
            }
        }
        if let Some(k) = self.replacement(grain, material, p, q, edge_within) {
            return Hit { grain: id, twin: RIM + k, zone: 0.0 };
        }
        if crystal.is_some() {
            if let Some(k) = self.inclusion(grain, material, q) {
                return Hit { grain: id, twin: GUEST + k, zone: 0.0 };
            }
        }
        if material.worm.is_some() && self.is_myrmekite(grain, material, around, p, q) {
            twin = WORM;
        }
        // Growth is uneven: thin oscillations over the core-to-rim trend.
        let zone = if material.phase.composition.zoning != 0.0 {
            let zone = if crystal.is_some() {
                material.depth(q, grain)
            } else {
                let d = sub(p, grain.center);
                dot(d, d).sqrt() / grain.size_um
            }
            .min(1.0);
            zone + set.zoning.rhythm * noise([zone * set.zoning.rhythm_rate, 0.5, 0.5], grain.seed)
        } else {
            0.0
        };
        Hit { grain: id, twin, zone }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recipe by its name, and a schist full of crosses of staurolite, that no shipped rock holds.
    fn shipped(name: &str) -> Result<Rock, RockError> {
        if name != "crosses" {
            return Rock::builtin(name);
        }
        Rock::from_yaml(
            "{name: crosses, mosaic: {size_um: 80}, phases: [{mineral: staurolite, fraction: 0.3, habit: crystal, \
             size_um: 400, shape: {roughness_um: 10, stretch: [1, 1, 1.4]}, twins: {share: 0.8}}, \
             {mineral: quartz, fraction: rest}]}",
        )
    }

    /// The list shared by a tile of rays is a shortcut too: each ray must find the same grains.
    #[test]
    fn a_tile_of_rays_finds_the_same_grains_as_each_ray() {
        for name in [
            "gabbro",
            "granite",
            "marble",
            "sand",
            "lithic_sandstone",
            "oolitic_limestone",
            "mylonite",
            "crosses",
        ] {
            let Ok(rock) = shipped(name) else { continue };
            let block = Block::new(
                &rock,
                &Catalog::builtin().with(&rock.minerals).unwrap(),
                1500.0,
                1500.0,
                30.0,
                5,
            )
            .unwrap();
            let mut rng = Rng::new(2);
            for _ in 0..400 {
                let middle = [rng.range(100.0, 1400.0), rng.range(100.0, 1400.0)];
                let radius = rng.range(1.0, 25.0);
                let listed = block.patch(middle, radius);
                for _ in 0..8 {
                    let (s, c) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
                    let r = radius * rng.uniform();
                    let (x, y) = (middle[0] + r * c, middle[1] + r * s);
                    let p = [x, y, rng.range(0.0, 30.0)];
                    let short = block.locate_among(&block.crystals_among(&listed, x, y), p);
                    let long = block.locate(p);
                    assert_eq!((short.grain, short.twin), (long.grain, long.twin), "{name} {p:?}");
                }
            }
        }
    }

    /// The bucket lists are a shortcut: the owner must be the one found by testing every cell.
    #[test]
    fn shortcuts_find_the_same_owner_as_an_exhaustive_search() {
        for flattening in [1.0, 1.8] {
            let text = format!(
                "name: t\nmosaic: {{ size_um: 60, size_spread: 1.0, suture_um: 6, \
                 flattening: {flattening} }}\nphases:\n- {{ mineral: quartz, fraction: 1.0 }}\n"
            );
            let rock = Rock::from_yaml(&text).unwrap();
            let block = Block::new(
                &rock,
                &Catalog::builtin().with(&rock.minerals).unwrap(),
                700.0,
                500.0,
                30.0,
                9,
            )
            .unwrap();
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

    /// Rays cross each crystal at the heights where a test of every point finds it, whatever its shape.
    #[test]
    fn rays_cross_crystals_where_every_point_says() {
        for name in
            ["granite", "mica_schist", "sand", "lithic_sandstone", "gabbro", "basalt", "crosses"]
        {
            let rock = shipped(name).unwrap();
            let block = Block::new(
                &rock,
                &Catalog::builtin().with(&rock.minerals).unwrap(),
                600.0,
                600.0,
                30.0,
                4,
            )
            .unwrap();
            let mut rng = Rng::new(2);
            let mut met = 0;
            for _ in 0..400 {
                let (x, y) = (rng.range(0.0, 600.0), rng.range(0.0, 600.0));
                for id in 0..block.shapes.len() as u32 {
                    let shape = &block.shapes[id as usize];
                    let grain = &block.grains[shape.grain as usize];
                    let near = block.near(id, x, y);
                    for k in 0..8 {
                        let p = [x, y, (f64::from(k) + rng.uniform()) * 30.0 / 8.0];
                        let slow = block.inside(grain, shape.radius, p, &Cell::new(None)).is_some();
                        let fast = !near.aside && block.crosses(&near, p);
                        assert_eq!(fast, slow, "{name} {id} {p:?}");
                        met += usize::from(slow);
                        assert!(!slow || block.shapes_in[block.buckets.index(x, y)].contains(&id));
                    }
                }
            }
            assert!(met > 50, "{name} {met}");
        }
    }
}
