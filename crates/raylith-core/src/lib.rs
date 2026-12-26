//! Raylith core: optics of a crystal in a polarizing microscope.
//!
//! Frame: light travels along +z, the polarizer is along x (east-west), the analyzer along y.

pub mod breaks;
pub mod catalog;
pub mod cie;
pub mod color;
pub mod crystal;
pub mod fabric;
pub mod lattice;
pub mod maps;
pub mod math;
pub mod measure;
pub mod mesh;
pub mod microscope;
pub mod optics;
pub mod problem;
pub mod progress;
pub mod recipe;
pub mod render;
pub mod rock;
pub mod section;
pub mod settings;
pub mod truth;

pub use catalog::{Catalog, CatalogError};
pub use crystal::Direction;
pub use fabric::{Fractures, Layering};
pub use lattice::{Lattice, Preferred};
pub use measure::{Grains, Stats};
pub use microscope::{developed, Analyzer, Microscope};
pub use optics::{Orientation, Section, Transparent};
pub use section::Faults;

pub use mesh::Surface;
pub use problem::{Problem, Problems};
pub use recipe::{Rock, RockError};
pub use render::{photograph_figure, Camera, Mode, View};
pub use rock::Plane;
pub use section::{CutOptions, ThinSection};
pub use settings::Settings;
pub use truth::{Solid, TrueGrains, TrueStats, Volume, NO_MATTER};
