//! Python module `raylith`.

use numpy::{PyArray1, PyArray2, PyArray3, PyArrayMethods};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use raylith_core::color::Illuminant;
use raylith_core::recipe::RECIPES;
use raylith_core::rock::FRAGMENT;
use raylith_core::{
    Analyzer, Camera, Catalog, CatalogError, CutOptions, Microscope, Mode, Orientation, Rock,
    RockError, Section, ThinSection, View,
};
use rayon::prelude::*;

fn invalid(e: CatalogError) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn invalid_rock(e: RockError) -> PyErr {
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

/// A rock recipe: minerals, proportions, sizes and textures.
#[pyclass(name = "Rock", frozen)]
struct PyRock(Rock);

#[pymethods]
impl PyRock {
    /// One of the recipes shipped with Raylith, see `raylith.rocks()`.
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        Rock::builtin(name).map(Self).map_err(invalid_rock)
    }

    #[staticmethod]
    fn from_yaml(text: &str) -> PyResult<Self> {
        Rock::from_yaml(text).map(Self).map_err(invalid_rock)
    }

    #[getter]
    fn name(&self) -> &str {
        &self.0.name
    }

    /// Another sample of the same rock type: proportions, sizes and alteration drift by about
    /// `amount` (0.2 = 20 %).
    #[pyo3(signature = (amount=0.2, seed=0))]
    fn vary(&self, amount: f64, seed: u64) -> PyResult<Self> {
        if !(0.0..=1.0).contains(&amount) {
            return Err(PyValueError::new_err("amount must be between 0 and 1"));
        }
        Ok(Self(self.0.vary(amount, seed)))
    }

    /// Builds the grains and cuts a thin section.
    #[pyo3(signature = (width=1000, height=1000, *, pixel_um=2.0, seed=0, thickness_um=30.0,
                        supersample=2, catalog=None))]
    #[allow(clippy::too_many_arguments)]
    fn cut(
        &self,
        py: Python<'_>,
        width: usize,
        height: usize,
        pixel_um: f64,
        seed: u64,
        thickness_um: f64,
        supersample: usize,
        catalog: Option<&PyCatalog>,
    ) -> PyResult<PyThinSection> {
        let builtin;
        let catalog = match catalog {
            Some(c) => &c.0,
            None => {
                builtin = Catalog::builtin();
                &builtin
            }
        };
        let options = CutOptions {
            width_px: width,
            height_px: height,
            pixel_um,
            thickness_um,
            supersample,
            seed,
        };
        py.detach(|| ThinSection::cut(&self.0, catalog, options))
            .map(PyThinSection)
            .map_err(invalid_rock)
    }
}

/// A thin section on the stage of the microscope.
#[pyclass(name = "ThinSection", frozen)]
struct PyThinSection(ThinSection);

#[pymethods]
impl PyThinSection {
    /// Image as a (height, width, 3) uint8 array. The image stays fixed while the polarizers turn,
    /// so that views at several stage angles overlap exactly.
    ///
    /// mode: "ppl", "xpl" or "rl". exposure: None takes a usual setting for the mode.
    /// camera=False gives the ideal optical image. tint is the colour of an empty field.
    #[pyo3(signature = (mode="xpl", stage_deg=0.0, *, exposure=None, plate_nm=None,
                        analyzer_offset_deg=0.0, defocus_um=5.5, camera=true, blur_um=0.7,
                        noise=0.006, vignetting=0.12, tint=[1.0, 0.985, 0.95], contrast=1.0,
                        camera_seed=0))]
    #[allow(clippy::too_many_arguments)]
    fn image<'py>(
        &self,
        py: Python<'py>,
        mode: &str,
        stage_deg: f64,
        exposure: Option<f64>,
        plate_nm: Option<f64>,
        analyzer_offset_deg: f64,
        defocus_um: f64,
        camera: bool,
        blur_um: f64,
        noise: f64,
        vignetting: f64,
        tint: [f64; 3],
        contrast: f64,
        camera_seed: u64,
    ) -> PyResult<Bound<'py, PyArray3<u8>>> {
        let mode = match mode {
            "ppl" => Mode::Ppl,
            "xpl" => Mode::Xpl,
            "rl" => Mode::Rl,
            _ => return Err(PyValueError::new_err("mode must be 'ppl', 'xpl' or 'rl'")),
        };
        if [blur_um, noise, contrast, exposure.unwrap_or(1.0)]
            .iter()
            .any(|v| !(*v >= 0.0 && v.is_finite()))
        {
            return Err(PyValueError::new_err(
                "blur, noise, contrast and exposure must be zero or more",
            ));
        }
        let camera = camera.then_some(Camera {
            blur_um,
            noise,
            vignetting,
            tint,
            contrast,
            seed: camera_seed,
        });
        let view =
            View { mode, stage_deg, analyzer_offset_deg, plate_nm, exposure, defocus_um, camera };
        let bytes = py.detach(|| self.0.image(&view));
        let o = self.0.options;
        PyArray1::from_vec(py, bytes).reshape([o.height_px, o.width_px, 3])
    }

    /// Side of a pixel, in micrometres of rock.
    #[getter]
    fn pixel_um(&self) -> f64 {
        self.0.options.pixel_um
    }

    /// Exact grain number of each pixel, (height, width) uint32.
    fn grain_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u32>>> {
        let map = py.detach(|| self.0.grain_map());
        PyArray1::from_vec(py, map).reshape([self.0.options.height_px, self.0.options.width_px])
    }

    /// Like `grain_map`, with each fragment of rock counted as a single particle.
    fn particle_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u32>>> {
        let map = py.detach(|| self.0.particle_map());
        PyArray1::from_vec(py, map).reshape([self.0.options.height_px, self.0.options.width_px])
    }

    /// Index in `minerals` of each pixel, (height, width) uint8.
    fn mineral_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u8>>> {
        let names = self.minerals();
        let index: Vec<u8> = self
            .0
            .block
            .materials
            .iter()
            .map(|m| names.iter().position(|n| *n == m.phase.mineral).unwrap_or(0) as u8)
            .collect();
        let map: Vec<u8> =
            py.detach(|| self.0.mineral_map().iter().map(|&m| index[m as usize]).collect());
        PyArray1::from_vec(py, map).reshape([self.0.options.height_px, self.0.options.width_px])
    }

    /// Mineral names, in the order of the recipe and without repetition.
    #[getter]
    fn minerals(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for m in &self.0.block.materials {
            // Fragments of rock are described by the minerals they hold.
            if m.phase.mineral != FRAGMENT && !names.contains(&m.phase.mineral) {
                names.push(m.phase.mineral.clone());
            }
        }
        names
    }
}

/// Names of the rock recipes shipped with Raylith.
#[pyfunction]
fn rocks() -> Vec<&'static str> {
    RECIPES.iter().map(|r| r.0).collect()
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
fn _raylith(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<PyCatalog>()?;
    m.add_class::<PyRock>()?;
    m.add_class::<PyThinSection>()?;
    m.add_function(wrap_pyfunction!(rocks, m)?)?;
    m.add_function(wrap_pyfunction!(michel_levy, m)?)
}
