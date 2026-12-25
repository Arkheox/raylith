//! How crystals are turned in the rock: preferred orientations asked by a recipe, and their measures.
//!
//! Everything rests on one law, the isotropic Gaussian on rotations: what small random turns, equal in
//! all directions, add up to. It scatters the crystals around the wanted orientation, and smooths the
//! densities. Its mean values are exact: `exp(-l (l + 1) s^2 / 2)` for the degree `l`.

use std::collections::BTreeMap;
use std::f64::consts::{PI, SQRT_2, TAU};
use std::sync::{LazyLock, Mutex, PoisonError};

use rayon::prelude::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::crystal::{Crystal, Direction};
use crate::math::{
    apply, cross, dot, from_columns, hash, mul, normalize, rotation, Mat3, Rng, Vec3,
};
use crate::optics::Orientation;

/// A direction of the rock.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// Direction of stretching, in the foliation.
    Lineation,
    /// Perpendicular to the foliation.
    Pole,
    /// In the foliation, across the lineation.
    Side,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "a direction of the rock is lineation, pole, side, or [x, y, z] along these three"
)]
pub enum Along {
    Mark(Mark),
    /// Parts along the lineation, the pole and the side.
    Vector(Vec3),
}

impl Along {
    fn vector(self) -> Vec3 {
        match self {
            Self::Mark(Mark::Lineation) => [1.0, 0.0, 0.0],
            Self::Mark(Mark::Pole) => [0.0, 1.0, 0.0],
            Self::Mark(Mark::Side) => [0.0, 0.0, 1.0],
            Self::Vector(v) => v,
        }
    }
}

/// A direction of the crystal laid along one of the rock.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub axis: Direction,
    pub along: Along,
}

/// A family of crystals of one phase that are turned alike. Either an axis and its place, or a list of
/// measured orientations.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Preferred {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<Direction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub along: Option<Along>,
    /// Angle between the axis and that direction: 90 spreads the axes in the plane across it (girdle).
    #[serde(default)]
    pub angle_deg: f64,
    /// A second axis, laid as close as possible to its place. Without it, the crystals spin freely
    /// about the first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<Laid>,
    /// Euler angles measured on a real rock (EBSD), as `orientation_map` gives them. One is drawn for
    /// each crystal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub euler_deg: Vec<Vec3>,
    /// The same as quaternions `[w, x, y, z]`, as `quaternion_map` gives them. Their length does not matter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quaternions: Vec<[f64; 4]>,
    /// Scatter: standard deviation of the turn about each direction.
    #[serde(default = "spread")]
    pub spread_deg: f64,
    /// Share of the crystals of the phase, 0..1. Those left over follow `alignment`.
    #[serde(default = "whole")]
    pub share: f64,
    /// Mineral of the published fabric that it comes from, when the recipe gave its name.
    #[serde(skip)]
    #[schemars(skip)]
    pub made_for: Option<&'static str>,
}

fn spread() -> f64 {
    15.0
}
fn whole() -> f64 {
    1.0
}

/// Part of `v` across the unit vector `n`.
fn across(v: Vec3, n: Vec3) -> Vec3 {
    let along = dot(v, n);
    std::array::from_fn(|k| v[k] - along * n[k])
}

/// Right-handed frame whose first axis is `first` and whose second is as near `second` as can be.
fn frame(first: Vec3, second: Vec3) -> Mat3 {
    let second = normalize(across(second, first));
    from_columns(first, second, cross(first, second))
}

fn transpose(m: &Mat3) -> Mat3 {
    std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]))
}

/// A direction across `n`, whichever.
fn aside(n: Vec3) -> Vec3 {
    if n[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// Random turn drawn from the isotropic Gaussian, in radians. Large ones are many small steps, so that the law
/// stays exact and tends to a random orientation.
fn scatter(rng: &mut Rng, spread: f64) -> Mat3 {
    let steps = (spread / 0.1).powi(2).ceil().max(1.0);
    let mut out = rotation([1.0, 0.0, 0.0], 0.0);
    for _ in 0..steps as usize {
        let turn: Vec3 = std::array::from_fn(|_| spread / steps.sqrt() * rng.normal());
        let angle = dot(turn, turn).sqrt();
        if angle > 0.0 {
            out = mul(&rotation(turn.map(|v| v / angle), angle), &out);
        }
    }
    out
}

impl Preferred {
    /// What is wrong, if anything: the field and the reason.
    pub(crate) fn check(&self, crystal: &Crystal) -> Result<(), (&'static str, &'static str)> {
        let unusable = |v: Vec3| !v.iter().all(|x| x.is_finite()) || dot(v, v) < 1e-12;
        let axis = |d: Direction| crystal.direction(d);
        let measured = !self.euler_deg.is_empty() || !self.quaternions.is_empty();
        match (&self.axis, &self.along, measured) {
            (Some(_), Some(_), false) | (None, None, true) => {}
            _ => {
                return Err((
                    "",
                    "needs an axis and along, or euler_deg alone, or quaternions alone",
                ))
            }
        }
        if !self.euler_deg.is_empty() && !self.quaternions.is_empty() {
            return Err((".quaternions", "cannot go with euler_deg: write two families"));
        }
        if !measured {
            let laid = [self.axis.map(axis), self.along.map(Along::vector)];
            if laid.into_iter().flatten().any(unusable) {
                return Err((
                    "",
                    "not a direction: it is [0, 0, 0], or a plane or a row of a mineral that has no cell in the \
                     catalogue",
                ));
            }
        } else if self.then.is_some() || self.angle_deg != 0.0 {
            let field = if self.quaternions.is_empty() { ".euler_deg" } else { ".quaternions" };
            return Err((field, "cannot go with then or angle_deg"));
        }
        let lengths = self.quaternions.iter().map(|q| q.iter().map(|v| v * v).sum::<f64>());
        if lengths.into_iter().any(|l| !l.is_finite() || l < 1e-12) {
            return Err((".quaternions", "must hold numbers, not all 0"));
        }
        if !self.euler_deg.iter().flatten().all(|v| v.is_finite()) {
            return Err((".euler_deg", "must hold numbers"));
        }
        if !(0.0..=90.0).contains(&self.angle_deg) {
            return Err((".angle_deg", "must be between 0 and 90"));
        }
        if !(0.0..=180.0).contains(&self.spread_deg) {
            return Err((".spread_deg", "must be between 0 and 180"));
        }
        if !(0.0..=1.0).contains(&self.share) {
            return Err((".share", "must be between 0 and 1"));
        }
        if let (Some(then), Some(first), Some(along)) = (&self.then, self.axis, self.along) {
            if self.angle_deg != 0.0 {
                return Err((".then", "needs angle_deg at 0"));
            }
            for (a, b) in [(axis(first), axis(then.axis)), (along.vector(), then.along.vector())] {
                if unusable(b) || unusable(cross(normalize(a), normalize(b))) {
                    return Err((".then", "must name other directions than the first"));
                }
            }
        }
        Ok(())
    }

    /// Crystal frame to the frame of the rock: lineation, pole, side.
    fn draw(&self, crystal: &Crystal, rng: &mut Rng) -> Mat3 {
        let laid = match (self.axis, self.along) {
            (Some(axis), Some(along)) => {
                let (axis, place) = (crystal.direction(axis), normalize(along.vector()));
                match &self.then {
                    Some(then) => {
                        let to = frame(place, then.along.vector());
                        mul(&to, &transpose(&frame(axis, crystal.direction(then.axis))))
                    }
                    None => {
                        // The axis on its cone, then any spin about it.
                        let around = rotation(place, rng.range(0.0, TAU));
                        let tilt = frame(place, aside(place));
                        let (s, c) = self.angle_deg.to_radians().sin_cos();
                        let axis_to = apply(&around, apply(&tilt, [c, s, 0.0]));
                        let spin = rotation(axis_to, rng.range(0.0, TAU));
                        let to = frame(axis_to, aside(axis_to));
                        mul(&spin, &mul(&to, &transpose(&frame(axis, aside(axis)))))
                    }
                }
            }
            _ if !self.quaternions.is_empty() => {
                let k = (rng.uniform() * self.quaternions.len() as f64) as usize;
                Orientation::from_quaternion(self.quaternions[k]).0
            }
            _ => {
                let k = (rng.uniform() * self.euler_deg.len() as f64) as usize;
                let [a, b, c] = self.euler_deg[k];
                Orientation::from_euler_deg(a, b, c).0
            }
        };
        mul(&scatter(rng, self.spread_deg.to_radians()), &laid)
    }
}

/// An orientation known by its name.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub mineral: String,
    pub about: String,
    pub source: String,
    pub lattice: Vec<Preferred>,
}

/// Text of the file that holds them.
pub const FABRICS: &str = include_str!("../../../catalog/fabrics.yml");

pub static NAMED: LazyLock<BTreeMap<String, Named>> =
    LazyLock::new(|| yaml_serde::from_str(FABRICS).expect("the shipped fabrics are valid"));

/// Orientation of a new crystal in the rock, or None when it belongs to no family.
pub(crate) fn draw(families: &[Preferred], crystal: &Crystal, rng: &mut Rng) -> Option<Mat3> {
    if families.is_empty() {
        return None;
    }
    let mut left = rng.uniform();
    for family in families {
        left -= family.share;
        if left < 0.0 {
            return Some(family.draw(crystal, rng));
        }
    }
    None
}

/// Rotations that leave a crystal unchanged, a centre of symmetry being added: its Laue class.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Laue {
    #[default]
    #[serde(rename = "-1")]
    Triclinic,
    #[serde(rename = "2/m")]
    Monoclinic,
    #[serde(rename = "mmm")]
    Orthorhombic,
    #[serde(rename = "4/m")]
    TetragonalLow,
    #[serde(rename = "4/mmm")]
    Tetragonal,
    #[serde(rename = "-3")]
    TrigonalLow,
    /// Two-fold axes along a.
    #[serde(rename = "-3m")]
    Trigonal,
    /// Two-fold axes between those of a.
    #[serde(rename = "-31m")]
    TrigonalTurned,
    #[serde(rename = "6/m")]
    HexagonalLow,
    #[serde(rename = "6/mmm")]
    Hexagonal,
    #[serde(rename = "m-3")]
    CubicLow,
    #[serde(rename = "m-3m")]
    Cubic,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum System {
    Triclinic,
    Monoclinic,
    Orthorhombic,
    Tetragonal,
    Trigonal,
    Hexagonal,
    Cubic,
}

impl System {
    /// Most symmetrical class of the system.
    pub(crate) fn laue(self) -> Laue {
        match self {
            Self::Triclinic => Laue::Triclinic,
            Self::Monoclinic => Laue::Monoclinic,
            Self::Orthorhombic => Laue::Orthorhombic,
            Self::Tetragonal => Laue::Tetragonal,
            Self::Trigonal => Laue::Trigonal,
            Self::Hexagonal => Laue::Hexagonal,
            Self::Cubic => Laue::Cubic,
        }
    }
}

impl Laue {
    /// Whether a and b are 120 degrees apart.
    pub(crate) fn hexagonal_axes(self) -> bool {
        self.name_parts().0 % 3 == 0 && !matches!(self, Self::CubicLow | Self::Cubic)
    }

    /// Order of the axis along c, second axis if any (two-fold, or the three-fold of the cube).
    fn name_parts(self) -> (usize, Option<(Vec3, usize)>) {
        let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let diagonal = [1.0 / 3f64.sqrt(); 3];
        match self {
            Self::Triclinic => (1, None),
            Self::Monoclinic => (1, Some((y, 2))),
            Self::Orthorhombic => (2, Some((y, 2))),
            Self::TetragonalLow => (4, None),
            Self::Tetragonal => (4, Some((y, 2))),
            Self::TrigonalLow => (3, None),
            Self::Trigonal => (3, Some((y, 2))),
            Self::TrigonalTurned => (3, Some((x, 2))),
            Self::HexagonalLow => (6, None),
            Self::Hexagonal => (6, Some((y, 2))),
            Self::CubicLow => (2, Some((diagonal, 3))),
            Self::Cubic => (4, Some((diagonal, 3))),
        }
    }

    /// The turns themselves, the identity first.
    pub fn turns(self) -> Vec<Mat3> {
        let (order, other) = self.name_parts();
        let mut makers = vec![rotation([0.0, 0.0, 1.0], TAU / order as f64)];
        makers.extend(other.map(|(axis, n)| rotation(axis, TAU / n as f64)));
        let mut out = vec![rotation([0.0, 0.0, 1.0], 0.0)];
        let mut at = 0;
        while at < out.len() {
            for maker in &makers {
                let next = mul(maker, &out[at]);
                if out.iter().all(|m| angle(m, &next) > 1e-3) {
                    out.push(next);
                }
            }
            at += 1;
        }
        out
    }
}

/// Angle of the turn from one orientation to another, radians.
fn angle(a: &Mat3, b: &Mat3) -> f64 {
    let trace: f64 = (0..3).map(|k| dot(a[k], b[k])).sum();
    (0.5 * (trace - 1.0)).clamp(-1.0, 1.0).acos()
}

/// The same angle, the smallest among the settings that symmetry makes alike.
pub(crate) fn least_angle(a: &Mat3, b: &Mat3, same: &[Mat3]) -> f64 {
    same.iter().map(|s| angle(&mul(a, s), b)).fold(f64::MAX, f64::min)
}

/// How the axes of a mineral gather. Shares of Vollmer (1990): `point` + `girdle` + `random` = 1.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct AxisFabric {
    /// Of the orientation tensor, from the largest; they add up to 1.
    pub eigenvalues: [f64; 3],
    /// 1 when all the axes are parallel.
    pub point: f64,
    /// 1 when they spread evenly in a plane.
    pub girdle: f64,
    pub random: f64,
    /// Where the axes gather: direction of their lower end, 0 to 360 degrees from x towards y, and how
    /// steeply it goes down, 0 in the plane of the slide and 90 along the light.
    pub direction_deg: f64,
    pub plunge_deg: f64,
    /// Where they are the fewest: pole of the girdle.
    pub pole_direction_deg: f64,
    pub pole_plunge_deg: f64,
}

/// Angle between two crystals of a mineral, the smallest that symmetry allows.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Misorientation {
    /// Mean over the contacts between two grains of the mineral, by length. None without contact.
    pub neighbors_deg: Option<f64>,
    /// Mean over all pairs of grains.
    pub pairs_deg: f64,
}

/// Lattice-preferred orientation of a mineral. Each grain counts once.
#[derive(Clone, Debug, Serialize)]
pub struct Lattice {
    pub grains: usize,
    /// Strength of the whole fabric (Bunge): 1 when random, whatever the number of grains. It depends on
    /// `measure.texture_halfwidth_deg`. None for a single grain.
    pub j_index: Option<f64>,
    /// The same by the angles between all pairs of grains (Skemer et al., 2005): 0 when random, 1 for a single
    /// crystal. Few grains raise it.
    pub m_index: Option<f64>,
    pub misorientation: Option<Misorientation>,
    /// Axes a, b and c that symmetry does not repeat: only c for quartz, none for a cubic mineral.
    pub axes: BTreeMap<&'static str, AxisFabric>,
}

/// Deviation of the Gaussian that falls to one half at this angle, radians.
fn deviation(halfwidth_deg: f64) -> f64 {
    halfwidth_deg.to_radians() / (2.0 * 2f64.ln()).sqrt()
}

/// Gaussian density on rotations over that of random ones, for deviations up to about 0.7.
fn density(spread: f64, angle: f64) -> f64 {
    let half = 0.5 * angle;
    let bend = if half < 1e-6 { 1.0 } else { half / half.sin() };
    (8.0 * PI).sqrt() / spread.powi(3)
        * (spread * spread / 8.0 - 0.5 * (angle / spread).powi(2)).exp()
        * bend
}

/// Eigenvalues of a symmetric matrix from the largest, and their unit vectors (Jacobi).
fn eigen(mut m: Mat3) -> [(f64, Vec3); 3] {
    let mut v = rotation([0.0, 0.0, 1.0], 0.0);
    for _ in 0..12 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if m[p][q].abs() < 1e-15 {
                continue;
            }
            let t = 0.5 * f64::atan2(2.0 * m[p][q], m[q][q] - m[p][p]);
            let axis = std::array::from_fn(|k| f64::from(u8::from(k != p && k != q)));
            let r = rotation(axis, if q - p == 2 { t } else { -t });
            m = mul(&transpose(&r), &mul(&m, &r));
            v = mul(&v, &r);
        }
    }
    let mut out: [(f64, Vec3); 3] = std::array::from_fn(|k| (m[k][k], transpose(&v)[k]));
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out
}

/// Direction and plunge of the lower end of an axis. The light goes up, along z.
fn plunge(axis: Vec3) -> (f64, f64) {
    let [x, y, z] = if axis[2] > 0.0 { axis.map(|v| -v) } else { axis };
    let direction = f64::atan2(y, x).to_degrees().rem_euclid(360.0) % 360.0;
    (direction, (-z).clamp(0.0, 1.0).asin().to_degrees())
}

fn axis_fabric(axes: &[Vec3]) -> AxisFabric {
    let mut tensor = [[0.0; 3]; 3];
    for a in axes {
        for (i, row) in tensor.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v += a[i] * a[j] / axes.len() as f64;
            }
        }
    }
    let e = eigen(tensor);
    let values = e.map(|v| v.0.clamp(0.0, 1.0));
    let ((direction_deg, plunge_deg), (pole_direction_deg, pole_plunge_deg)) =
        (plunge(e[0].1), plunge(e[2].1));
    AxisFabric {
        eigenvalues: values,
        point: values[0] - values[1],
        girdle: 2.0 * (values[1] - values[2]),
        random: 3.0 * values[2],
        direction_deg,
        plunge_deg,
        pole_direction_deg,
        pole_plunge_deg,
    }
}

/// Share of the angles between two random crystals in each class of one degree, by Laue class.
fn random_angles(laue: Laue) -> [f64; 181] {
    static KNOWN: Mutex<Vec<(Laue, [f64; 181])>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = known.iter().find(|k| k.0 == laue) {
        return found.1;
    }
    const DRAWS: usize = 200_000;
    let (same, still) = (laue.turns(), rotation([0.0, 0.0, 1.0], 0.0));
    let counts = (0..DRAWS)
        .into_par_iter()
        .with_min_len(4096)
        .fold(
            || [0u32; 181],
            |mut counts, k| {
                let turn = Rng::new(hash(k as u64)).rotation();
                counts[least_angle(&turn, &still, &same).to_degrees() as usize] += 1;
                counts
            },
        )
        .reduce(|| [0; 181], |a, b| std::array::from_fn(|k| a[k] + b[k]));
    let out = counts.map(|n| f64::from(n) / DRAWS as f64);
    known.push((laue, out));
    out
}

/// `contacts`: ranks of two grains that touch, and length of their contact.
pub(crate) fn lattice(
    crystal: &Crystal,
    turns: &[Mat3],
    contacts: &[(usize, usize, f64)],
    halfwidth_deg: f64,
) -> Option<Lattice> {
    if turns.is_empty() {
        return None;
    }
    let same = crystal.laue.turns();
    let spread = SQRT_2 * deviation(halfwidth_deg);
    // Each lattice in all its equivalent settings.
    let alike: Vec<Vec<Mat3>> =
        turns.iter().map(|m| same.iter().map(|s| mul(m, s)).collect()).collect();
    let least = |i: usize, j: usize| {
        alike[i].iter().map(|m| angle(m, &turns[j])).fold(f64::MAX, f64::min).to_degrees()
    };
    let rows: Vec<(f64, f64, Vec<u8>)> = (0..turns.len())
        .into_par_iter()
        .map(|i| {
            let (mut total, mut angles) = (0.0, 0.0);
            let mut classes = Vec::with_capacity(i);
            for other in &turns[..i] {
                let mut smallest = f64::MAX;
                for m in &alike[i] {
                    let angle = angle(m, other);
                    total += density(spread, angle);
                    smallest = smallest.min(angle);
                }
                angles += smallest.to_degrees();
                classes.push(smallest.to_degrees() as u8);
            }
            (total / same.len() as f64, angles, classes)
        })
        .collect();
    let pairs = 0.5 * turns.len() as f64 * (turns.len() as f64 - 1.0);
    let (total, angles) = rows.iter().fold((0.0, 0.0), |s, r| (s.0 + r.0, s.1 + r.1));
    let mut seen = [0.0; 181];
    rows.iter().flat_map(|r| &r.2).for_each(|&k| seen[usize::from(k)] += 1.0 / pairs);
    let m_index = (pairs > 0.0).then(|| {
        let random = random_angles(crystal.laue);
        0.5 * seen.iter().zip(random).map(|(a, b)| (a - b).abs()).sum::<f64>()
    });
    let length: f64 = contacts.iter().map(|c| c.2).sum();
    let met: f64 = contacts.iter().map(|&(i, j, l)| l * least(i, j)).sum();
    let mut axes = BTreeMap::new();
    for (name, axis) in [("a", Direction::A), ("b", Direction::B), ("c", Direction::C)] {
        let axis = crystal.direction(axis);
        if same.iter().all(|s| dot(apply(s, axis), axis).abs() > 1.0 - 1e-6) {
            let turned: Vec<Vec3> = turns.iter().map(|m| apply(m, axis)).collect();
            axes.insert(name, axis_fabric(&turned));
        }
    }
    Some(Lattice {
        grains: turns.len(),
        j_index: (pairs > 0.0).then(|| total / pairs),
        m_index,
        misorientation: (pairs > 0.0).then(|| Misorientation {
            neighbors_deg: (length > 0.0).then(|| met / length),
            pairs_deg: angles / pairs,
        }),
        axes,
    })
}

/// Density of an axis of the crystals in every direction, in multiples of a random fabric, on an equal-area
/// disc of `size` pixels; NaN outside. `lower` shows the ends that go down, as in geology. Each crystal comes
/// with its weight.
pub(crate) fn pole_figure(
    crystal: &Crystal,
    axis: Direction,
    turns: &[(Mat3, f64)],
    halfwidth_deg: f64,
    size: usize,
    lower: bool,
) -> Vec<f32> {
    const STEPS: usize = 4096;
    let axis = crystal.direction(axis);
    let mut alike: Vec<Vec3> = Vec::new();
    for s in crystal.laue.turns() {
        let next = apply(&s, axis);
        if alike.iter().all(|a| dot(*a, next).abs() < 1.0 - 1e-9) {
            alike.push(next);
        }
    }
    let total: f64 = turns.iter().map(|t| t.1).sum::<f64>() * alike.len() as f64;
    let ends: Vec<(Vec3, f64)> = turns
        .iter()
        .flat_map(|(m, w)| alike.iter().map(move |a| (apply(m, *a), w / total)))
        .collect();
    // An axis has two ends: only even degrees remain.
    let spread = deviation(halfwidth_deg);
    let last = (7.0 / spread).ceil() as usize;
    let curve: Vec<f64> = (0..=STEPS)
        .map(|k| {
            let t = k as f64 / STEPS as f64;
            let (mut before, mut now, mut sum) = (0.0, 1.0, 0.0);
            for l in 0..=last {
                let n = l as f64;
                if l % 2 == 0 {
                    sum += (2.0 * n + 1.0) * now * (-0.5 * n * (n + 1.0) * spread * spread).exp();
                }
                (before, now) = (now, ((2.0 * n + 1.0) * t * now - n * before) / (n + 1.0));
            }
            sum
        })
        .collect();
    (0..size * size)
        .into_par_iter()
        .map(|at| {
            let place = |k: usize| (2.0 * k as f64 + 1.0) / size as f64 - 1.0;
            let (x, y) = (place(at % size), place(at / size));
            let r = x.hypot(y);
            if r > 1.0 {
                return f32::NAN;
            }
            let flat = (2.0 - r * r).sqrt();
            let z = if lower { r * r - 1.0 } else { 1.0 - r * r };
            let direction = [x * flat, y * flat, z];
            let sum: f64 = ends
                .iter()
                .map(|(end, w)| {
                    let t = dot(*end, direction).abs().min(1.0) * STEPS as f64;
                    let k = (t as usize).min(STEPS - 1);
                    w * (curve[k] + (curve[k + 1] - curve[k]) * (t - k as f64))
                })
                .sum();
            sum.max(0.0) as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Catalog;

    fn crystal(name: &str) -> Crystal {
        Catalog::builtin().crystal(name).unwrap()
    }

    fn family(text: &str) -> Preferred {
        let family: Preferred = yaml_serde::from_str(text).unwrap();
        family.check(&crystal("olivine")).unwrap();
        family
    }

    fn sample(text: &str, mineral: &str, count: usize) -> Vec<Mat3> {
        let (families, crystal, mut rng) = ([family(text)], crystal(mineral), Rng::new(3));
        (0..count).map(|_| draw(&families, &crystal, &mut rng).unwrap()).collect()
    }

    #[test]
    fn symmetries_have_the_right_number_of_turns() {
        for (laue, count) in [
            (Laue::Triclinic, 1),
            (Laue::Monoclinic, 2),
            (Laue::Orthorhombic, 4),
            (Laue::TetragonalLow, 4),
            (Laue::Tetragonal, 8),
            (Laue::TrigonalLow, 3),
            (Laue::Trigonal, 6),
            (Laue::TrigonalTurned, 6),
            (Laue::HexagonalLow, 6),
            (Laue::Hexagonal, 12),
            (Laue::CubicLow, 12),
            (Laue::Cubic, 24),
        ] {
            assert_eq!(laue.turns().len(), count, "{laue:?}");
        }
        // The cleavages of calcite are the same planes after each of its turns.
        let calcite = crystal("calcite");
        for turn in calcite.laue.turns() {
            for c in &calcite.cleavages {
                let turned = apply(&turn, c.normal);
                assert!(calcite.cleavages.iter().any(|o| dot(o.normal, turned).abs() > 0.999));
            }
        }
    }

    #[test]
    fn scatter_follows_its_law() {
        let mut rng = Rng::new(1);
        for spread in [0.05, 0.3, 0.8, 3.0] {
            let n = 20_000;
            let (mut one, mut two) = (0.0, 0.0);
            for _ in 0..n {
                let c = scatter(&mut rng, spread)[2][2];
                one += c / f64::from(n);
                two += (1.5 * c * c - 0.5) / f64::from(n);
            }
            let s = spread * spread;
            assert!((one - (-s).exp()).abs() < 0.015, "{spread}: {one}");
            assert!((two - (-3.0 * s).exp()).abs() < 0.015, "{spread}: {two}");
        }
    }

    #[test]
    fn axes_go_where_they_are_asked() {
        let olivine = crystal("olivine");
        let text = "{axis: a, along: lineation, then: {axis: b, along: pole}, spread_deg: 0}";
        for m in sample(text, "olivine", 5) {
            assert!(apply(&m, olivine.direction(Direction::A))[0] > 1.0 - 1e-9);
            assert!(apply(&m, [0.0, 1.0, 0.0])[1] > 1.0 - 1e-9);
        }
        // On a cone, then in a plane.
        for m in sample("{axis: c, along: [0, 2, 0], angle_deg: 35, spread_deg: 0}", "quartz", 50) {
            assert!((m[1][2] - 35f64.to_radians().cos()).abs() < 1e-9);
        }
        let turns =
            sample("{axis: c, along: lineation, angle_deg: 90, spread_deg: 0}", "quartz", 4000);
        let l = lattice(&crystal("quartz"), &turns, &[], 10.0).unwrap();
        assert_eq!(l.axes.keys().copied().collect::<Vec<_>>(), ["c"]);
        let c = l.axes["c"];
        assert!(c.girdle > 0.95 && c.random < 1e-9, "{c:?}");
        assert!(c.pole_direction_deg % 180.0 < 1e-6 && c.pole_plunge_deg < 1e-6, "{c:?}");
        // Measured angles come back.
        let angles = [40.0, 60.0, 25.0];
        let m = sample("{euler_deg: [[40, 60, 25]], spread_deg: 0}", "quartz", 1)[0];
        assert!(angle(&m, &Orientation::from_euler_deg(angles[0], angles[1], angles[2]).0) < 1e-6);
    }

    #[test]
    fn strengths_match_their_exact_values() {
        // Sum of squares of the coefficients, averaged over symmetry.
        let exact = |laue: Laue, spread: f64| {
            let turns = laue.turns();
            let sum: f64 =
                turns.iter().map(|m| density(SQRT_2 * spread, angle(m, &turns[0]))).sum();
            sum / turns.len() as f64
        };
        for (mineral, spread_deg) in [("quartz", 15.0), ("olivine", 20.0), ("magnetite", 10.0)] {
            let text = format!(
                "{{axis: c, along: pole, then: {{axis: b, along: side}}, spread_deg: {spread_deg}}}"
            );
            let (turns, crystal) = (sample(&text, mineral, 1500), crystal(mineral));
            let found = lattice(&crystal, &turns, &[], 10.0).unwrap().j_index.unwrap();
            let smooth = deviation(10.0).hypot(f64::to_radians(spread_deg));
            let wanted = exact(crystal.laue, smooth);
            assert!((found / wanted - 1.0).abs() < 0.05, "{mineral}: {found}, not {wanted}");
        }
        let mut rng = Rng::new(9);
        let random: Vec<Mat3> = (0..1500).map(|_| rng.rotation()).collect();
        let l = lattice(&crystal("quartz"), &random, &[], 10.0).unwrap();
        assert!((l.j_index.unwrap() - 1.0).abs() < 0.02, "{l:?}");
        assert!(l.axes["c"].random > 0.9, "{l:?}");
        // Mackenzie (1958): 40.7 degrees between two random cubes.
        let l = lattice(&crystal("magnetite"), &random, &[], 10.0).unwrap();
        assert!((l.misorientation.unwrap().pairs_deg - 40.7).abs() < 0.3, "{l:?}");
    }

    #[test]
    fn pole_figures_average_to_one_and_peak_in_place() {
        let turn = rotation([0.0, 1.0, 0.0], 0.5);
        let size = 301;
        for (mineral, axis) in
            [("quartz", Direction::C), ("quartz", Direction::A), ("olivine", Direction::B)]
        {
            for lower in [true, false] {
                let f = pole_figure(&crystal(mineral), axis, &[(turn, 2.0)], 12.0, size, lower);
                let inside: Vec<f64> =
                    f.iter().filter(|v| !v.is_nan()).map(|v| f64::from(*v)).collect();
                let mean = inside.iter().sum::<f64>() / inside.len() as f64;
                assert!((mean - 1.0).abs() < 0.01, "{mineral}: {mean}");
            }
        }
        // The c axis leans towards +x at its upper end, so towards -x at the lower one.
        for (lower, sign) in [(true, -1.0), (false, 1.0)] {
            let f =
                pole_figure(&crystal("quartz"), Direction::C, &[(turn, 1.0)], 12.0, size, lower);
            let best =
                (0..f.len()).filter(|k| !f[*k].is_nan()).max_by(|a, b| f[*a].total_cmp(&f[*b]));
            let best = best.unwrap();
            let x = (2.0 * (best % size) as f64 + 1.0) / size as f64 - 1.0;
            assert!((x - sign * SQRT_2 * 0.25f64.sin()).abs() < 0.01, "{x}");
            assert_eq!(best / size, size / 2);
        }
    }

    #[test]
    fn eigenvectors_are_those_of_a_turned_matrix() {
        let mut rng = Rng::new(2);
        for _ in 0..200 {
            let r = rng.rotation();
            let values = [0.7, 0.2, 0.1];
            let m = std::array::from_fn(|i| {
                std::array::from_fn(|j| (0..3).map(|k| r[i][k] * values[k] * r[j][k]).sum())
            });
            for (k, (value, vector)) in eigen(m).into_iter().enumerate() {
                assert!((value - values[k]).abs() < 1e-9);
                assert!(dot(vector, transpose(&r)[k]).abs() > 1.0 - 1e-9);
            }
        }
    }

    #[test]
    fn mistakes_are_told() {
        for text in [
            "{axis: c}",
            "{axis: c, along: pole, euler_deg: [[0, 0, 0]]}",
            "{axis: [0, 0, 0], along: pole}",
            "{axis: c, along: pole, then: {axis: c, along: side}}",
            "{axis: c, along: pole, then: {axis: a, along: pole}}",
            "{axis: a*, along: pole, then: {axis: [2, 0, 0], along: side}}",
            "{axis: c, along: pole, angle_deg: 30, then: {axis: a, along: side}}",
            "{axis: c, along: pole, angle_deg: 91}",
            "{axis: c, along: pole, spread_deg: -1}",
            "{axis: c, along: pole, share: 2}",
        ] {
            let family: Preferred = yaml_serde::from_str(text).unwrap();
            assert!(family.check(&crystal("quartz")).is_err(), "{text}");
        }
    }
}
