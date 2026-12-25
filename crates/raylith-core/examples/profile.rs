//! Timing of one cut: `cargo run --release --example profile -- granite 400`
use raylith_core::{Catalog, CutOptions, Rock, ThinSection};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "granite".into());
    let size = args.next().and_then(|v| v.parse().ok()).unwrap_or(400);
    let options = CutOptions {
        width_px: size,
        height_px: size,
        pixel_um: 2.5,
        thickness_um: 30.0,
        supersample: 2,
        seed: 1,
    };
    let start = Instant::now();
    let rock = Rock::builtin(&name).expect("rock");
    let catalog = Catalog::builtin().with(&rock.minerals).expect("minerals");
    let block = raylith_core::rock::Block::new(
        &rock,
        &catalog,
        2.5 * size as f64,
        2.5 * size as f64,
        30.0,
        3,
    )
    .expect("block");
    println!("{name}: block {:?}, {} grains", start.elapsed(), block.grains.len());
    println!("candidates per bucket (crystals, cells): {:?}", block.density());
    let start = Instant::now();
    ThinSection::cut(&rock, &Catalog::builtin(), options).expect("section");
    println!("block and tracing {:?}", start.elapsed());
}
