//! What a petrographer knows about each mineral beyond its indices: how the optical axes sit in
//! the crystal, its habit, cleavages, twins and typical flaws.
//!
//! Crystal frame: z along c, y along b, x along a* (perpendicular to b and c).
//! Entries marked ESTIMATE are not published measurements.

use crate::math::{cross, from_columns, normalize, rotation, Mat3, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twinning {
    None,
    /// Polysynthetic albite lamellae parallel to (010), plus Carlsbad.
    Albite,
    /// One Carlsbad plane.
    Carlsbad,
    /// Crossed albite and pericline lamellae.
    Tartan,
    /// A few broad lamellae parallel to (100).
    Lamellar100,
    /// Thin lamellae parallel to {018}, made by strain in calcite.
    Calcite,
}

/// Pole of the calcite twin plane {018}, 26.3 degrees from c, opposite a cleavage.
pub const CALCITE_TWIN_POLE: Vec3 = [0.22154, 0.38371, 0.89649];

#[derive(Clone, Debug)]
pub struct Crystal {
    /// Faces of the ideal crystal: outward normal and distance for a unit-size grain.
    pub faces: Vec<(Vec3, f64)>,
    pub cleavages: Vec<Cleavage>,
    pub twinning: Twinning,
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
    /// Fine mottling of the extinction position ("bird's eye" of micas), degrees.
    pub mottling_deg: f64,
    /// Lines of tiny fluid inclusions, 0..1.
    pub fluid_inclusions: f64,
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

/// ESTIMATE: planes from the literature, sizes chosen by eye.
#[derive(Clone, Copy, Debug)]
pub struct Exsolution {
    pub mineral: &'static str,
    pub composition: Option<f64>,
    /// Pole of the lamellae.
    pub normal: Vec3,
    pub width_um: f64,
    pub length_um: f64,
    /// Volume taken by the lamellae when the recipe does not say.
    pub share: f64,
}

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn deg(angle: f64) -> (f64, f64) {
    angle.to_radians().sin_cos()
}

/// Monoclinic angle beta, degrees (Handbook of Mineralogy cell data).
fn beta(mineral: &str) -> f64 {
    match mineral {
        "biotite" => 100.0,
        "muscovite" => 95.5,
        "augite" => 106.97,
        "hornblende" => 104.77,
        "epidote" => 115.38,
        "orthoclase" => 116.07,
        "microcline" => 115.97,
        "plagioclase" => 116.3,
        "chlorite" => 96.35,
        "antigorite" => 91.14,
        _ => 90.0,
    }
}

/// Columns: optical X, Y, Z in the crystal frame. `composition` matters for plagioclase only.
pub fn optical_axes(mineral: &str, composition: f64) -> Mat3 {
    let (sb, cb) = deg(beta(mineral));
    let a = [sb, 0.0, cb];
    let c_star = [-cb, 0.0, sb];
    // Direction in (010), `angle` degrees from c towards a (into the obtuse angle beta).
    let from_c = |angle: f64| {
        let (s, c) = deg(angle);
        [s, 0.0, c]
    };
    let with_y_b = |z: Vec3| from_columns(cross(Y, z), Y, z);
    match mineral {
        "olivine" => from_columns(Y, Z, X),
        "orthopyroxene" => from_columns(Y, X, [0.0, 0.0, -1.0]),
        "andalusite" => from_columns(Z, Y, [-1.0, 0.0, 0.0]),
        "staurolite" => from_columns(Y, X, [0.0, 0.0, -1.0]),
        "augite" => with_y_b(from_c(42.5)),
        "hornblende" => with_y_b(from_c(-18.2)),
        "biotite" | "antigorite" => from_columns(c_star, Y, cross(c_star, Y)),
        "muscovite" => from_columns(c_star, cross(Y, c_star), Y),
        "chlorite" => with_y_b(c_star),
        // ESTIMATE: the sheet gives only Y = b; X is close to c.
        "epidote" => with_y_b(from_c(90.0)),
        "orthoclase" | "microcline" => {
            // Z = b, X 10 degrees from a towards c.
            let x = from_c(beta(mineral) - 10.0);
            let monoclinic = from_columns(x, cross(Y, x), Y);
            if mineral == "orthoclase" {
                return monoclinic;
            }
            // On (001) microcline goes dark about 15 degrees from (010): this is what makes its
            // crossed twins visible.
            crate::math::mul(&rotation(c_star, 15f64.to_radians()), &monoclinic)
        }
        "plagioclase" => {
            // ESTIMATE: feldspar-like frame, tilted about a so that the extinction angle against
            // (010) grows with anorthite the way the classic Michel-Levy curve does.
            let tilt = plagioclase_tilt(composition).to_radians();
            let base = from_columns(a, cross(Y, a), Y);
            let tilted = crate::math::mul(&rotation(a, tilt), &base);
            crate::math::mul(&rotation(Z, 0.4 * tilt), &tilted)
        }
        "kyanite" => {
            let (s, c) = deg(30.0);
            let z = [0.0, s, c];
            from_columns(X, cross(z, X), z)
        }
        // Sillimanite and uniaxial minerals: Z along c.
        _ => from_columns(X, Y, Z),
    }
}

/// ESTIMATE, degrees.
fn plagioclase_tilt(an: f64) -> f64 {
    const CURVE: [(f64, f64); 8] = [
        (0.0, -16.0),
        (0.2, 0.0),
        (0.3, 10.0),
        (0.4, 20.0),
        (0.5, 27.0),
        (0.6, 32.0),
        (0.7, 37.0),
        (1.0, 47.0),
    ];
    let i = CURVE.partition_point(|p| p.0 <= an).clamp(1, CURVE.len() - 1);
    let ((x0, y0), (x1, y1)) = (CURVE[i - 1], CURVE[i]);
    y0 + (an - x0) / (x1 - x0) * (y1 - y0)
}

/// Normals at `angle` degrees on both sides of a*, in the plane perpendicular to c.
fn prism(angle: f64) -> [Vec3; 2] {
    let (s, c) = deg(angle);
    [[c, s, 0.0], [c, -s, 0.0]]
}

fn both(faces: &mut Vec<(Vec3, f64)>, normal: Vec3, distance: f64) {
    let n = normalize(normal);
    faces.push((n, distance));
    faces.push((n.map(|v| -v), distance));
}

pub fn crystal(mineral: &str) -> Crystal {
    let (sb, cb) = deg(beta(mineral));
    let c_star = [-cb, 0.0, sb];
    let mut faces = Vec::new();
    let mut cleavages = Vec::new();
    let mut cleave = |normal: Vec3, spacing_um: f64, quality: f64| {
        let normal = normalize(normal);
        cleavages.push(Cleavage { normal, spacing_um, quality, width_um: 0.7 });
    };
    let mut twinning = Twinning::None;
    let (mut fractures, mut undulose_deg, mut mottling_deg, mut fluid) = (0.12, 0.6, 0.0, 0.0);
    match mineral {
        "plagioclase" => {
            both(&mut faces, Y, 0.27);
            both(&mut faces, c_star, 0.62);
            for n in prism(60.0) {
                both(&mut faces, n, 0.5);
            }
            both(&mut faces, X, 0.55);
            cleave(c_star, 70.0, 0.45);
            cleave(Y, 110.0, 0.25);
            twinning = Twinning::Albite;
        }
        "orthoclase" | "microcline" => {
            both(&mut faces, Y, 0.4);
            both(&mut faces, c_star, 0.55);
            for n in prism(60.0) {
                both(&mut faces, n, 0.5);
            }
            cleave(c_star, 80.0, 0.45);
            cleave(Y, 120.0, 0.3);
            twinning = if mineral == "microcline" { Twinning::Tartan } else { Twinning::Carlsbad };
        }
        "biotite" | "muscovite" | "chlorite" | "lizardite" | "antigorite" => {
            both(&mut faces, c_star, if mineral == "biotite" { 0.24 } else { 0.13 });
            let side = normalize(cross(Y, c_star));
            for k in 0..3 {
                let (s, c) = deg(60.0 * f64::from(k));
                both(&mut faces, std::array::from_fn(|i| c * Y[i] + s * side[i]), 0.55);
            }
            cleave(c_star, 7.0, 0.9);
            (fractures, undulose_deg, mottling_deg) = (0.0, 1.5, 3.0);
        }
        "augite" | "orthopyroxene" => {
            let angle = if mineral == "augite" { 46.4 } else { 45.9 };
            for n in prism(angle) {
                both(&mut faces, n, 0.45);
                cleave(n, 13.0, 0.5);
            }
            // Parting and very fine lamellae.
            cleave(X, 9.0, 0.55);
            both(&mut faces, X, 0.42);
            both(&mut faces, Y, 0.42);
            both(&mut faces, c_star, 0.7);
            fractures = 0.55;
            if mineral == "augite" {
                twinning = Twinning::Lamellar100;
            }
        }
        "hornblende" => {
            for n in prism(28.0) {
                both(&mut faces, n, 0.36);
                cleave(n, 20.0, 0.85);
            }
            both(&mut faces, Y, 0.45);
            both(&mut faces, c_star, 0.75);
            fractures = 0.15;
        }
        "olivine" => {
            for n in prism(47.0) {
                both(&mut faces, n, 0.45);
            }
            both(&mut faces, Y, 0.48);
            both(&mut faces, [0.0, 0.6, 0.8], 0.55);
            both(&mut faces, [0.0, -0.6, 0.8], 0.55);
            (fractures, undulose_deg) = (0.72, 1.5);
        }
        "quartz" => (fractures, undulose_deg, fluid) = (0.10, 5.0, 0.6),
        "calcite" => {
            // Cleavage rhombohedron {104}: poles 44.6 degrees from c.
            for k in 0..3 {
                let (s, c) = deg(120.0 * f64::from(k));
                let (st, ct) = deg(44.6);
                cleave([st * c, st * s, ct], 35.0, 0.9);
            }
            twinning = Twinning::Calcite;
            fractures = 0.05;
        }
        "garnet" => {
            for (a, b) in [(X, Y), (X, Z), (Y, Z)] {
                both(&mut faces, std::array::from_fn(|i| a[i] + b[i]), 0.48);
                both(&mut faces, std::array::from_fn(|i| a[i] - b[i]), 0.48);
            }
            fractures = 0.8;
        }
        "apatite" | "tourmaline" => {
            for k in 0..3 {
                let (s, c) = deg(60.0 * f64::from(k));
                both(&mut faces, [c, s, 0.0], 0.28);
            }
            both(&mut faces, Z, 0.9);
        }
        "zircon" => {
            both(&mut faces, X, 0.3);
            both(&mut faces, Y, 0.3);
            for (x, y) in [(0.75, 0.0), (0.0, 0.75)] {
                both(&mut faces, [x, y, 0.66], 0.55);
                both(&mut faces, [-x, -y, 0.66], 0.55);
            }
        }
        "magnetite" | "pyrite" | "galena" | "tennantite" => {
            for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                both(&mut faces, [x, y, 1.0], 0.42);
            }
        }
        "ilmenite" => {
            both(&mut faces, Z, 0.2);
            for k in 0..3 {
                let (s, c) = deg(60.0 * f64::from(k));
                both(&mut faces, [c, s, 0.0], 0.5);
            }
        }
        "sillimanite" | "andalusite" | "kyanite" | "staurolite" | "epidote" => {
            both(&mut faces, X, 0.3);
            both(&mut faces, Y, 0.3);
            both(&mut faces, Z, 0.9);
            cleave(
                if mineral == "sillimanite" || mineral == "staurolite" { Y } else { X },
                35.0,
                0.6,
            );
            fractures = 0.35;
        }
        _ => {}
    }
    if faces.is_empty() {
        for n in [X, Y, Z] {
            both(&mut faces, n, 0.45);
        }
    }
    if matches!(mineral, "augite" | "orthopyroxene") {
        // Pyroxenes split along a few straight families: the prism again, and across c.
        let [p, q] = prism(46.0);
        let across = [0.12, 0.10, 0.98];
        // Augite is mostly streaked by its parting; orthopyroxene is broken in small blocks.
        let families = if mineral == "augite" {
            [(X, 15.0, 0.78, 1.0), (p, 60.0, 0.5, 1.6), (across, 110.0, 0.7, 2.4)]
        } else {
            [(p, 17.0, 0.74, 2.3), (q, 21.0, 0.66, 2.2), (across, 23.0, 0.8, 2.8)]
        };
        for (normal, spacing_um, quality, width_um) in families {
            cleavages.push(Cleavage { normal: normalize(normal), spacing_um, quality, width_um });
        }
    }
    if mineral == "olivine" {
        // No good cleavage, but long curved breaks that run in a few directions.
        for (normal, spacing_um, quality, width_um) in [
            (Y, 75.0, 0.6, 2.2),
            ([0.8, 0.3, 0.5], 95.0, 0.62, 2.6),
            ([-0.5, 0.35, 0.8], 120.0, 0.66, 3.2),
        ] {
            cleavages.push(Cleavage { normal: normalize(normal), spacing_um, quality, width_um });
        }
    }
    let (fracture_spacing, fracture_width_um) = match mineral {
        "augite" | "orthopyroxene" => (0.13, 2.2),
        "olivine" => (0.15, 2.0),
        "garnet" => (0.17, 2.2),
        _ => (0.17, 1.0),
    };
    let exsolution = match mineral {
        // Perthite: strings of albite close to the Murchison plane.
        "orthoclase" | "microcline" => Some(Exsolution {
            mineral: "plagioclase",
            composition: Some(0.04),
            normal: [0.96, 0.0, 0.28],
            width_um: 3.6,
            length_um: 42.0,
            share: 0.0,
        }),
        "orthopyroxene" => Some(Exsolution {
            mineral: "augite",
            composition: None,
            normal: X,
            width_um: 1.0,
            length_um: 120.0,
            share: 0.0,
        }),
        _ => None,
    };
    Crystal {
        faces,
        fracture_spacing,
        fracture_width_um,
        exsolution,
        cleavages,
        twinning,
        fractures,
        undulose_deg,
        mottling_deg,
        fluid_inclusions: fluid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::dot;

    #[test]
    fn optical_axes_are_right_handed_frames() {
        for name in crate::Catalog::builtin().names() {
            let m = optical_axes(name, 0.45);
            let col = |j: usize| [m[0][j], m[1][j], m[2][j]];
            let (x, y, z) = (col(0), col(1), col(2));
            for (a, b, expected) in [(x, x, 1.0), (y, y, 1.0), (x, y, 0.0), (y, z, 0.0)] {
                assert!((dot(a, b) - expected).abs() < 1e-9, "{name}");
            }
            assert!((dot(cross(x, y), z) - 1.0).abs() < 1e-9, "{name} is left-handed");
        }
    }
}
