//! Raylith core: optics of a crystal in a polarizing microscope.
//!
//! Frame: light travels along +z, the polarizer is along x (east-west), the analyzer along y.

pub mod breaks;
pub mod catalog;
pub mod cie;
pub mod color;
pub mod crystal;
pub mod fabric;
pub mod maps;
pub mod math;
pub mod measure;
pub mod microscope;
pub mod optics;
pub mod recipe;
pub mod render;
pub mod rock;
pub mod section;
pub mod settings;

pub use catalog::{Catalog, CatalogError};
pub use fabric::{Fractures, Layering};
pub use measure::{Grains, Stats};
pub use microscope::{Analyzer, Microscope};
pub use optics::{Orientation, Section, Transparent};
pub use section::Faults;

pub use recipe::{Rock, RockError};
pub use render::{Camera, Mode, View};
pub use section::{CutOptions, ThinSection};
pub use settings::Settings;
