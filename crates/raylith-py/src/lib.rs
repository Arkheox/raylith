//! Python module `raylith`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use raylith_core::color::Illuminant;
use raylith_core::{Analyzer, Catalog, CatalogError, Microscope, Orientation, Section};
use rayon::prelude::*;

fn invalid(e: CatalogError) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn microscope(mode: &str, offset_deg: f64, plate_nm: Option<f64>) -> PyResult<Microscope> {
    let analyzer = match mode {
        "ppl" => Analyzer::Out,
        "xpl" => Analyzer::Crossed { offset_deg },
        _ => return Err(PyValueError::new_err("mode must be 'ppl' or 'xpl'")),
    };
    Ok(Microscope::new(analyzer, plate_nm, Illuminant::D65))
}

/// Mineral catalogue. Without argument, the one shipped with Raylith.
#[pyclass(name = "Catalog", frozen)]
struct PyCatalog(Catalog);

#[pymethods]
impl PyCatalog {
    #[new]
    #[pyo3(signature = (path=None))]
    fn new(path: Option<std::path::PathBuf>) -> PyResult<Self> {
        Ok(Self(match path {
            Some(path) => Catalog::from_yaml(&std::fs::read_to_string(path)?).map_err(invalid)?,
            None => Catalog::builtin(),
        }))
    }

    fn names(&self) -> Vec<String> {
        self.0.names().map(str::to_owned).collect()
    }

    /// Principal indices (X, Y, Z) at a wavelength.
    #[pyo3(signature = (mineral, composition=None, wavelength_nm=589.3))]
    fn indices(
        &self,
        mineral: &str,
        composition: Option<f64>,
        wavelength_nm: f64,
    ) -> PyResult<[f64; 3]> {
        let mineral = self.0.transparent(mineral, composition).map_err(invalid)?;
        Ok(mineral.principal_indices(wavelength_nm))
    }

    /// (n_fast, n_slow, angle of the slow direction in degrees) of an oriented section.
    #[pyo3(signature = (mineral, euler_deg, composition=None, wavelength_nm=589.3))]
    fn section(
        &self,
        mineral: &str,
        euler_deg: (f64, f64, f64),
        composition: Option<f64>,
        wavelength_nm: f64,
    ) -> PyResult<(f64, f64, f64)> {
        let mineral = self.0.transparent(mineral, composition).map_err(invalid)?;
        let (a, b, c) = euler_deg;
        let s = Section::new(&mineral, &Orientation::from_euler_deg(a, b, c), wavelength_nm);
        Ok((s.n_fast, s.n_slow, s.slow_angle.to_degrees()))
    }

    /// sRGB colours (0..1) of a crystal, one per stage angle.
    #[pyo3(signature = (mineral, euler_deg, stage_deg, *, thickness_um=30.0, mode="xpl",
                        composition=None, plate_nm=None, analyzer_offset_deg=0.0))]
    #[allow(clippy::too_many_arguments)]
    fn colors(
        &self,
        py: Python<'_>,
        mineral: &str,
        euler_deg: (f64, f64, f64),
        stage_deg: Vec<f64>,
        thickness_um: f64,
        mode: &str,
        composition: Option<f64>,
        plate_nm: Option<f64>,
        analyzer_offset_deg: f64,
    ) -> PyResult<Vec<[f64; 3]>> {
        if !(thickness_um.is_finite() && thickness_um >= 0.0) {
            return Err(PyValueError::new_err("thickness_um must be zero or more"));
        }
        let mineral = self.0.transparent(mineral, composition).map_err(invalid)?;
        let scope = microscope(mode, analyzer_offset_deg, plate_nm)?;
        let (a, b, c) = euler_deg;
        let orientation = Orientation::from_euler_deg(a, b, c);
        Ok(py.detach(|| scope.colors(&mineral, &orientation, thickness_um, &stage_deg)))
    }

    /// sRGB colour (0..1) of a mineral in reflected light.
    fn reflected_color(&self, mineral: &str) -> PyResult<[f64; 3]> {
        self.0.reflected_color(mineral).map_err(invalid)
    }
}

/// Michel-Levy chart as RGB bytes, row by row: retardation grows to the right.
#[pyfunction]
#[pyo3(signature = (width, height, max_retardation_nm=2200.0))]
fn michel_levy(
    py: Python<'_>,
    width: usize,
    height: usize,
    max_retardation_nm: f64,
) -> PyResult<Bound<'_, PyBytes>> {
    let scope = microscope("xpl", 0.0, None)?;
    let row: Vec<u8> = py.detach(|| {
        (0..width)
            .into_par_iter()
            .flat_map_iter(|i| {
                let nm = max_retardation_nm * i as f64 / width.max(2).saturating_sub(1) as f64;
                scope.interference_color(nm).map(|v| (v * 255.0).round() as u8)
            })
            .collect()
    });
    Ok(PyBytes::new(py, &row.repeat(height)))
}

#[pymodule]
fn raylith(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<PyCatalog>()?;
    m.add_function(wrap_pyfunction!(michel_levy, m)?)
}
