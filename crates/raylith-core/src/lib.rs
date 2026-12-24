//! Raylith core: optics of a crystal in a polarizing microscope.
//!
//! Frame: light travels along +z, the polarizer is along x (east-west), the analyzer along y.

pub mod catalog;
pub mod cie;
pub mod color;
pub mod microscope;
pub mod optics;

pub use catalog::{Catalog, CatalogError};
pub use microscope::{Analyzer, Microscope};
pub use optics::{Orientation, Section, Transparent};
