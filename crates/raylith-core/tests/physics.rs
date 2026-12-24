//! Acceptance tests of phase 1: each compares the engine with a known law of optics.

use raylith_core::color::Illuminant;
use raylith_core::optics::{band_mix, beta_from_2v, Dispersion, Transparent};
use raylith_core::{Analyzer, Catalog, Microscope, Orientation, Section};

const CROSSED: Analyzer = Analyzer::Crossed { offset_deg: 0.0 };

fn microscope(analyzer: Analyzer) -> Microscope {
    Microscope::new(analyzer, None, Illuminant::D65)
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b} (tolerance {tolerance})");
}

#[test]
fn every_transparent_mineral_resolves() {
    let catalog = Catalog::builtin();
    assert_eq!(catalog.names().count(), 29);
    let transparent = catalog.names().filter(|n| catalog.transparent(n, None).is_ok()).count();
    assert_eq!(transparent, 29 - 7); // sphalerite is an ore, but transparent
}

#[test]
fn extinction_follows_sin2_2a() {
    let quartz = Catalog::builtin().transparent("quartz", None).unwrap();
    // Optic axis in the plane of the section: maximum birefringence.
    let section = Section::new(&quartz, &Orientation::from_euler_deg(0.0, 90.0, 0.0), 589.3);
    close(section.birefringence(), 0.0091, 2e-5);
    let scope = microscope(CROSSED);
    let phase = std::f64::consts::PI * section.birefringence() * 30_000.0 / 589.3;
    for degrees in 0..360 {
        let a = section.slow_angle + f64::from(degrees).to_radians();
        let expected = (2.0 * a).sin().powi(2) * phase.sin().powi(2);
        close(scope.intensity(&section, 30.0, f64::from(degrees), 589.3), expected, 1e-12);
    }
}

#[test]
fn isotropic_sections_stay_dark() {
    let catalog = Catalog::builtin();
    let scope = microscope(CROSSED);
    // Garnet in any orientation, quartz seen down its optic axis.
    for (name, tilt) in [("garnet", 37.0), ("quartz", 0.0)] {
        let mineral = catalog.transparent(name, None).unwrap();
        let section = Section::new(&mineral, &Orientation::from_euler_deg(12.0, tilt, 71.0), 589.3);
        for stage in 0..90 {
            close(scope.intensity(&section, 30.0, f64::from(stage), 589.3), 0.0, 1e-12);
        }
    }
}

#[test]
fn biaxial_optic_axes_lie_at_v_from_z() {
    let catalog = Catalog::builtin();
    for (name, two_v) in [("sillimanite", 25.5), ("muscovite", 141.5), ("staurolite", 85.0)] {
        let mineral = catalog.transparent(name, None).unwrap();
        // phi2 = 90 puts X on the tilt circle, so the tilt runs in the optic plane XZ.
        let along = |tilt: f64| {
            Section::new(&mineral, &Orientation::from_euler_deg(0.0, tilt, 90.0), 589.3)
                .birefringence()
        };
        close(along(two_v / 2.0), 0.0, 1e-9);
        assert!(along(two_v / 2.0 + 10.0) > 1e-4 && along(two_v / 2.0 - 10.0) > 1e-4, "{name}");
        // Looking along Y shows the full birefringence.
        let [alpha, _, gamma] = mineral.principal_indices(589.3);
        let y = Section::new(&mineral, &Orientation::from_euler_deg(0.0, 90.0, 0.0), 589.3);
        close(y.birefringence(), gamma - alpha, 1e-12);
    }
}

#[test]
fn solid_solutions_match_the_catalogue() {
    let catalog = Catalog::builtin();
    let indices =
        |name: &str, x| catalog.transparent(name, Some(x)).unwrap().principal_indices(589.3);
    let fo85 = indices("olivine", 0.85);
    close(fo85[0], 1.66380, 1e-5);
    close(fo85[2], 1.70135, 1e-5);
    close(indices("plagioclase", 0.4)[1], 1.5536, 6e-5);
    close(beta_from_2v(1.528, 1.5375, 87.5), 1.5325, 6e-5);
    assert!(catalog.transparent("orthopyroxene", Some(0.4)).is_err());
    assert!(catalog.transparent("quartz", Some(0.4)).is_err());
    assert!(catalog.transparent("pyrite", None).is_err());
}

#[test]
fn michel_levy_sequence() {
    let scope = microscope(CROSSED);
    let at = |nm: f64| scope.interference_color(nm);
    close(at(0.0).iter().sum(), 0.0, 1e-12);
    // First order: bluish grey, almost pure white near 259 nm, then yellow, then red.
    let [r, g, b] = at(200.0);
    assert!(b > g && g > r, "bluish grey {:?}", [r, g, b]);
    let [r, g, b] = at(259.0);
    assert!(r.min(g).min(b) > 0.9, "white {:?}", [r, g, b]);
    // Then the named colours of the published chart.
    let [r, g, b] = at(430.0);
    assert!(r > g && g > b + 0.3, "brownish yellow {:?}", [r, g, b]);
    let [r, g, b] = at(505.0);
    assert!(r > g + 0.3 && r > b, "orange red {:?}", [r, g, b]);
    let [r, g, b] = at(664.0);
    assert!(b > g && g > r + 0.3, "sky blue {:?}", [r, g, b]);
    let [r, g, b] = at(780.0);
    assert!(g > r && g > b, "green {:?}", [r, g, b]);
    let [r, g, b] = at(910.0);
    assert!(r > b + 0.5 && g > b + 0.5, "pure yellow {:?}", [r, g, b]);
    let [r, g, b] = at(1128.0);
    assert!(b > r && r > g, "bluish violet {:?}", [r, g, b]);
}

#[test]
fn lambda_plate_turns_an_empty_field_red_and_open_field_is_white() {
    let glass =
        Transparent { indices: [Dispersion::Constant(1.52); 3], absorption_per_mm: [[0.0; 3]; 3] };
    let any = Orientation::from_euler_deg(0.0, 0.0, 0.0);
    let plate = Microscope::new(CROSSED, Some(530.0), Illuminant::D65);
    let seen = plate.colors(&glass, &any, 30.0, &[0.0])[0];
    for (a, b) in seen.iter().zip(plate.interference_color(530.0)) {
        close(*a, b, 1e-9);
    }
    for v in microscope(Analyzer::Out).colors(&glass, &any, 30.0, &[0.0])[0] {
        close(v, 1.0, 1e-9);
    }
}

#[test]
fn absorption_follows_beer_lambert() {
    let biotite = Catalog::builtin().transparent("biotite", None).unwrap();
    // Looking along Y: X and Z are in the plane.
    let section = Section::new(&biotite, &Orientation::from_euler_deg(0.0, 90.0, 0.0), 589.3);
    let to_x = -section.slow_angle.to_degrees();
    let scope = microscope(Analyzer::Out);
    // The slow wave vibrates along Z, the fast one along X.
    let [x, _, z] = biotite.absorption_per_mm.map(|mu| (-band_mix(mu, 589.3) * 0.03).exp());
    close(scope.intensity(&section, 30.0, to_x, 589.3), z, 1e-9);
    close(scope.intensity(&section, 30.0, to_x + 90.0, 589.3), x, 1e-9);
    assert!(x > 4.0 * z, "biotite is strongly pleochroic");
}

#[test]
fn ores_have_their_reflected_colour() {
    let catalog = Catalog::builtin();
    let [r, g, b] = catalog.reflected_color("pyrite").unwrap();
    assert!(r > g && g > b, "pyrite is creamy yellow");
    let chalcopyrite = catalog.reflected_color("chalcopyrite").unwrap();
    assert!(chalcopyrite[0] - chalcopyrite[2] > r - b, "chalcopyrite is yellower than pyrite");
    assert!(catalog.reflected_color("quartz").is_err());
}
