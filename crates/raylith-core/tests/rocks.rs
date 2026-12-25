//! Whole rocks: the assembly must respect its recipe and the laws of the single crystal.

use raylith_core::recipe::{Habit, RECIPES};
use raylith_core::rock::Block;
use raylith_core::{Catalog, CutOptions, Mode, Rock, ThinSection, View};

fn cut(rock: &Rock, size: usize, pixel_um: f64, seed: u64) -> ThinSection {
    let options = CutOptions {
        width_px: size,
        height_px: size,
        pixel_um,
        thickness_um: 30.0,
        supersample: 1,
        seed,
    };
    ThinSection::cut(rock, &Catalog::builtin(), options).unwrap()
}

fn ideal(mode: Mode, stage_deg: f64) -> View {
    View { camera: None, exposure: Some(1.0), ..View::new(mode, stage_deg) }
}

#[test]
fn every_recipe_reaches_its_proportions() {
    for (name, _) in RECIPES {
        let rock = Rock::builtin(name).unwrap();
        // Wide enough to hold many grains of the coarsest phase.
        let coarsest = rock
            .phases
            .iter()
            .filter(|p| p.habit != Habit::Mosaic && p.fraction > 0.05)
            .map(|p| p.size_um)
            .fold(rock.mosaic.size_um, f64::max);
        let side = coarsest * 14.0;
        let block = Block::new(
            &rock,
            &Catalog::builtin().with(&rock.minerals).unwrap(),
            side,
            side,
            30.0,
            1,
        )
        .unwrap();
        // Open contacts hold resin, which comes after the phases of the recipe.
        let mut share = vec![0.0; block.materials.len()];
        let n = 160;
        for j in 0..n {
            for i in 0..n {
                let at = |v: usize| (v as f64 + 0.5) * side / n as f64;
                let hit = block.locate([at(i), at(j), 15.0]);
                share[block.grains[hit.grain as usize].material] += 1.0 / (n * n) as f64;
            }
        }
        // They take a little of every mineral: the recipe gives the shares of what is left.
        let resin: f64 = share.split_off(rock.phases.len()).iter().sum();
        for (phase, share) in rock.phases.iter().zip(share) {
            let share = share / (1.0 - resin);
            let gap = (share - phase.fraction).abs();
            assert!(gap < 0.04, "{name}: {} {share:.3} for {}", phase.mineral, phase.fraction);
        }
    }
}

#[test]
fn same_seed_same_rock() {
    let rock = Rock::builtin("granite").unwrap();
    let image = |seed| cut(&rock, 60, 12.0, seed).image(&View::new(Mode::Xpl, 20.0));
    assert_eq!(image(5), image(5));
    assert_ne!(image(5), image(6));
}

#[test]
fn a_quarter_turn_of_the_stage_changes_nothing_between_crossed_polars() {
    // Without defocus: relief follows the polarizer, interference colours do not.
    let view = |stage| View { defocus_um: 0.0, ..ideal(Mode::Xpl, stage) };
    let pair = |rock: &Rock| {
        let section = cut(rock, 80, 8.0, 2);
        (section.linear_image(&view(25.0)), section.linear_image(&view(115.0)))
    };
    let quartz = Rock::from_yaml(
        "name: q\nmosaic: { size_um: 330, suture_um: 26 }\nphases:\n\
         - { mineral: quartz, fraction: 1.0, inside: { undulose_deg: 7 } }\n",
    );
    let (a, b) = pair(&quartz.unwrap());
    let worst =
        a.iter().flatten().zip(b.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    assert!(worst < 0.002, "{worst}");
    // Steep edges of mica still lose a little light, equally in every colour.
    let (a, b) = pair(&Rock::builtin("quartzite").unwrap());
    for (a, b) in a.iter().zip(&b) {
        for (i, j) in [(0, 1), (1, 2)] {
            let tint = (a[i] * b[j] - a[j] * b[i]).abs();
            assert!(tint < 1e-3, "{a:?} {b:?}");
        }
        assert!((a[1] - b[1]).abs() < 0.05, "{a:?} {b:?}");
    }
}

#[test]
fn garnet_and_pores_stay_dark_and_ores_are_opaque() {
    let rock = Rock::from_yaml(
        "name: t\nmosaic: { size_um: 200 }\nphases:\n\
         - { mineral: garnet, fraction: 0.4 }\n\
         - { mineral: pore, fraction: 0.3 }\n\
         - { mineral: pyrite, fraction: 0.3 }\n",
    )
    .unwrap();
    let section = cut(&rock, 100, 10.0, 4);
    assert!(section.linear_image(&ideal(Mode::Xpl, 30.0)).iter().flatten().all(|v| *v < 1e-4));
    let ppl = section.linear_image(&ideal(Mode::Ppl, 30.0));
    let reflected = section.linear_image(&ideal(Mode::Rl, 0.0));
    let minerals = section.mineral_map();
    let mean = |image: &[[f32; 3]], m: u8| {
        let values: Vec<f32> =
            image.iter().zip(&minerals).filter(|(_, k)| **k == m).map(|(v, _)| v[1]).collect();
        values.iter().sum::<f32>() / values.len() as f32
    };
    // Slanted grain edges mix a little of the neighbour into each average.
    let (ore, hole) = (mean(&ppl, 2), mean(&ppl, 1));
    assert!(ore < 0.1 && hole > 0.8, "ore {ore}, pore {hole}");
    let (ore, garnet) = (mean(&reflected, 2), mean(&reflected, 0));
    assert!(ore > 0.4 && garnet < 0.12, "ore {ore}, garnet {garnet}");
}

#[test]
fn bad_recipes_are_refused() {
    let phase = |text: &str| format!("name: t\nmosaic: {{ size_um: 100 }}\nphases:\n- {text}\n");
    for text in [
        "{ mineral: quartz, fraction: 0.5 }",
        "{ mineral: quartz, fraction: 1.0, habit: crystal }",
        "{ mineral: quartz, fraction: 1.0, size_um: -3 }",
        "{ mineral: quartz, fraction: 1.0, colour: red }",
    ] {
        assert!(Rock::from_yaml(&phase(text)).is_err(), "{text}");
    }
}

/// A message must say where the mistake is and what was expected.
#[test]
fn messages_say_where_and_what() {
    let text = |phase: &str| format!("name: t\nmosaic: {{ size_um: 100 }}\nphases:\n- {phase}\n");
    for (phase, expected) in [
        (
            "{ mineral: quarz, fraction: 1 }",
            "phases[0].mineral: unknown mineral 'quarz', did you mean 'quartz'?",
        ),
        (
            "{ mineral: quartz, fraction: 1, alteration: { clouding: 3 } }",
            "phases[0].alteration.clouding must be between 0 and 1, got 3",
        ),
        ("{ mineral: quartz, fraction: 1, composition: 0.2 }", "'quartz' has a fixed composition"),
        ("{ mineral: olivine, fraction: 1, composition: An20 }", "write Fo50 for example"),
        (
            "{ mineral: olivine, fraction: 1, composition: { mean: Fo85, sprea: 0.1 } }",
            "composition.sprea: unknown name, did you mean 'spread'?",
        ),
        ("{ mineral: quartz, fraction: half }", "'rest'"),
        ("{ mineral: quartz, fraction: 0.6 }", "fractions add up to 0.6, not 1"),
    ] {
        let message = Rock::from_yaml(&text(phase)).unwrap_err().to_string();
        assert!(message.contains(expected), "{message}");
    }
    assert!(Rock::builtin("granit").unwrap_err().to_string().contains("did you mean 'granite'?"));
}

#[test]
fn rest_notations_and_round_trip() {
    let rock = Rock::from_yaml(
        "{ name: t, mosaic: { size_um: 100 }, phases: [\
         { mineral: plagioclase, fraction: 0.3, composition: { mean: An22, spread: 0.1 } },\
         { mineral: quartz, fraction: rest }] }",
    )
    .unwrap();
    assert!((rock.phases[1].fraction - 0.7).abs() < 1e-12);
    assert_eq!(rock.phases[0].composition.value(), Some(0.22));
    for (name, _) in RECIPES {
        let rock = Rock::builtin(name).unwrap();
        let again = Rock::from_yaml(&rock.to_yaml().unwrap()).unwrap();
        // The notation of an amount (An22) is written back as a number.
        assert_eq!(rock.to_yaml().unwrap(), again.to_yaml().unwrap());
    }
}
