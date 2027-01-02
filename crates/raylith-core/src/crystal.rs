//! Crystal of a mineral as the catalogue describes it: how the optical axes sit in it, its faces,
//! cleavages, twins and typical flaws.
//!
//! Crystal frame: z along c, y along b, x along a* (perpendicular to b and c).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::interpolate;
use crate::lattice::Laue;
use crate::math::{cross, dot, from_columns, mul, normalize, rotation, Mat3, Vec3};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Twinning {
    #[default]
    None,
    /// Polysynthetic albite lamellae parallel to (010), plus Carlsbad.
    Albite,
    /// One Carlsbad plane.
    Carlsbad,
    /// Crossed albite and pericline lamellae.
    Tartan,
    /// A few broad lamellae parallel to (100).
    Lamellar,
    /// Thin lamellae made by strain, parallel to the plane whose pole is `twin_pole`.
    Strain,
    /// Two whole crystals grown through each other, by one of the laws of `crosses`.
    Cross,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
pub enum Axis {
    #[serde(rename = "a")]
    A,
    #[serde(rename = "a*")]
    AStar,
    #[serde(rename = "b")]
    B,
    #[serde(rename = "c")]
    C,
    #[serde(rename = "c*")]
    CStar,
}

/// A direction of the crystal.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "a direction is a, a*, b, c, c*, [x, y, z], or an angle: from_c_to_a_deg, \
                 from_c_to_b_deg or from_a_to_b_deg, plane: [h, k, l], row: [u, v, w]"
)]
pub enum Direction {
    Axis(Axis),
    Vector(Vec3),
    /// Towards a, in the obtuse angle beta.
    CtoA {
        from_c_to_a_deg: f64,
    },
    CtoB {
        from_c_to_b_deg: f64,
    },
    /// From a* towards b, in the plane perpendicular to c.
    AtoB {
        from_a_to_b_deg: f64,
    },
    /// Pole of a plane, by its Miller indices h, k, l.
    Plane {
        plane: Vec3,
    },
    /// A row of the lattice: u, v, w along a, b and c.
    Row {
        row: Vec3,
    },
}

/// The axes a, b, c of a cell `[a, b, c, alpha, beta, gamma]` in the crystal frame: z along c, x along a*.
fn cell_axes(cell: [f64; 6]) -> [Vec3; 3] {
    let ((_, ca), (sb, cb), (_, cg)) = (deg(cell[3]), deg(cell[4]), deg(cell[5]));
    // a has no part along y, b none along x: x is across b and c.
    let y = (1.0 - ca * ca).sqrt();
    let ay = (cg - ca * cb) / y;
    let ax = (sb * sb - ay * ay).max(0.0).sqrt();
    let scale = |v: Vec3, n: f64| v.map(|x| x * n);
    [scale([ax, ay, cb], cell[0]), scale([0.0, y, ca], cell[1]), [0.0, 0.0, cell[2]]]
}

fn deg(angle: f64) -> (f64, f64) {
    angle.to_radians().sin_cos()
}

impl Direction {
    pub const A: Self = Self::Axis(Axis::A);
    pub const B: Self = Self::Axis(Axis::B);
    pub const C: Self = Self::Axis(Axis::C);

    pub(crate) fn vector(self, beta_deg: f64) -> Vec3 {
        let (sb, cb) = deg(beta_deg);
        match self {
            Self::Axis(Axis::A) => [sb, 0.0, cb],
            Self::Axis(Axis::AStar) => [1.0, 0.0, 0.0],
            Self::Axis(Axis::B) => [0.0, 1.0, 0.0],
            Self::Axis(Axis::C) => [0.0, 0.0, 1.0],
            Self::Axis(Axis::CStar) => [-cb, 0.0, sb],
            Self::Vector(v) => v,
            Self::CtoA { from_c_to_a_deg } => {
                let (s, c) = deg(from_c_to_a_deg);
                [s, 0.0, c]
            }
            Self::CtoB { from_c_to_b_deg } => {
                let (s, c) = deg(from_c_to_b_deg);
                [0.0, s, c]
            }
            Self::AtoB { from_a_to_b_deg } => {
                let (s, c) = deg(from_a_to_b_deg);
                [c, s, 0.0]
            }
            // They need the cell: see [`Crystal::direction`].
            Self::Plane { .. } | Self::Row { .. } => [f64::NAN; 3],
        }
    }
}

/// Planes that symmetry makes alike.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "planes are a direction (their pole), one_way, prism_deg, hexagon, trigon_deg or rhombohedron_deg"
)]
enum Planes {
    /// One plane that faces one way only: as faces, one without its opposite, like those of a tetrahedron.
    OneWay {
        one_way: Direction,
    },
    /// Two planes along c, their poles at this angle on both sides of a*.
    Prism {
        prism_deg: f64,
    },
    /// Three planes along an axis, 60 degrees apart.
    Hexagon {
        hexagon: Axis,
    },
    /// Three planes along c, 120 degrees apart, that face one way only: as faces, a prism with three sides.
    Trigon {
        trigon_deg: f64,
    },
    /// Three planes, their poles at this angle from c.
    Rhombohedron {
        rhombohedron_deg: f64,
    },
    One(Direction),
}

impl Planes {
    fn poles(self, beta_deg: f64) -> Vec<Vec3> {
        let poles: Vec<Vec3> = match self {
            Self::One(direction) | Self::OneWay { one_way: direction } => {
                vec![direction.vector(beta_deg)]
            }
            Self::Prism { prism_deg } => {
                let (s, c) = deg(prism_deg);
                vec![[c, s, 0.0], [c, -s, 0.0]]
            }
            Self::Hexagon { hexagon } => {
                let axis = Direction::Axis(hexagon).vector(beta_deg);
                let (x, y) = if matches!(hexagon, Axis::C) {
                    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
                } else {
                    let b = [0.0, 1.0, 0.0];
                    (b, normalize(cross(b, axis)))
                };
                (0..3)
                    .map(|k| {
                        let (s, c) = deg(60.0 * f64::from(k));
                        std::array::from_fn(|i| c * x[i] + s * y[i])
                    })
                    .collect()
            }
            Self::Trigon { trigon_deg } => (0..3)
                .map(|k| {
                    let (s, c) = deg(trigon_deg + 120.0 * f64::from(k));
                    [c, s, 0.0]
                })
                .collect(),
            Self::Rhombohedron { rhombohedron_deg } => (0..3)
                .map(|k| {
                    let (s, c) = deg(120.0 * f64::from(k));
                    let (st, ct) = deg(rhombohedron_deg);
                    [st * c, st * s, ct]
                })
                .collect(),
        };
        poles.into_iter().map(normalize).collect()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Faces {
    on: Planes,
    /// From the centre, for a unit-size grain. Each face comes with its opposite, but for `trigon_deg` and `one_way`.
    distance: f64,
}

/// How two crystals grow through each other: one is the other after half a turn about this direction, the pole of the plane
/// that they share.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cross {
    pub on: Direction,
    /// How often this law is met, compared with the others.
    pub share: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cleavages {
    on: Planes,
    spacing_um: f64,
    quality: f64,
    /// `cleavage_width_um` of the mineral unless given.
    width_um: Option<f64>,
}

/// Two of the optical axes X, Y, Z; the third is perpendicular to both.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Axes {
    #[serde(rename = "X")]
    x: Option<Direction>,
    #[serde(rename = "Y")]
    y: Option<Direction>,
    #[serde(rename = "Z")]
    z: Option<Direction>,
    /// Rotations applied afterwards, in order.
    #[serde(default)]
    turns: Vec<Turn>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    about: Direction,
    angle_deg: Angle,
    /// Multiplies the angle.
    #[serde(default = "one")]
    times: f64,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged, expecting = "an angle is a number, or a list of [composition, angle]")]
enum Angle {
    Fixed(f64),
    /// Along a solid solution: (composition, angle) in increasing order.
    Along(Vec<(f64, f64)>),
}

/// Entry `crystal` of a mineral in the catalogue.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct CrystalEntry {
    /// Monoclinic angle.
    beta_deg: Option<f64>,
    optics: Axes,
    faces: Vec<Faces>,
    free_faces: bool,
    cleavages: Vec<Cleavages>,
    twins: Twinning,
    twin_pole: Option<Vec3>,
    crosses: Vec<Cross>,
    fractures: f64,
    fracture_spacing: f64,
    fracture_width_um: f64,
    cleavage_width_um: f64,
    exsolution: Option<ExsolutionEntry>,
    undulose_deg: f64,
    mottling_deg: f64,
    fluid_inclusions: f64,
    dashes: Option<Direction>,
    long_breaks: bool,
    sheds_magnetite: bool,
    patchy_cleavage: bool,
    streaked_dust: bool,
    sericite: bool,
    grows_myrmekite: bool,
    radioactive: bool,
    halos: bool,
    gulfs: f64,
    color_drift: f64,
    color_zones: f64,
    zone_hue: f64,
    plucked: f64,
    hardness: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExsolutionEntry {
    mineral: String,
    composition: Option<f64>,
    pole: Direction,
    width_um: f64,
    length_um: f64,
    #[serde(default)]
    share: f64,
}

#[derive(Clone, Debug)]
pub struct Crystal {
    /// Faces of the ideal crystal: outward normal and distance for a unit-size grain.
    pub faces: Vec<(Vec3, f64)>,
    /// These faces show only on crystals that grew free (`crystal`), never on `anhedral` grains.
    pub free_faces: bool,
    pub cleavages: Vec<Cleavage>,
    pub twinning: Twinning,
    pub twin_pole: Vec3,
    pub crosses: Vec<Cross>,
    /// Density of irregular fractures, 0..1.
    pub fractures: f64,
    /// Fracture spacing, as a fraction of the grain size.
    pub fracture_spacing: f64,
    /// Fractures wider than a plain crack are lined with alteration products.
    pub fracture_width_um: f64,
    /// Lamellae of another mineral that separated on cooling.
    pub exsolution: Option<Exsolution>,
    /// Default undulose extinction, degrees.
    pub undulose_deg: f64,
    /// Fine mottling of the extinction position ("bird's eye" of micas), degrees. Above zero, the
    /// mineral grows in sheets.
    pub mottling_deg: f64,
    /// Lines of tiny fluid inclusions, 0..1.
    pub fluid_inclusions: f64,
    /// Pole of the plane that holds short flat inclusions.
    pub dashes: Option<Vec3>,
    /// A few breaks cross the whole crystal.
    pub long_breaks: bool,
    /// Its replacement leaves strings of magnetite.
    pub sheds_magnetite: bool,
    /// Cleavages crowd in parts of the grain and leave the others bare.
    pub patchy_cleavage: bool,
    /// Alteration dust follows c in streaks, nearly grey.
    pub streaked_dust: bool,
    /// Alters to flakes of white mica.
    pub sericite: bool,
    /// Myrmekite grows in the plagioclase that touches it.
    pub grows_myrmekite: bool,
    /// Darkens the minerals around it that take halos.
    pub radioactive: bool,
    pub halos: bool,
    /// Share of the free crystals that the melt has eaten in rounded gulfs.
    pub gulfs: f64,
    /// Colour that changes in patches when the recipe asks for no more, as `inside.color_drift`.
    pub color_drift: f64,
    /// Contrast of the bands of colour that follow the faces, 0 for none.
    pub color_zones: f64,
    /// How much these bands change from brown to blue: 0 for bands that are only deeper or paler.
    pub zone_hue: f64,
    /// Share of the places where polishing plucks a corner out along three cleavages, 0 for none.
    pub plucked: f64,
    /// Mohs scale: what the polish scratches.
    pub hardness: f64,
    pub laue: Laue,
    /// a, b, c in angstroms, then alpha, beta, gamma.
    pub cell: Option<[f64; 6]>,
    beta_deg: f64,
    optics: Axes,
}

#[derive(Clone, Copy, Debug)]
pub struct Cleavage {
    pub normal: Vec3,
    pub spacing_um: f64,
    /// 0..1: how continuous and visible the cracks are.
    pub quality: f64,
    /// Opening. Long cracks lined with alteration are far wider than a clean cleavage.
    pub width_um: f64,
}

#[derive(Clone, Debug)]
pub struct Exsolution {
    pub mineral: String,
    pub composition: Option<f64>,
    /// Pole of the lamellae.
    pub normal: Vec3,
    pub width_um: f64,
    pub length_um: f64,
    /// Volume taken by the lamellae when the recipe does not say.
    pub share: f64,
}

impl Default for Crystal {
    fn default() -> Self {
        CrystalEntry::default().build(Laue::default())
    }
}

impl CrystalEntry {
    /// What is wrong, if anything.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let share = |v: f64| (0.0..=1.0).contains(&v);
        let beta = self.beta_deg.unwrap_or(90.0);
        if !(60.0..150.0).contains(&beta) {
            return Err("crystal.beta_deg must be between 60 and 150");
        }
        let given: Vec<Vec3> = [self.optics.x, self.optics.y, self.optics.z]
            .into_iter()
            .flatten()
            .map(|d| d.vector(beta))
            .collect();
        let square = |a: Vec3, b: Vec3, expected: f64| (dot(a, b) - expected).abs() < 1e-6;
        match given[..] {
            [] => {}
            [a, b] if square(a, a, 1.0) && square(b, b, 1.0) && square(a, b, 0.0) => {}
            _ => return Err("crystal.optics needs two of X, Y, Z, perpendicular to each other"),
        }
        for turn in &self.optics.turns {
            if let Angle::Along(points) = &turn.angle_deg {
                if points.is_empty() || points.windows(2).any(|w| w[0].0 >= w[1].0) {
                    return Err("crystal.optics.turns: compositions must be in increasing order");
                }
            }
        }
        let on = self.faces.iter().map(|f| f.on).chain(self.cleavages.iter().map(|c| c.on));
        let poles = on.flat_map(|on| on.poles(beta)).chain(self.dashes.map(|d| d.vector(beta)));
        let lamellae = self.exsolution.iter().map(|e| e.pole.vector(beta));
        if poles.chain(lamellae).flatten().any(|v| !v.is_finite()) {
            return Err("crystal: faces, cleavages, dashes and lamellae take no plane or row by its indices");
        }
        if self.faces.iter().any(|f| !positive(f.distance)) {
            return Err("crystal.faces: distance must be more than 0");
        }
        if self.cleavages.iter().any(|c| {
            !positive(c.spacing_um) || c.width_um.is_some_and(|w| !positive(w)) || !share(c.quality)
        }) {
            return Err("crystal.cleavages: spacing_um and width_um must be more than 0, and \
                        quality between 0 and 1");
        }
        if !share(self.fractures) || !share(self.fluid_inclusions) {
            return Err("crystal: fractures and fluid_inclusions must be between 0 and 1");
        }
        if !share(self.gulfs)
            || ![self.color_drift, self.color_zones].iter().all(|v| (0.0..=3.0).contains(v))
        {
            return Err("crystal: gulfs must be between 0 and 1, color_drift and color_zones between 0 and 3");
        }
        if !share(self.plucked) || (self.plucked > 0.0 && self.cleavages.len() < 3) {
            return Err("crystal.plucked must be between 0 and 1, and takes three cleavages");
        }
        if !(1.0..=10.0).contains(&self.hardness) {
            return Err("crystal.hardness is on the Mohs scale, between 1 and 10");
        }
        if [self.fracture_spacing, self.fracture_width_um, self.cleavage_width_um]
            .into_iter()
            .any(|v| !positive(v))
        {
            return Err(
                "crystal: fracture_spacing, fracture_width_um and cleavage_width_um must be more \
                        than 0",
            );
        }
        if self.twins == Twinning::Strain && self.twin_pole.is_none() {
            return Err("crystal.twins: 'strain' needs a twin_pole");
        }
        if self.twin_pole.is_some_and(|p| (dot(p, p) - 1.0).abs() > 1e-3) {
            return Err("crystal.twin_pole must have a length of 1");
        }
        if (self.twins == Twinning::Cross) != matches!(self.crosses.len(), 1 | 2) {
            return Err(
                "crystal.crosses: 'twins: cross' needs one or two laws, and only it takes some",
            );
        }
        if self.crosses.iter().any(|c| !positive(c.share)) {
            return Err("crystal.crosses: share must be more than 0");
        }
        if let Some(e) = &self.exsolution {
            if !positive(e.width_um) || !positive(e.length_um) || !share(e.share) {
                return Err(
                    "crystal.exsolution: sizes must be more than 0 and share between 0 and 1",
                );
            }
        }
        Ok(())
    }

    pub(crate) fn build(&self, laue: Laue) -> Crystal {
        let beta_deg = self.beta_deg.unwrap_or(90.0);
        let mut faces = Vec::new();
        for f in &self.faces {
            for pole in f.on.poles(beta_deg) {
                faces.push((pole, f.distance));
                if !matches!(f.on, Planes::Trigon { .. } | Planes::OneWay { .. }) {
                    faces.push((pole.map(|v| -v), f.distance));
                }
            }
        }
        if self.faces.is_empty() {
            faces = block();
        }
        let cleavages = self.cleavages.iter().flat_map(|c| {
            c.on.poles(beta_deg).into_iter().map(|normal| Cleavage {
                normal,
                spacing_um: c.spacing_um,
                quality: c.quality,
                width_um: c.width_um.unwrap_or(self.cleavage_width_um),
            })
        });
        Crystal {
            faces,
            free_faces: self.free_faces,
            cleavages: cleavages.collect(),
            twinning: self.twins,
            twin_pole: normalize(self.twin_pole.unwrap_or([0.0, 0.0, 1.0])),
            crosses: self.crosses.clone(),
            fractures: self.fractures,
            fracture_spacing: self.fracture_spacing,
            fracture_width_um: self.fracture_width_um,
            exsolution: self.exsolution.as_ref().map(|e| Exsolution {
                mineral: e.mineral.clone(),
                composition: e.composition,
                normal: e.pole.vector(beta_deg),
                width_um: e.width_um,
                length_um: e.length_um,
                share: e.share,
            }),
            undulose_deg: self.undulose_deg,
            mottling_deg: self.mottling_deg,
            fluid_inclusions: self.fluid_inclusions,
            dashes: self.dashes.map(|d| d.vector(beta_deg)),
            long_breaks: self.long_breaks,
            sheds_magnetite: self.sheds_magnetite,
            patchy_cleavage: self.patchy_cleavage,
            streaked_dust: self.streaked_dust,
            sericite: self.sericite,
            grows_myrmekite: self.grows_myrmekite,
            radioactive: self.radioactive,
            halos: self.halos,
            gulfs: self.gulfs,
            color_drift: self.color_drift,
            color_zones: self.color_zones,
            zone_hue: self.zone_hue,
            plucked: self.plucked,
            hardness: self.hardness,
            laue,
            cell: None,
            beta_deg,
            optics: self.optics.clone(),
        }
    }

    pub(crate) fn guest(&self) -> Option<&str> {
        self.exsolution.as_ref().map(|e| e.mineral.as_str())
    }
}

/// The faces of a grain that shows none of its own.
fn block() -> Vec<(Vec3, f64)> {
    let poles = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    poles.into_iter().flat_map(|p: Vec3| [(p, 0.45), (p.map(|v| -v), 0.45)]).collect()
}

impl Crystal {
    /// A grain that had to fit between the others has no faces of its own, for the minerals that say so.
    pub(crate) fn hemmed_in(&mut self) {
        if self.free_faces {
            self.faces = block();
        }
    }

    /// A mass of tiny crystals shows none of what follows the lattice of a single one.
    pub(crate) fn lose_unity(&mut self) {
        self.cleavages.clear();
        self.twinning = Twinning::None;
        self.exsolution = None;
        self.dashes = None;
        self.fluid_inclusions = 0.0;
        self.undulose_deg = 0.0;
        self.halos = false;
        self.sericite = false;
    }

    /// Unit vector of a direction, in the crystal frame. Not a number for a plane or a row of a mineral whose cell is
    /// unknown.
    pub fn direction(&self, direction: Direction) -> Vec3 {
        match direction {
            // Trigonal and hexagonal minerals have a at 120 degrees from b.
            Direction::Axis(Axis::A) if self.laue.hexagonal_axes() => {
                let (s, c) = deg(-30.0);
                [c, s, 0.0]
            }
            Direction::Plane { plane: [h, k, l] } => self.cell.map_or([f64::NAN; 3], |cell| {
                let [a, b, c] = cell_axes(cell);
                let across = [cross(b, c), cross(c, a), cross(a, b)];
                normalize(std::array::from_fn(|i| {
                    h * across[0][i] + k * across[1][i] + l * across[2][i]
                }))
            }),
            Direction::Row { row: [u, v, w] } => self.cell.map_or([f64::NAN; 3], |cell| {
                let [a, b, c] = cell_axes(cell);
                normalize(std::array::from_fn(|i| u * a[i] + v * b[i] + w * c[i]))
            }),
            _ => normalize(direction.vector(self.beta_deg)),
        }
    }

    /// Half turn that takes one crystal of a cross to the other, by the law of this rank.
    pub(crate) fn cross(&self, law: usize) -> Mat3 {
        rotation(self.direction(self.crosses[law].on), std::f64::consts::PI)
    }

    /// Half turn that takes a crystal to the third of a group, by the first law again, on the twin plane that
    /// faces the other one: the three c axes lie in one plane.
    pub(crate) fn third(&self) -> Mat3 {
        let [x, y, z] = self.direction(self.crosses[0].on);
        rotation([-x, -y, z], std::f64::consts::PI)
    }

    /// Whether three crystals can grow together by the first law, each at about 60 degrees from the others.
    pub(crate) fn has_third(&self) -> bool {
        !self.crosses.is_empty() && (55.0..65.0).contains(&self.cross_deg(0))
    }

    /// Angle between the c axes of the two crystals of a cross, 0 to 90 degrees.
    pub fn cross_deg(&self, law: usize) -> f64 {
        self.cross(law)[2][2].abs().min(1.0).acos().to_degrees()
    }

    /// Law whose crosses have this angle, give or take 5 degrees.
    pub(crate) fn nearest_cross(&self, angle_deg: f64) -> Option<usize> {
        let gap = |k: &usize| (self.cross_deg(*k) - angle_deg).abs();
        (0..self.crosses.len()).filter(|k| gap(k) <= 5.0).min_by(|a, b| gap(a).total_cmp(&gap(b)))
    }

    /// Pole of the second set of strain twins: that of the first, turned by a third about c.
    pub(crate) fn second_pole(&self) -> Vec3 {
        let ([x, y, z], h) = (self.twin_pole, 0.75f64.sqrt());
        [-0.5 * x - h * y, h * x - 0.5 * y, z]
    }

    /// Lattice of a twin: 0 is the crystal itself, 1 and 2 are half turns of it, 3 is both.
    pub fn twin(&self, lattice: &Mat3, twin: u8) -> Mat3 {
        if self.twinning == Twinning::Cross && twin == 3 {
            return mul(lattice, &self.third());
        }
        let (a, b, c) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let [first, second] = match self.twinning {
            Twinning::Albite | Twinning::Tartan => [b, c],
            Twinning::Lamellar => [a, c],
            Twinning::Strain => [self.twin_pole, self.second_pole()],
            Twinning::Cross => {
                [0, self.crosses.len() - 1].map(|k| self.direction(self.crosses[k].on))
            }
            Twinning::Carlsbad | Twinning::None => [c, c],
        };
        let mut turned = *lattice;
        for (bit, axis) in [(1, first), (2, second)] {
            if twin & bit != 0 {
                turned = mul(&turned, &rotation(axis, std::f64::consts::PI));
            }
        }
        turned
    }

    /// Columns: optical X, Y, Z in the crystal frame. By default Z lies along c.
    pub fn optical_axes(&self, composition: Option<f64>) -> Mat3 {
        let at = |d: Direction| d.vector(self.beta_deg);
        let o = &self.optics;
        let (x, y, z) = match (o.x.map(at), o.y.map(at), o.z.map(at)) {
            (Some(x), Some(y), _) => (x, y, cross(x, y)),
            (_, Some(y), Some(z)) => (cross(y, z), y, z),
            (Some(x), _, Some(z)) => (x, cross(z, x), z),
            _ => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        };
        o.turns.iter().fold(from_columns(x, y, z), |axes, turn| {
            let angle = match &turn.angle_deg {
                Angle::Fixed(angle) => *angle,
                Angle::Along(points) => interpolate(points, composition.unwrap_or(0.5)),
            };
            mul(&rotation(at(turn.about), turn.times * angle.to_radians()), &axes)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optical_axes_are_right_handed_frames() {
        let catalog = crate::Catalog::builtin();
        for name in catalog.names() {
            let m = catalog.crystal(name).unwrap().optical_axes(Some(0.45));
            let col = |j: usize| [m[0][j], m[1][j], m[2][j]];
            let (x, y, z) = (col(0), col(1), col(2));
            for (a, b, expected) in [(x, x, 1.0), (y, y, 1.0), (x, y, 0.0), (y, z, 0.0)] {
                assert!((dot(a, b) - expected).abs() < 1e-9, "{name}");
            }
            assert!((dot(cross(x, y), z) - 1.0).abs() < 1e-9, "{name} is left-handed");
        }
    }
}
