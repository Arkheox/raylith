//! Python module `raylith`.

use numpy::{PyArray1, PyArray2, PyArray3, PyArrayMethods, PyReadonlyArray2};
use pyo3::exceptions::{PyOSError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};
use raylith_core::catalog::overlay;
use raylith_core::color::Illuminant;
use raylith_core::lattice::FABRICS;
use raylith_core::problem::{line_of, number_hint};
use raylith_core::progress::{watch, Meter};
use raylith_core::recipe::Source;
use raylith_core::recipe::RECIPES;
use raylith_core::rock::FRAGMENT;
use raylith_core::settings::DEFAULTS;
use raylith_core::{
    Analyzer, Camera, Catalog, CatalogError, CutOptions, Direction, Microscope, Mode, Orientation,
    Plane, Problem, Problems, Rock, RockError, Section, ThinSection, View,
};
use rayon::prelude::*;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;
use yaml_serde::{Mapping, Value};

pyo3::create_exception!(
    raylith,
    RaylithError,
    PyValueError,
    "A recipe, a setting or an argument that Raylith cannot use. The message says where and why."
);

fn wrong(message: impl Into<String>) -> PyErr {
    RaylithError::new_err(message.into())
}

fn invalid(e: CatalogError) -> PyErr {
    wrong(e.to_string())
}

fn invalid_rock(e: RockError) -> PyErr {
    match e {
        RockError::Wrong(found) => refused(&found),
        other => wrong(other.to_string()),
    }
}

/// The error for one or several mistakes: a message for people, `problems` for programs.
fn refused(found: &Problems) -> PyErr {
    let error = wrong(found.to_string());
    Python::attach(|py| {
        let list = serde_json::to_string(&found.0).map_err(|e| wrong(e.to_string()))?;
        let list = py.import("json")?.call_method1("loads", (list,))?;
        error.value(py).setattr("_problems", list)
    })
    .map_or_else(|e| e, |()| error)
}

fn microscope(mode: &str, offset_deg: f64, plate_nm: Option<f64>) -> PyResult<Microscope> {
    let analyzer = match mode {
        "ppl" => Analyzer::Out,
        "xpl" => Analyzer::Crossed { offset_deg },
        _ => return Err(wrong("mode must be 'ppl' or 'xpl'")),
    };
    Ok(Microscope::new(analyzer, plate_nm, Illuminant::D65))
}

/// (height, width, 3) array of 8 or 16-bit levels from colours between 0 and 1.
fn levels<'py>(
    py: Python<'py>,
    colors: &[[f64; 3]],
    width: usize,
    bits: u8,
) -> PyResult<Bound<'py, PyAny>> {
    let shape = [colors.len() / width, width, 3];
    let flat = colors.as_flattened().iter();
    Ok(if bits == 16 {
        let values = flat.map(|v| (v * 65535.0).round() as u16).collect();
        PyArray1::from_vec(py, values).reshape(shape)?.into_any()
    } else {
        let values = flat.map(|v| (v * 255.0).round() as u8).collect();
        PyArray1::from_vec(py, values).reshape(shape)?.into_any()
    })
}

/// An interference figure, ideal or as a camera takes it.
fn seen(
    set: &raylith_core::Settings,
    camera: Option<PyCamera>,
    light: &[[f64; 3]],
    size: usize,
) -> Vec<[f64; 3]> {
    match camera {
        Some(camera) => raylith_core::photograph_figure(set, &camera.0, light, size),
        None => raylith_core::developed(light),
    }
}

fn check_bits(bits: u8) -> PyResult<()> {
    if bits != 8 && bits != 16 {
        return Err(wrong("bits must be 8 or 16"));
    }
    Ok(())
}

#[pyfunction(name = "_check_figure")]
fn check_figure(aperture: f64, size_px: usize, exposure: Option<f64>, bits: u8) -> PyResult<()> {
    check_bits(bits)?;
    if !(aperture > 0.0 && aperture <= 1.0) {
        return Err(wrong("aperture must be above 0 and at most 1"));
    }
    if !(1..=8192).contains(&size_px) {
        return Err(wrong("size_px must be between 1 and 8192"));
    }
    if exposure.is_some_and(|v| !(v.is_finite() && v >= 0.0)) {
        return Err(wrong("exposure must be zero or more"));
    }
    Ok(())
}

/// Python values to YAML, through JSON. Numpy numbers and arrays are accepted.
fn from_python(data: &Bound<'_, PyAny>) -> PyResult<Value> {
    let py = data.py();
    let options = PyDict::new(py);
    let plain = py.import("operator")?.call_method1("methodcaller", ("tolist",))?;
    options.set_item("default", plain)?;
    let text: String =
        py.import("json")?.call_method("dumps", (data,), Some(&options))?.extract()?;
    yaml_serde::from_str(&text).map_err(|e| wrong(e.to_string()))
}

fn mapping(data: &Bound<'_, PyAny>) -> PyResult<Mapping> {
    match from_python(data)? {
        Value::Mapping(m) => Ok(m),
        _ => Err(wrong("expected a dict")),
    }
}

fn to_python<'py>(py: Python<'py>, value: &Value) -> PyResult<Bound<'py, PyAny>> {
    let text = serde_json::to_string(value).map_err(|e| wrong(e.to_string()))?;
    py.import("json")?.call_method1("loads", (text,))
}

/// Text of a file in UTF-8, or in UTF-16 with its mark, as some Windows programs write.
#[pyfunction(name = "_read_text")]
fn read_file(path: PathBuf) -> PyResult<String> {
    let bytes = std::fs::read(&path).map_err(|e| {
        // With a number, Python picks the right class, such as FileNotFoundError. Windows has numbers of its own.
        let number = match e.kind() {
            _ if path.is_dir() => Some(21),
            _ if !cfg!(windows) => e.raw_os_error(),
            ErrorKind::NotFound => Some(2),
            ErrorKind::PermissionDenied => Some(13),
            _ => None,
        };
        PyOSError::new_err((number, e.to_string(), path.clone()))
    })?;
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units = rest.chunks(2).map(|c| <[u8; 2]>::try_from(c).ok().map(unit));
        units.collect::<Option<Vec<u16>>>().and_then(|v| String::from_utf16(&v).ok())
    };
    let text = match bytes.as_slice() {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8(rest.to_vec()).ok(),
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        _ => String::from_utf8(bytes).ok(),
    };
    text.ok_or_else(|| {
        wrong(format!(
            "{}: this file is not text in UTF-8: save it again from your editor, with the encoding UTF-8",
            path.display()
        ))
    })
}

/// Mineral catalogue. Without argument, the one shipped with Raylith.
///
/// `changes` gives only what differs: `{"biotite": {"crystal": {"fractures": 0.2}}}`.
#[pyclass(name = "Catalog", module = "raylith", frozen)]
struct PyCatalog(Arc<Catalog>);

impl PyCatalog {
    fn or_shared(catalog: Option<&Self>) -> Arc<Catalog> {
        catalog.map_or_else(|| Arc::new(Catalog::shared().clone()), |c| c.0.clone())
    }
}

#[pymethods]
impl PyCatalog {
    #[new]
    #[pyo3(signature = (path=None, *, changes=None))]
    fn new(path: Option<PathBuf>, changes: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let mut catalog = match path {
            Some(path) => Catalog::from_yaml(&read_file(path)?).map_err(invalid)?,
            None => Catalog::shared().clone(),
        };
        if let Some(changes) = changes {
            catalog = catalog.with(&mapping(changes)?).map_err(invalid)?;
        }
        Ok(Self(Arc::new(catalog)))
    }

    fn __repr__(&self) -> String {
        format!("Catalog({} minerals)", self.0.names().count())
    }

    /// Everything the catalogue holds about a mineral.
    fn entry<'py>(&self, py: Python<'py>, mineral: &str) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, self.0.source(mineral).map_err(invalid)?)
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

    /// (n_fast, n_slow, angle of the slow direction in degrees) of an oriented section. `euler_deg` turns the axes of the
    /// indices, X (least), Y and Z (greatest), as `Rz(first) * Rx(second) * Rz(third)`: not the axes a, b and c of the crystal.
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

    /// sRGB colours (0..1) of a crystal, one per stage angle. `euler_deg` turns the axes of the indices X, Y and Z, not those
    /// of the crystal: see `section`.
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
            return Err(wrong("thickness_um must be zero or more"));
        }
        let mineral = self.0.transparent(mineral, composition).map_err(invalid)?;
        let scope = microscope(mode, analyzer_offset_deg, plate_nm)?;
        let (a, b, c) = euler_deg;
        let orientation = Orientation::from_euler_deg(a, b, c);
        Ok(py.detach(|| scope.colors(&mineral, &orientation, thickness_um, &stage_deg)))
    }

    /// Conoscopy: the interference figure of a crystal, between crossed polars in convergent light. `euler_deg` turns the axes
    /// of the indices X, Y and Z, not those of the crystal: see `section`.
    /// Each point of the disc is one direction, from the light path at the centre to `aperture` (sine of
    /// the angle in air, 0.85 for a usual objective) at the edge. (size_px, size_px, 3) array.
    /// camera: None gives the ideal figure; a Camera adds its tint, noise, contrast and dark corners, and the blur and the dust
    /// of the settings `figure`.
    #[pyo3(signature = (mineral, euler_deg, stage_deg=0.0, *, thickness_um=30.0, composition=None,
                        plate_nm=None, aperture=0.85, size_px=400, exposure=None, camera=None, bits=8))]
    #[allow(clippy::too_many_arguments)]
    fn interference_figure<'py>(
        &self,
        py: Python<'py>,
        mineral: &str,
        euler_deg: (f64, f64, f64),
        stage_deg: f64,
        thickness_um: f64,
        composition: Option<f64>,
        plate_nm: Option<f64>,
        aperture: f64,
        size_px: usize,
        exposure: Option<f64>,
        camera: Option<PyCamera>,
        bits: u8,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_figure(aperture, size_px, exposure, bits)?;
        if !(thickness_um.is_finite() && thickness_um >= 0.0) {
            return Err(wrong("thickness_um must be zero or more"));
        }
        let mineral = self.0.transparent(mineral, composition).map_err(invalid)?;
        let scope = microscope("xpl", 0.0, plate_nm)?;
        let (a, b, c) = euler_deg;
        let axes = Orientation::from_euler_deg(a, b, c);
        let set = raylith_core::Settings::default();
        let exposure = exposure.unwrap_or(set.exposure.xpl);
        let colors = py.detach(|| {
            let light =
                scope.figure(&mineral, &axes, thickness_um, stage_deg, aperture, size_px, exposure);
            seen(&set, camera, &light, size_px)
        });
        levels(py, &colors, size_px, bits)
    }

    /// sRGB colour (0..1) of a mineral in reflected light.
    fn reflected_color(&self, mineral: &str) -> PyResult<[f64; 3]> {
        self.0.reflected_color(mineral).map_err(invalid)
    }
}

/// A rock recipe: minerals, proportions, sizes and textures.
#[pyclass(name = "Rock", module = "raylith", frozen, eq)]
#[derive(Clone)]
struct PyRock {
    rock: Rock,
    catalog: Arc<Catalog>,
}

impl PartialEq for PyRock {
    fn eq(&self, other: &Self) -> bool {
        yaml_serde::to_value(&self.rock).ok() == yaml_serde::to_value(&other.rock).ok()
    }
}

impl PyRock {
    fn value(&self) -> PyResult<Value> {
        yaml_serde::to_value(&self.rock).map_err(|e| wrong(e.to_string()))
    }

    fn read(text: &str, catalog: Option<&PyCatalog>) -> PyResult<Self> {
        let catalog = PyCatalog::or_shared(catalog);
        let rock = Rock::read(text, &catalog).map_err(invalid_rock)?;
        Ok(Self { rock, catalog })
    }

    fn from_value(value: &Value, catalog: Arc<Catalog>) -> PyResult<Self> {
        let rock = Rock::from_value(value, &catalog).map_err(invalid_rock)?;
        Ok(Self { rock, catalog })
    }
}

#[pymethods]
impl PyRock {
    /// One of the recipes shipped with Raylith, see `raylith.rocks()`.
    #[new]
    #[pyo3(signature = (name, *, catalog=None))]
    fn new(name: &str, catalog: Option<&PyCatalog>) -> PyResult<Self> {
        let catalog = PyCatalog::or_shared(catalog);
        Ok(Self { rock: Rock::builtin(name).map_err(invalid_rock)?, catalog })
    }

    /// Recipe in a file, YAML or JSON.
    #[staticmethod]
    #[pyo3(signature = (path, *, catalog=None))]
    fn open(path: PathBuf, catalog: Option<&PyCatalog>) -> PyResult<Self> {
        let catalog = PyCatalog::or_shared(catalog);
        let rock = Rock::read(&read_file(path.clone())?, &catalog).map_err(|e| match e {
            RockError::Wrong(mut found) => {
                let file = Some(path.display().to_string());
                found.0.iter_mut().for_each(|p| p.file.clone_from(&file));
                refused(&found)
            }
            other => wrong(format!("{}: {other}", path.display())),
        })?;
        Ok(Self { rock, catalog })
    }

    #[staticmethod]
    #[pyo3(signature = (text, *, catalog=None))]
    fn from_yaml(text: &str, catalog: Option<&PyCatalog>) -> PyResult<Self> {
        Self::read(text, catalog)
    }

    #[staticmethod]
    #[pyo3(signature = (data, *, catalog=None))]
    fn from_dict(data: &Bound<'_, PyAny>, catalog: Option<&PyCatalog>) -> PyResult<Self> {
        Self::from_value(&from_python(data)?, PyCatalog::or_shared(catalog))
    }

    #[getter]
    fn name(&self) -> &str {
        &self.rock.name
    }

    /// Every setting of the engine for this rock, defaults included.
    #[getter]
    fn settings<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &Value::Mapping(self.rock.settings.values()))
    }

    /// The complete recipe, defaults included.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.value()?)
    }

    /// The complete recipe, defaults included.
    fn to_yaml(&self) -> PyResult<String> {
        self.rock.to_yaml().map_err(invalid_rock)
    }

    /// The same rock with some sections changed: `rock.replace(damage={"cracks": 0.3})`. Groups are
    /// merged, lists such as `phases` are replaced whole.
    #[pyo3(signature = (**changes))]
    fn replace(&self, changes: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let mut value = self.value()?;
        if let Some(changes) = changes {
            overlay(&mut value, &from_python(changes)?);
        }
        Self::from_value(&value, self.catalog.clone())
    }

    fn __repr__(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for p in &self.rock.phases {
            let what = match &p.rock {
                Some(Source::Name(name)) => name,
                Some(Source::Recipe(rock)) => &rock.name,
                None => &p.mineral,
            };
            let digits = usize::from(p.fraction < 0.01);
            parts.push(format!("{what} {:.digits$} %", 100.0 * p.fraction));
        }
        format!("Rock('{}': {})", self.rock.name, parts.join(", "))
    }

    /// Another sample of the same rock type: proportions, sizes and alteration drift by about
    /// `amount` (0.2 = 20 %).
    #[pyo3(signature = (amount=0.2, seed=0))]
    fn vary(&self, amount: f64, seed: u64) -> PyResult<Self> {
        if !(0.0..=1.0).contains(&amount) {
            return Err(wrong("amount must be between 0 and 1"));
        }
        Ok(Self { rock: self.rock.vary(amount, seed), catalog: self.catalog.clone() })
    }

    /// Builds the grains and cuts a thin section. The same seed always gives the same one.
    ///
    /// direction: None for the usual slide; "front" and "side" for the two other faces of the block; or (tilt, toward) in
    /// degrees, see `ThinSection.across`. The included rocks have their foliation upright in the usual slide, as
    /// petrographers cut them: it crosses "side" too, and lies flat in "front".
    #[pyo3(signature = (width=1000, height=1000, *, pixel_um=2.0, seed=0, thickness_um=30.0,
                        supersample=2, direction=None))]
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
        direction: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<PyThinSection> {
        let way = direction.map(way).transpose()?;
        let options = CutOptions {
            width_px: width,
            height_px: height,
            pixel_um,
            thickness_um,
            supersample,
            seed,
        };
        let section = py
            .detach(|| match way {
                Some(way) => ThinSection::cut_along(&self.rock, &self.catalog, options, way),
                None => ThinSection::cut(&self.rock, &self.catalog, options),
            })
            .map_err(invalid_rock)?;
        Ok(PyThinSection { section, rock: self.clone() })
    }

    /// Three slides cut in one block, at right angles: [top, front, side]. The first is what `cut` gives with the same
    /// values; see `ThinSection.across`, with its depth, for the others.
    #[pyo3(signature = (width=1000, height=1000, *, depth_um=None, pixel_um=2.0, seed=0,
                        thickness_um=30.0, supersample=2))]
    #[allow(clippy::too_many_arguments)]
    fn cut_three<'py>(
        &self,
        py: Python<'py>,
        width: usize,
        height: usize,
        depth_um: Option<f64>,
        pixel_um: f64,
        seed: u64,
        thickness_um: f64,
        supersample: usize,
    ) -> PyResult<Vec<Bound<'py, PyAny>>> {
        let first = self.cut(py, width, height, pixel_um, seed, thickness_um, supersample, None)?;
        let ways = PyList::new(py, ["front", "side"])?.into_any();
        let others = first.across(py, Some(&ways), None, depth_um, None, None)?;
        let mut out = vec![Bound::new(py, first)?.into_any()];
        for other in others.try_iter()? {
            out.push(other?);
        }
        Ok(out)
    }

    /// Several parallel slides cut in one block, as in serial sections: `gap_um` of rock is lost between two of them.
    /// The first is what `cut` gives with the same values, the next ones lie deeper. A crystal keeps its number in
    /// `grain_map` from one slide to the next. The other values are those of `cut`.
    #[pyo3(signature = (width=1000, height=1000, *, slides=5, gap_um=100.0, pixel_um=2.0, seed=0,
                        thickness_um=30.0, supersample=2))]
    #[allow(clippy::too_many_arguments)]
    fn cut_series(
        &self,
        py: Python<'_>,
        width: usize,
        height: usize,
        slides: usize,
        gap_um: f64,
        pixel_um: f64,
        seed: u64,
        thickness_um: f64,
        supersample: usize,
    ) -> PyResult<Vec<PyThinSection>> {
        if !(1..=1000).contains(&slides) {
            return Err(wrong(format!("slides must be between 1 and 1000, got {slides}")));
        }
        let first = self.cut(py, width, height, pixel_um, seed, thickness_um, supersample, None)?;
        let more = py
            .detach(|| first.section.series(&self.rock, slides - 1, gap_um))
            .map_err(invalid_rock)?;
        let more = more.into_iter().map(|section| PyThinSection { section, rock: self.clone() });
        Ok(std::iter::once(first).chain(more).collect())
    }
}

/// The two angles of a direction to cut in, from its name or its values, in radians.
fn way(asked: &Bound<'_, PyAny>) -> PyResult<[f64; 2]> {
    let [tilt, toward]: [f64; 2] = match (asked.extract::<&str>(), asked.extract()) {
        (Ok("front"), _) => [90.0, 90.0],
        (Ok("side"), _) => [90.0, 0.0],
        (Err(_), Ok(angles)) => angles,
        _ => {
            return Err(wrong(format!(
                "direction must be \"front\", \"side\" or two angles in degrees, tilt and toward, got {}",
                asked.repr()?
            )))
        }
    };
    if !(0.0..=180.0).contains(&tilt) || !toward.is_finite() {
        return Err(wrong(format!(
            "direction must have a tilt from 0 to 180 degrees, then an angle, got [{tilt}, {toward}]"
        )));
    }
    Ok([tilt.to_radians(), toward.to_radians()])
}

/// What the instrument adds to the ideal image.
///
/// blur_um: blur of the objective. noise: of the sensor, relative to full scale. vignetting:
/// darkening of the corners. tint: colour of an empty field. contrast: above 1, shadows deepen.
/// aperture: number engraved on the objective, such as 0.25 on a 10x. It sets the finest detail, the blur of what is out of
/// focus and the light lost on steep edges; `blur_um` then adds the faults of the lens.
/// condenser: aperture of the light under the slide, set by its diaphragm; None fills the objective. Closed, it deepens the focus
/// and loses detail. exposed_for: aperture for which the exposure was set, the image growing brighter beyond it, as its square;
/// None sets the exposure again for every lens, as automatic cameras do.
#[pyclass(name = "Camera", module = "raylith", frozen, eq, from_py_object)]
#[derive(Clone, PartialEq)]
struct PyCamera(Camera);

#[pymethods]
impl PyCamera {
    #[new]
    #[pyo3(signature = (*, blur_um=0.7, noise=0.006, vignetting=0.12, tint=[1.0, 0.985, 0.95],
                        contrast=1.0, aperture=None, condenser=None, exposed_for=None, seed=0))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        blur_um: f64,
        noise: f64,
        vignetting: f64,
        tint: [f64; 3],
        contrast: f64,
        aperture: Option<f64>,
        condenser: Option<f64>,
        exposed_for: Option<f64>,
        seed: u64,
    ) -> PyResult<Self> {
        let between = |name: &str, value: f64, low: f64, high: f64| {
            if (low..=high).contains(&value) {
                return Ok(());
            }
            Err(wrong(format!("{name} must be between {low} and {high}, got {value}")))
        };
        between("blur_um", blur_um, 0.0, 1000.0)?;
        between("noise", noise, 0.0, 1.0)?;
        between("vignetting", vignetting, 0.0, 1.0)?;
        between("contrast", contrast, 0.05, 10.0)?;
        for v in tint {
            between("tint", v, 0.0, 10.0)?;
        }
        let lens = [("aperture", aperture), ("condenser", condenser), ("exposed_for", exposed_for)];
        for (name, value) in lens {
            let Some(value) = value else { continue };
            // Beyond, the lens needs oil, and light no longer goes straight up the slide.
            between(name, value, 0.01, 0.95)?;
            if aperture.is_none() {
                return Err(wrong(format!(
                    "{name} does nothing without the aperture of the objective"
                )));
            }
        }
        Ok(Self(Camera {
            blur_um,
            noise,
            vignetting,
            tint,
            contrast,
            aperture,
            condenser,
            exposed_for,
            seed,
        }))
    }

    #[getter]
    fn blur_um(&self) -> f64 {
        self.0.blur_um
    }
    #[getter]
    fn noise(&self) -> f64 {
        self.0.noise
    }
    #[getter]
    fn vignetting(&self) -> f64 {
        self.0.vignetting
    }
    #[getter]
    fn tint(&self) -> (f64, f64, f64) {
        self.0.tint.into()
    }
    #[getter]
    fn contrast(&self) -> f64 {
        self.0.contrast
    }
    #[getter]
    fn aperture(&self) -> Option<f64> {
        self.0.aperture
    }
    #[getter]
    fn condenser(&self) -> Option<f64> {
        self.0.condenser
    }
    #[getter]
    fn exposed_for(&self) -> Option<f64> {
        self.0.exposed_for
    }
    #[getter]
    fn seed(&self) -> u64 {
        self.0.seed
    }

    /// The same camera with some values changed.
    #[pyo3(signature = (**changes))]
    fn replace<'py>(
        &self,
        py: Python<'py>,
        changes: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let all = self.to_dict(py)?;
        if let Some(changes) = changes {
            all.update(changes.as_mapping())?;
        }
        py.get_type::<Self>().call((), Some(&all))
    }

    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let all = PyDict::new(py);
        all.set_item("blur_um", self.0.blur_um)?;
        all.set_item("noise", self.0.noise)?;
        all.set_item("vignetting", self.0.vignetting)?;
        all.set_item("tint", self.0.tint)?;
        all.set_item("contrast", self.0.contrast)?;
        all.set_item("aperture", self.0.aperture)?;
        all.set_item("condenser", self.0.condenser)?;
        all.set_item("exposed_for", self.0.exposed_for)?;
        all.set_item("seed", self.0.seed)?;
        Ok(all)
    }

    fn __repr__(&self) -> String {
        let Camera { blur_um, noise, vignetting, tint: [r, g, b], contrast, seed, .. } = self.0;
        let [aperture, condenser, exposed_for] =
            [self.0.aperture, self.0.condenser, self.0.exposed_for]
                .map(|a| a.map_or("None".into(), |a| a.to_string()));
        format!(
            "Camera(blur_um={blur_um}, noise={noise}, vignetting={vignetting}, \
             tint=({r}, {g}, {b}), contrast={contrast}, aperture={aperture}, condenser={condenser}, \
             exposed_for={exposed_for}, seed={seed})"
        )
    }
}

/// A thin section on the stage of the microscope.
#[pyclass(name = "ThinSection", module = "raylith", frozen)]
struct PyThinSection {
    section: ThinSection,
    rock: PyRock,
}

impl PyThinSection {
    fn map<'py, T: numpy::Element + Send>(
        &self,
        py: Python<'py>,
        compute: impl FnOnce(&ThinSection) -> Vec<T> + Send,
    ) -> PyResult<Bound<'py, PyArray2<T>>> {
        let map = py.detach(|| compute(&self.section));
        let o = self.section.options;
        PyArray1::from_vec(py, map).reshape([o.height_px, o.width_px])
    }
}

#[pymethods]
impl PyThinSection {
    /// Image as a (height, width, 3) array, uint8 or uint16 for 16 `bits`. The image stays fixed while the polarizers turn,
    /// so that views at several stage angles overlap exactly.
    ///
    /// mode: "ppl", "xpl" or "rl". exposure: None takes a usual setting for the mode.
    /// camera: None gives the ideal optical image. plate_nm: retardation of an accessory plate, 530 for the red
    /// one; two values make a wedge, that grows from the left of the image to its right.
    #[pyo3(signature = (mode="xpl", stage_deg=0.0, *, plate_nm=None, analyzer_offset_deg=0.0,
                        exposure=None, defocus_um=5.5, camera=Some(PyCamera(Camera::default())), bits=8),
           text_signature = "($self, mode='xpl', stage_deg=0.0, *, plate_nm=None, \
                             analyzer_offset_deg=0.0, exposure=None, defocus_um=5.5, \
                             camera=..., bits=8)")]
    #[allow(clippy::too_many_arguments)]
    fn image<'py>(
        &self,
        py: Python<'py>,
        mode: &str,
        stage_deg: f64,
        plate_nm: Option<&Bound<'py, PyAny>>,
        analyzer_offset_deg: f64,
        exposure: Option<f64>,
        defocus_um: f64,
        camera: Option<PyCamera>,
        bits: u8,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_bits(bits)?;
        let mode = match mode {
            "ppl" => Mode::Ppl,
            "xpl" => Mode::Xpl,
            "rl" => Mode::Rl,
            _ => return Err(wrong("mode must be 'ppl', 'xpl' or 'rl'")),
        };
        let finite = [stage_deg, analyzer_offset_deg, defocus_um].iter().all(|v| v.is_finite());
        let positive = |v: f64| v >= 0.0 && v.is_finite();
        let plate_nm = match plate_nm {
            None => None,
            Some(v) => {
                let both = v.extract::<f64>().map(|v| [v; 2]).or_else(|_| v.extract::<[f64; 2]>());
                Some(both.ok().filter(|v| v.iter().all(|v| positive(*v))).ok_or_else(|| {
                    wrong("plate_nm must be zero or more, or two of them for a wedge, such as [0, 1600]")
                })?)
            }
        };
        if !finite {
            return Err(wrong("stage_deg, analyzer_offset_deg and defocus_um must be finite"));
        }
        if !exposure.is_none_or(positive) {
            return Err(wrong("exposure must be zero or more"));
        }
        let camera = camera.map(|c| c.0);
        let view =
            View { mode, stage_deg, analyzer_offset_deg, plate_nm, exposure, defocus_um, camera };
        let o = self.section.options;
        let shape = [o.height_px, o.width_px, 3];
        Ok(if bits == 16 {
            let values = py.detach(|| self.section.image16(&view));
            PyArray1::from_vec(py, values).reshape(shape)?.into_any()
        } else {
            let values = py.detach(|| self.section.image(&view));
            PyArray1::from_vec(py, values).reshape(shape)?.into_any()
        })
    }

    /// Conoscopy: the interference figure of the grain at a pixel, between crossed polars in convergent light.
    /// Each point of the disc is one direction, from the light path at the centre to `aperture` (sine of
    /// the angle in air, 0.85 for a usual objective) at the edge. (size_px, size_px, 3) array.
    /// camera: None gives the ideal figure; a Camera adds its tint, noise, contrast and dark corners, and the blur and the dust
    /// of the settings `figure`.
    /// It uses the mean composition of the grain. An error tells when there is no transparent crystal.
    #[pyo3(signature = (column, row, stage_deg=0.0, *, plate_nm=None, aperture=0.85, size_px=400,
                        exposure=None, camera=None, bits=8))]
    #[allow(clippy::too_many_arguments)]
    fn interference_figure<'py>(
        &self,
        py: Python<'py>,
        column: usize,
        row: usize,
        stage_deg: f64,
        plate_nm: Option<f64>,
        aperture: f64,
        size_px: usize,
        exposure: Option<f64>,
        camera: Option<PyCamera>,
        bits: u8,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_figure(aperture, size_px, exposure, bits)?;
        let o = self.section.options;
        if column >= o.width_px || row >= o.height_px {
            return Err(wrong("the pixel is outside the section"));
        }
        let Some(crystal) = self.section.crystal_at(column, row) else {
            return Err(wrong("no transparent crystal at this pixel"));
        };
        let set = &self.section.block.set;
        let analyzer = Analyzer::Crossed { offset_deg: 0.0 };
        let scope = Microscope::new(analyzer, plate_nm, set.light.lamp.illuminant());
        let exposure = exposure.unwrap_or(set.exposure.xpl);
        let colors = py.detach(|| {
            let thickness_um = crystal.thickness_um;
            let (optics, axes) = (&crystal.optics, &crystal.axes);
            let light =
                scope.figure(optics, axes, thickness_um, stage_deg, aperture, size_px, exposure);
            seen(set, camera, &light, size_px)
        });
        levels(py, &colors, size_px, bits)
    }

    /// The transparent crystal at a pixel, as a dict; None in pores, glass, opaque minerals and masses of tiny crystals.
    ///
    /// composition: molar fraction of a solid solution, None when it is fixed. thickness_um: of this crystal, under the
    /// pixel. indices: refractive indices X, Y and Z, for sodium light. optic_class: isotropic, uniaxial or
    /// biaxial. optic_sign: positive or negative, None when isotropic. two_v_deg: acute angle between the
    /// optic axes, None unless biaxial. optic_axes_deg: none, one or two pairs, direction of the lower end from
    /// x towards y, 0 to 360, and dip under the plane of the slide, 0 to 90.
    fn crystal<'py>(
        &self,
        py: Python<'py>,
        column: usize,
        row: usize,
    ) -> PyResult<Option<Bound<'py, PyDict>>> {
        let o = self.section.options;
        if column >= o.width_px || row >= o.height_px {
            return Err(wrong("the pixel is outside the section"));
        }
        let Some(crystal) = self.section.crystal_at(column, row) else { return Ok(None) };
        let (optic, lower) = crystal.optic_axes();
        let class = ["isotropic", "uniaxial", "biaxial"][lower.len()];
        let sign = if optic.positive { "positive" } else { "negative" };
        let out = PyDict::new(py);
        out.set_item("composition", crystal.composition)?;
        out.set_item("thickness_um", crystal.thickness_um)?;
        out.set_item("indices", crystal.optics.principal_indices(589.3).to_vec())?;
        out.set_item("optic_class", class)?;
        out.set_item("optic_sign", (!lower.is_empty()).then_some(sign))?;
        out.set_item("two_v_deg", (lower.len() == 2).then_some(optic.two_v_deg))?;
        out.set_item("optic_axes_deg", lower.iter().map(|v| v.to_vec()).collect::<Vec<_>>())?;
        Ok(Some(out))
    }

    /// Side of a pixel, in micrometres of rock.
    #[getter]
    fn pixel_um(&self) -> f64 {
        self.section.options.pixel_um
    }

    /// Thickness of the slide, in micrometres.
    #[getter]
    fn thickness_um(&self) -> f64 {
        self.section.options.thickness_um
    }

    /// Number that chose this section among all those of the same rock.
    #[getter]
    fn seed(&self) -> u64 {
        self.section.options.seed
    }

    /// The recipe it was cut from.
    #[getter]
    fn rock(&self) -> PyRock {
        self.rock.clone()
    }

    fn __repr__(&self) -> String {
        let o = self.section.options;
        format!(
            "ThinSection('{}', {} x {} pixels of {} um, {} um thick, seed={})",
            self.rock.rock.name, o.width_px, o.height_px, o.pixel_um, o.thickness_um, o.seed
        )
    }

    /// Exact grain number of each pixel, 0 in pores and bubbles, (height, width) uint32.
    fn grain_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u32>>> {
        let map = py.detach(|| self.section.grain_map());
        PyArray1::from_vec(py, map)
            .reshape([self.section.options.height_px, self.section.options.width_px])
    }

    /// Like `grain_map`, with each fragment of rock counted as a single particle.
    fn particle_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u32>>> {
        let map = py.detach(|| self.section.particle_map());
        PyArray1::from_vec(py, map)
            .reshape([self.section.options.height_px, self.section.options.width_px])
    }

    /// Index in `minerals` of each pixel, (height, width) uint8.
    fn mineral_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u8>>> {
        let names = self.minerals();
        let index: Vec<u8> = self
            .section
            .block
            .materials
            .iter()
            .map(|m| names.iter().position(|n| *n == m.phase.mineral).unwrap_or(0) as u8)
            .collect();
        let map: Vec<u8> =
            py.detach(|| self.section.mineral_map().iter().map(|&m| index[m as usize]).collect());
        PyArray1::from_vec(py, map)
            .reshape([self.section.options.height_px, self.section.options.width_px])
    }

    /// Thickness of the slide in micrometres, resin included, (height, width) float32.
    fn thickness_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.thickness_map())
    }

    /// Difference between the two indices of the crystal as it is cut, at 589 nm. NaN when opaque.
    fn birefringence_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.birefringence_map())
    }

    /// Path difference in nanometres gained in the grain at 589 nm, its twins added up. NaN when
    /// opaque.
    fn retardation_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.retardation_map())
    }

    /// Stage angle, 0 to 90 degrees, at which the crystal goes dark between crossed polars. NaN when
    /// it is dark at every angle.
    fn extinction_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.extinction_map())
    }

    /// Orientation of the crystals, (height, width, 3) float32: Euler angles in degrees that take the
    /// crystal (x along a*, y along b, z along c) to the map (x right, y down, z along the light),
    /// `Rz(first) * Rx(second) * Rz(third)`. Each twin has its own. NaN in resin and glass.
    fn orientation_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray3<f32>>> {
        let map = py.detach(|| self.section.orientation_map().into_flattened());
        let o = self.section.options;
        PyArray1::from_vec(py, map).reshape([o.height_px, o.width_px, 3])
    }

    /// The same orientations as quaternions, (height, width, 4) float32: w, x, y, z, of length 1 with w zero or more. They take
    /// the crystal to the map, as in MTEX; some programs want the opposite turn, which changes the sign of x, y and z.
    /// y is down, as in the image; `raylith.flip_y` gives them with y up, for MTEX.
    fn quaternion_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray3<f32>>> {
        let map = py.detach(|| self.section.quaternion_map().into_flattened());
        let o = self.section.options;
        PyArray1::from_vec(py, map).reshape([o.height_px, o.width_px, 4])
    }

    /// Pixels that touch another grain, on both sides of each contact, (height, width) bool.
    fn boundary_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<bool>>> {
        self.map(py, |s| s.boundary_map())
    }

    /// Distance in micrometres to the nearest contact between grains, (height, width) float32.
    /// Infinite when there is none; the edge of the image is not a contact.
    fn distance_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.distance_map())
    }

    /// Twins, (height, width) uint8: 0 the crystal itself, 1 and 2 its two families of twins, 3 both at once.
    /// Plagioclase: 1 albite and pericline, 2 Carlsbad. Staurolite: the second crystal of a cross, 1 at 60 degrees, 2 at 90.
    /// Always 0 in minerals without twins.
    fn twin_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u8>>> {
        self.map(py, |s| s.twin_map())
    }

    /// Other minerals grown inside the grains, (height, width) uint8: 0 none, 1 lamellae that separated on
    /// cooling (perthite, augite in orthopyroxene), 2 quartz of myrmekite, 3 replaced by the mineral of
    /// `mineral_map`, 4 small flakes of white mica in altered feldspar, 5 small crystals of `phases.inclusions`.
    fn intergrowth_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u8>>> {
        self.map(py, |s| s.intergrowth_map())
    }

    /// Composition of solid solutions with its zoning, (height, width) float32: molar fraction as in a
    /// recipe, 0.35 for An35 or 0.9 for Fo90. NaN in the other minerals, in lamellae and in myrmekite.
    fn composition_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.composition_map())
    }

    /// Cleavages, (height, width) float32: optical density that they add in green light, 0 without any. A
    /// mask is `cleavage_map() > 0.05`; fainter lines hardly show.
    fn cleavage_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.cleavage_map())
    }

    /// Fractures of the crystals and of the rock, (height, width) float32, as in `cleavage_map`.
    /// Crushed contacts are among them, contacts opened between two grains are not.
    fn crack_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.crack_map())
    }

    /// The part of `crack_map` that comes from crushed contacts (`damage.crushed_contacts`).
    fn crushed_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.crushed_map())
    }

    /// Bubbles, fine flat inclusions and strings of magnetite, (height, width) float32, as in
    /// `cleavage_map`. Crystals included in larger ones are grains, in `grain_map`.
    fn inclusion_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.inclusion_map())
    }

    /// Clouds in altered crystals and brown stains, (height, width) float32, as in `cleavage_map`. New
    /// minerals are in `intergrowth_map`. Stains on the contacts themselves are left out.
    fn alteration_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.alteration_map())
    }

    /// Share of the matter behind each pixel that belongs to its grain in `grain_map`, 0 to 1, (height,
    /// width) float32. Where it is low, no single answer is right: a contact crosses the pixel, or
    /// slopes under it. Finer with a larger `supersample`.
    fn purity_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.purity_map())
    }

    /// Pixels where a grain ends, (height, width) bool: `boundary_map` one pixel wide, on the left of
    /// or above each contact.
    fn outline_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<bool>>> {
        self.map(py, |s| s.outline_map())
    }

    /// Direction of the slow vibration of the crystals, 0 to 180 degrees from x towards y, (height,
    /// width) float32. NaN where there is none.
    fn slow_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.slow_map())
    }

    /// Where the optic axis points in uniaxial crystals, and the acute bisectrix in biaxial ones, (height, width, 2)
    /// float32: direction of the end that goes down, 0 to 360 degrees from x (right) towards y (down), then dip under
    /// the plane of the slide, 0 to 90. NaN in resin, glass, opaque and isotropic crystals.
    fn optic_axis_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray3<f32>>> {
        let map = py.detach(|| self.section.optic_axis_map().into_flattened());
        let o = self.section.options;
        PyArray1::from_vec(py, map).reshape([o.height_px, o.width_px, 2])
    }

    /// Angle between the crystals on both sides of each contact between two grains of one mineral, (height, width)
    /// float32: degrees, the smallest that symmetry allows, on the pixels of `boundary_map`; NaN elsewhere. Twins are
    /// left aside. `raylith.measure.misorientation` sums it up.
    fn misorientation_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        self.map(py, |s| s.misorientation_map())
    }

    /// Number of the crack of each pixel, (height, width) uint32: from 1, 0 where `structure_map` shows none. Crushed
    /// contacts are left out: see `crushed_map`. Where cracks meet, each goes on along the straightest way
    /// (`measure.crack_turn_deg`); with `networks`, all those that touch are one. `raylith.measure.cracks` sums them up.
    #[pyo3(signature = (networks = false))]
    fn fracture_map<'py>(
        &self,
        py: Python<'py>,
        networks: bool,
    ) -> PyResult<Bound<'py, PyArray2<u32>>> {
        self.map(py, |s| s.fracture_map(networks))
    }

    /// Whether each of these grains belongs to the mosaic of the rock: matrix, cement or filling.
    fn _mosaic(&self, grains: Vec<u32>) -> Vec<bool> {
        let one = |&n: &u32| n > 0 && self.section.is_mosaic(n - 1);
        grains.iter().map(one).collect()
    }

    fn _fractures<'py>(&self, py: Python<'py>) -> PyResult<(Bound<'py, PyArray2<u32>>, Vec<f64>)> {
        let map = py.detach(|| self.section.fracture_map(false));
        let lengths = py.detach(|| self.section.fracture_lengths(&map));
        Ok((self.map(py, |_| map)?, lengths))
    }

    #[allow(clippy::type_complexity)]
    fn _misorientations(
        &self,
        py: Python<'_>,
        mineral: &str,
        most: usize,
    ) -> Option<(Vec<[f64; 2]>, Vec<f64>)> {
        py.detach(|| self.section.misorientations(mineral, most))
    }

    /// What the rock is made of, (height, width) uint8: 0 pores and bubbles, 1 grains, 2 matrix or
    /// cement, 3 cracks. The matrix is the mosaic of the recipes that say `matrix: true`; cracks are
    /// fractures, not cleavages.
    fn structure_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u8>>> {
        self.map(py, |s| s.structure_map())
    }

    /// Measurements of every grain, as a dict of arrays of equal length, ready for a data frame. Pores
    /// are left out; a grain eaten by another mineral gives two rows. With `particles`, each fragment
    /// of rock is one grain.
    ///
    /// grain: number in `grain_map` or `particle_map`. mineral: name. matrix: belongs to the matrix.
    /// area_px, area_um2, diameter_um (disc of the same area), perimeter_um, x_um, y_um (centre),
    /// aspect (length over width), direction_deg (of the length, from x towards y), circularity
    /// (4 pi area / perimeter^2, 1 for a disc), solidity (area over that of the convex hull),
    /// neighbors (grains that it touches), cut (touches the edge of the image). phi1_deg, phi_deg,
    /// phi2_deg (mean orientation of its crystal, Euler angles as in `orientation_map`; NaN for a mineral
    /// that has replaced another and for glass). left_px, top_px, right_px, bottom_px: first and last column
    /// and row that it holds.
    #[pyo3(signature = (particles=false))]
    fn grains<'py>(&self, py: Python<'py>, particles: bool) -> PyResult<Bound<'py, PyDict>> {
        columns(py, py.detach(|| self.section.grains(particles)))
    }

    /// Number of the pore of each pixel, (height, width) uint32: from 1, 0 in the grains. Bubbles count as
    /// pores; pixels that touch by a side belong to the same one.
    fn pore_map<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<u32>>> {
        self.map(py, |s| s.pore_map())
    }

    /// Measurements of every pore, as in `grains`, by number in `pore_map`. `raylith.measure.pores` sums
    /// them up.
    fn pores<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let out = columns(py, py.detach(|| self.section.pores()))?;
        out.set_item("pore", out.get_item("grain")?)?;
        for name in ["grain", "mineral", "matrix", "neighbors", "phi1_deg", "phi_deg", "phi2_deg"] {
            out.del_item(name)?;
        }
        Ok(out)
    }

    /// Summary of the section. Shares are parts of its area.
    ///
    /// minerals: one entry each, the most abundant first, pores included; their shares add up to 1.
    /// all: the same for all minerals together. An entry holds `share`, the number of `grains` outside
    /// the matrix, how many are `whole` (not cut by the edge), and for the whole ones `diameter_um`
    /// (mean, std, d10, d50, d90 by number, area_d10, area_d50, area_d90 by area, sorting of Folk and
    /// Ward in phi) and `fabric` (main direction_deg, strength from 0 to 1, number of long grains).
    /// Both are None without grains.
    /// layering tells how the edges line up (ASTM E1268): direction_deg, anisotropy (1 without layers),
    /// orientation (0 to 1), spacing_um between two layers of the mineral; for `all`, thickness of the
    /// grains across the layers.
    /// lattice tells how the crystals of a mineral are turned (None for `all`): grains, j_index (1 when random, far above or below with few grains), m_index (0 when random),
    /// misorientation (mean angle between `neighbors_deg` of the mineral and between all `pairs_deg`), and for each
    /// of the axes a, b, c that symmetry does not repeat: eigenvalues, point, girdle, random (shares of
    /// Vollmer), direction_deg and plunge_deg where they gather, pole_direction_deg and pole_plunge_deg where they
    /// are the fewest. Directions go from x towards y, 0 to 360, for the end that goes down.
    /// fractures: cracks as lines, None without cracks: length_mm_per_mm2, width_um, direction_deg,
    /// strength (0 to 1) and rose, share of the length by steps of 10 degrees.
    /// pores, matrix, cracks: shares in `structure_map`. neighbors: mean number for the whole grains.
    /// contacts_mm_per_mm2: length of the contacts, pores included, per area. contacts_um: length of
    /// the contacts between each pair of minerals.
    ///
    /// Sizes are those of the section, as a petrographer measures them: a cut seldom passes through
    /// the middle of a grain, so they are smaller than the grains themselves.
    #[pyo3(signature = (particles=false))]
    fn stats<'py>(&self, py: Python<'py>, particles: bool) -> PyResult<Bound<'py, PyAny>> {
        let stats = py.detach(|| self.section.stats(particles));
        let text = serde_json::to_string(&stats).map_err(|e| wrong(e.to_string()))?;
        let out = py.import("json")?.call_method1("loads", (text,))?;
        // Pairs keep the order.
        out.set_item("minerals", py.get_type::<PyDict>().call1((out.get_item("minerals")?,))?)?;
        Ok(out)
    }

    /// Pole figure: density of an axis of the crystals of a mineral in every direction, in multiples of a random
    /// fabric. (size_px, size_px) float32, NaN outside the disc.
    ///
    /// The disc is an equal-area projection, with the directions of the image; the light path is at the
    /// centre. `lower` shows the ends of the axes that go down, as geologists do; otherwise those that go up.
    /// `axis` is a direction of the crystal, written as in a recipe: "a", "c*", [x, y, z]...
    /// Each grain outside the matrix counts once, or by its area with
    /// `by="area"`. `halfwidth_deg` smooths it, `measure.texture_halfwidth_deg` by default.
    #[pyo3(signature = (mineral, axis=None, *, size_px=201, by="grain", halfwidth_deg=None, lower=true),
           text_signature = "($self, mineral, axis='c', *, size_px=201, by='grain', halfwidth_deg=None, \
                             lower=True)")]
    #[allow(clippy::too_many_arguments)]
    fn pole_figure<'py>(
        &self,
        py: Python<'py>,
        mineral: &str,
        axis: Option<&Bound<'py, PyAny>>,
        size_px: usize,
        by: &str,
        halfwidth_deg: Option<f64>,
        lower: bool,
    ) -> PyResult<Bound<'py, PyArray2<f32>>> {
        let axis: Direction = match axis {
            Some(axis) => yaml_serde::from_value(from_python(axis)?)
                .map_err(|e| wrong(format!("axis: {e}")))?,
            None => Direction::C,
        };
        if matches!(axis, Direction::Vector(v) if !v.iter().any(|x| *x != 0.0) || !v.iter().all(|x| x.is_finite()))
        {
            return Err(wrong("axis: [0, 0, 0] is not a direction"));
        }
        let mut of_mineral =
            self.section.block.materials.iter().filter(|m| m.phase.mineral == mineral);
        if of_mineral.any(|m| !m.crystal.direction(axis).iter().all(|x| x.is_finite())) {
            return Err(wrong(format!(
                "axis: [0, 0, 0] is no plane and no row, and '{mineral}' needs a cell in the catalogue for the others"
            )));
        }
        if !(1..=8192).contains(&size_px) {
            return Err(wrong("size_px must be between 1 and 8192"));
        }
        if by != "grain" && by != "area" {
            return Err(wrong("by must be 'grain' or 'area'"));
        }
        let halfwidth =
            halfwidth_deg.unwrap_or(self.section.block.set.measure.texture_halfwidth_deg);
        if !(2.0..=60.0).contains(&halfwidth) {
            return Err(wrong("halfwidth_deg must be between 2 and 60"));
        }
        let figure = py.detach(|| {
            self.section.pole_figure(mineral, axis, by == "area", halfwidth, size_px, lower)
        });
        let Some(figure) = figure else {
            return Err(wrong(format!("no crystal of '{mineral}' in this section")));
        };
        PyArray1::from_vec(py, figure).reshape([size_px, size_px])
    }

    /// Real size of every grain visible in the section, which no microscope can give: the rock is known
    /// above and below the slide. One array per column, one row per grain, by number in `grain_map`, or
    /// in `particle_map` with `particles`.
    ///
    /// grain, mineral (before alteration), matrix, volume_um3, diameter_um (ball of the same volume),
    /// length_um, breadth_um, thickness_um (axes of the ellipsoid that spreads the same way),
    /// seen_diameter_um (disc of the same area as its cut), in_slide (share of its volume that the
    /// slide holds), per_mm3 (grains of the rock that this one stands for, in each cubic millimetre: large
    /// ones are met more often, so they stand for fewer). NaN for the matrix, for the grains inside a fragment, and for veins, whose end is
    /// unknown.
    #[pyo3(signature = (particles=false))]
    fn true_grains<'py>(&self, py: Python<'py>, particles: bool) -> PyResult<Bound<'py, PyDict>> {
        let g = py.detach(|| self.section.true_grains(particles)).map_err(invalid_rock)?;
        let out = PyDict::new(py);
        out.set_item("grain", PyArray1::from_vec(py, g.grain))?;
        out.set_item("mineral", py.import("numpy")?.call_method1("array", (g.mineral, "U"))?)?;
        out.set_item("matrix", PyArray1::from_vec(py, g.matrix))?;
        for (name, values) in [
            ("volume_um3", g.volume_um3),
            ("diameter_um", g.diameter_um),
            ("length_um", g.length_um),
            ("breadth_um", g.breadth_um),
            ("thickness_um", g.thickness_um),
            ("seen_diameter_um", g.seen_diameter_um),
            ("in_slide", g.in_slide),
            ("per_mm3", g.per_mm3),
        ] {
            out.set_item(name, PyArray1::from_vec(py, values))?;
        }
        Ok(out)
    }

    /// Real sizes and shares beside those that the section shows, to test the corrections from two to
    /// three dimensions.
    ///
    /// minerals: one entry each, the most abundant first. `share` holds what the area shows (`seen`),
    /// the volume in the `slide`, and what the `recipe` asks before alteration, that of the fragments of rock included. `diameter_um` holds
    /// mean diameters: of the cuts (`seen`) and of the same grains in reality (`met`), without those that
    /// the edge of the image cuts; then that of all the grains of the `rock`, which holds more small ones
    /// than a slide meets. It is None without grains outside the matrix. all_diameter_um: the same for all
    /// minerals together.
    #[pyo3(signature = (particles=false))]
    fn true_stats<'py>(&self, py: Python<'py>, particles: bool) -> PyResult<Bound<'py, PyAny>> {
        let stats = py.detach(|| self.section.true_stats(particles)).map_err(invalid_rock)?;
        let text = serde_json::to_string(&stats).map_err(|e| wrong(e.to_string()))?;
        let out = py.import("json")?.call_method1("loads", (text,))?;
        out.set_item("minerals", py.get_type::<PyDict>().call1((out.get_item("minerals")?,))?)?;
        Ok(out)
    }

    /// Surfaces of the grains in three dimensions: one whole `grain`, by its number in `grain_map` or `particle_map`,
    /// or without it a block of the rock around the slide, `depth_um` deep (half the shortest side of
    /// the section by default). `points` are counted along the longest side: more shows finer details.
    ///
    /// points: (n, 3) micrometres; x and y as in the image, z upwards, the slide between 0 and its
    /// thickness. quads: (m, 4) ranks of points. sides: (m, 2) labels of the grains on both sides, 0
    /// for void. grain, mineral: number and mineral of the labels from 1. Numbers above `known` are
    /// grains that the slide misses. A fragment of rock shows the grains that it holds, or is one grain with
    /// `particles`.
    ///
    /// With `cubes`, the inside too: (layers, rows, columns) of labels in small cubes, that many along the longest side,
    /// from the bottom of the block to its top. Some grains show there only, too small for the surfaces.
    #[pyo3(signature = (grain=None, *, depth_um=None, points=128, particles=false, cubes=0))]
    fn solid<'py>(
        &self,
        py: Python<'py>,
        grain: Option<u32>,
        depth_um: Option<f64>,
        points: usize,
        particles: bool,
        cubes: usize,
    ) -> PyResult<Bound<'py, PyDict>> {
        if cubes > 512 {
            return Err(wrong(format!("cubes must be between 0 and 512, got {cubes}")));
        }
        if !(8..=512).contains(&points) {
            return Err(wrong(format!("points must be between 8 and 512, got {points}")));
        }
        let o = self.section.options;
        let depth = depth_um.unwrap_or(0.5 * o.width_px.min(o.height_px) as f64 * o.pixel_um);
        if !(depth.is_finite() && depth > 0.0) {
            return Err(wrong(format!("depth_um must be positive, got {depth}")));
        }
        let solid = py
            .detach(|| match grain {
                Some(number) => self.section.solid_grain(number, points),
                None => self.section.solid_block(depth, points, particles, cubes),
            })
            .map_err(invalid_rock)?;
        let out = PyDict::new(py);
        let s = solid.surface;
        let count = s.points.len();
        let flat = s.points.into_iter().flatten().collect();
        out.set_item("points", PyArray1::from_vec(py, flat).reshape([count, 3])?)?;
        let count = s.quads.len();
        let flat = s.quads.into_iter().flatten().collect();
        out.set_item("quads", PyArray1::from_vec(py, flat).reshape([count, 4])?)?;
        let flat = s.sides.into_iter().flatten().collect();
        out.set_item("sides", PyArray1::from_vec(py, flat).reshape([count, 2])?)?;
        out.set_item("grain", PyArray1::from_vec(py, solid.grains))?;
        let names = py.import("numpy")?.call_method1("array", (solid.minerals, "U"))?;
        out.set_item("mineral", names)?;
        out.set_item("known", solid.known)?;
        if cubes > 0 && grain.is_none() {
            let [x, y, z] = solid.cubes_size;
            out.set_item("cubes", PyArray1::from_vec(py, solid.cubes).reshape([z, y, x])?)?;
        }
        Ok(out)
    }

    /// The rock around the slide in small cubes, as a scanner gives it, with the slide in the middle.
    ///
    /// `depth_um`: height of the block, half the shortest side of the section by default. `step_um`: side of a
    /// cube, 1/200 of the longest side by default. With `particles`, a fragment of rock keeps one number.
    /// More than `most_cubes` is refused, to spare the memory: a cube takes 5 bytes.
    ///
    /// mineral: (layers, rows, columns) uint8, index in `minerals`, before alteration; 255 where nothing is.
    /// grain: same shape, uint32, numbers of `grain_map`, 0 for a hole. The first layer is the top one, and each
    /// is seen as the image is. step_um: side of a cube. top_um: height of the top above the bottom of the
    /// slide.
    #[pyo3(signature = (*, depth_um=None, step_um=None, particles=false, most_cubes=500_000_000))]
    fn volume<'py>(
        &self,
        py: Python<'py>,
        depth_um: Option<f64>,
        step_um: Option<f64>,
        particles: bool,
        most_cubes: usize,
    ) -> PyResult<Bound<'py, PyDict>> {
        let o = self.section.options;
        let sides = [o.width_px, o.height_px].map(|n| n as f64 * o.pixel_um);
        let depth = depth_um.unwrap_or(0.5 * sides[0].min(sides[1]));
        let step = step_um.unwrap_or(sides[0].max(sides[1]) / 200.0);
        for (name, value) in [("depth_um", depth), ("step_um", step)] {
            if !(value.is_finite() && value > 0.0) {
                return Err(wrong(format!("{name} must be positive, got {value}")));
            }
        }
        let names = self.minerals();
        let volume = py
            .detach(|| self.section.volume(depth, step, particles, most_cubes))
            .map_err(invalid_rock)?;
        let mut index = [raylith_core::NO_MATTER; 256];
        for (m, material) in self.section.block.materials.iter().enumerate().take(255) {
            if let Some(at) = names.iter().position(|n| *n == material.phase.mineral) {
                index[m] = at as u8;
            }
        }
        let shape = [volume.size[2], volume.size[1], volume.size[0]];
        let mineral = volume.material.into_iter().map(|m| index[usize::from(m)]).collect();
        let out = PyDict::new(py);
        out.set_item("mineral", PyArray1::from_vec(py, mineral).reshape(shape)?)?;
        out.set_item("grain", PyArray1::from_vec(py, volume.grain).reshape(shape)?)?;
        out.set_item("minerals", names)?;
        out.set_item("step_um", step)?;
        out.set_item("top_um", volume.top_um)?;
        Ok(out)
    }

    /// The same rock cut in another direction, as a geologist cuts one sample three times. The grains are those of this
    /// slide, and those that grew around it, under the same numbers.
    ///
    /// directions: "front" and "side", the faces of the block that this slide is the top of; or (tilt, toward) in degrees:
    /// how far the new slide leans from this one, and where to, from x towards y. "front" is (90, 90), "side" is
    /// (90, 0). A list gives one slide for each. through_um: a point the slide passes through: x and y from the
    /// corner of the image, and height above the middle of this slide; by default the middle. A list of points gives a
    /// slide for each: with one direction for all, or as many. depth_um: how deep the
    /// block is, half above and half below; by default the height of the image. Two calls with the same depth cut the
    /// same block. width, height: of the image, in pixels; by default the largest that stays in the block.
    #[pyo3(signature = (directions=None, *, through_um=None, depth_um=None, width=None, height=None),
           text_signature = "($self, directions='front', *, through_um=None, depth_um=None, width=None, height=None)")]
    fn across<'py>(
        &self,
        py: Python<'py>,
        directions: Option<&Bound<'py, PyAny>>,
        through_um: Option<&Bound<'py, PyAny>>,
        depth_um: Option<f64>,
        width: Option<usize>,
        height: Option<usize>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let o = self.section.options;
        let sides = [o.width_px, o.height_px].map(|n| n as f64 * o.pixel_um);
        let depth = depth_um.unwrap_or(sides[1]);
        if !(depth.is_finite() && depth > 0.0) {
            return Err(wrong(format!("depth_um must be positive, got {depth}")));
        }
        let middle = [0.5 * sides[0], 0.5 * sides[1], 0.0];
        let one = through_um.and_then(|t| t.extract::<[f64; 3]>().ok());
        let points = match (one, through_um) {
            (Some(point), _) => vec![point],
            (None, None) => vec![middle],
            (None, Some(list)) => list.extract::<Vec<[f64; 3]>>().unwrap_or_default(),
        };
        if points.is_empty() || points.iter().flatten().any(|v| !v.is_finite()) {
            return Err(wrong("through_um must hold three lengths, or a list of such points"));
        }
        let several = through_um.is_some() && one.is_none();
        if width == Some(0) || height == Some(0) {
            return Err(wrong("width and height must be at least 1"));
        }
        // A list of names or of pairs, or one of them alone.
        let many = directions.filter(|d| d.cast::<PyList>().is_ok() && way(d).is_err());
        let ways = match (many, directions) {
            (Some(many), _) => {
                many.try_iter()?.map(|one| way(&one?)).collect::<PyResult<Vec<_>>>()?
            }
            (None, Some(one)) => vec![way(one)?],
            (None, None) => vec![[0.5 * std::f64::consts::PI; 2]],
        };
        if ways.is_empty() {
            return Err(wrong("directions must hold at least one"));
        }
        if several && many.is_some() && ways.len() != points.len() {
            return Err(wrong("directions and through_um must be as many"));
        }
        let planes = (0..ways.len().max(points.len()))
            .map(|k| {
                let ([tilt, toward], through) = (ways[k % ways.len()], points[k % points.len()]);
                let mut plane = Plane::new(tilt, toward, through, [0.0; 2]);
                let widest = plane.widest(middle, [sides[0], sides[1], depth]);
                let whole = |v: f64| (v / o.pixel_um + 1e-6).floor();
                let size = [width, height];
                plane.size = std::array::from_fn(|k| {
                    size[k].map_or(whole(widest[k]), |n| n as f64) * o.pixel_um
                });
                if plane.size.iter().any(|v| *v < o.pixel_um) {
                    return Err(wrong(
                        "through_um is out of the block: raise depth_um, or move it",
                    ));
                }
                Ok(plane)
            })
            .collect::<PyResult<Vec<_>>>()?;
        let sections = py
            .detach(|| {
                let rock = &self.rock.rock;
                self.section.across(rock, &planes, depth, o.pixel_um, o.supersample)
            })
            .map_err(invalid_rock)?;
        let mut out: Vec<PyThinSection> = sections
            .into_iter()
            .map(|section| PyThinSection { section, rock: self.rock.clone() })
            .collect();
        if many.is_none() && !several {
            return Ok(Bound::new(py, out.remove(0))?.into_any());
        }
        Ok(out.into_pyobject(py)?.into_any())
    }

    /// Pores of the rock around the slide, see `raylith.measure.pores`.
    fn _pore_network<'py>(
        &self,
        py: Python<'py>,
        depth_um: f64,
        points: usize,
    ) -> PyResult<Bound<'py, PyDict>> {
        if !(8..=512).contains(&points) {
            return Err(wrong(format!("points must be between 8 and 512, got {points}")));
        }
        if !(depth_um.is_finite() && depth_um > 0.0) {
            return Err(wrong(format!("depth_um must be positive, got {depth_um}")));
        }
        let found =
            py.detach(|| self.section.pore_network(depth_um, points)).map_err(invalid_rock)?;
        let out = PyDict::new(py);
        out.set_item("share", found.share)?;
        out.set_item("pores", found.pores)?;
        out.set_item("largest", found.largest)?;
        for (name, part) in
            ["crossing_x", "crossing_y", "crossing_z"].into_iter().zip(found.crossing)
        {
            out.set_item(name, part)?;
        }
        out.set_item("seen", found.seen)?;
        out.set_item("seen_joined", found.seen_joined)?;
        out.set_item("step_um", found.step_um)?;
        Ok(out)
    }

    /// Checks that the grains fill the slide exactly along every ray. Gives the number of samples with
    /// `holes` or `overlaps`, of `broken_layers`, all three 0 in a sound section, and the number of
    /// `single_pixel_grains`, real but too small to learn from.
    fn check<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let faults = py.detach(|| self.section.check());
        let out = PyDict::new(py);
        out.set_item("holes", faults.holes)?;
        out.set_item("overlaps", faults.overlaps)?;
        out.set_item("broken_layers", faults.broken_layers)?;
        out.set_item("single_pixel_grains", faults.single_pixel_grains)?;
        Ok(out)
    }

    /// Mineral names, in the order of the recipe and without repetition.
    #[getter]
    fn minerals(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for m in &self.section.block.materials {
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

/// Names of the minerals of the catalogue.
#[pyfunction]
fn minerals() -> Vec<&'static str> {
    Catalog::shared().names().collect()
}

/// Published orientations of crystals that a recipe can name.
#[pyfunction]
fn fabrics(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    let all: Value = yaml_serde::from_str(FABRICS).map_err(|e| wrong(e.to_string()))?;
    to_python(py, &all)
}

/// Settings of the engine: name, value, limits and meaning of each, by group.
#[pyfunction]
fn settings(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    let all: Value = yaml_serde::from_str(DEFAULTS).map_err(|e| wrong(e.to_string()))?;
    to_python(py, &all)
}

/// Rows of three Euler angles to rows of w, x, y, z.
#[pyfunction]
fn _quaternions<'py>(
    py: Python<'py>,
    euler_deg: PyReadonlyArray2<'py, f64>,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let rows: Vec<[f64; 4]> = euler_deg
        .as_array()
        .rows()
        .into_iter()
        .map(|r| Orientation::from_euler_deg(r[0], r[1], r[2]).quaternion())
        .collect();
    PyArray1::from_vec(py, rows.into_flattened()).reshape([euler_deg.as_array().nrows(), 4])
}

/// Rows of w, x, y, z to rows of three Euler angles.
#[pyfunction]
fn _eulers<'py>(
    py: Python<'py>,
    quaternions: PyReadonlyArray2<'py, f64>,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let rows: Vec<[f64; 3]> = quaternions
        .as_array()
        .rows()
        .into_iter()
        .map(|r| Orientation::from_quaternion([r[0], r[1], r[2], r[3]]).euler_deg())
        .collect();
    PyArray1::from_vec(py, rows.into_flattened()).reshape([quaternions.as_array().nrows(), 3])
}

/// Limits the processor cores used. Call it before the first calculation.
#[pyfunction]
fn set_threads(count: usize) -> PyResult<()> {
    if count == 0 {
        return Err(wrong("count must be at least 1"));
    }
    rayon::ThreadPoolBuilder::new().num_threads(count).build_global().map_err(|_| {
        PyRuntimeError::new_err("set_threads must be called before the first calculation")
    })
}

/// YAML or JSON text to Python values.
#[pyfunction]
fn _parse<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyAny>> {
    let value: Value =
        yaml_serde::from_str(text).map_err(|e| refused(&Problem::unreadable(&e).into()))?;
    to_python(py, &value)
}

/// The error for a list of mistakes, each with the names of `Problem`.
#[pyfunction]
fn _refusal(problems: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let py = problems.py();
    let mut found = Problems::default();
    for p in problems.try_iter()? {
        let p = p?;
        found.push(Problem {
            file: p.get_item("file")?.extract()?,
            line: p.get_item("line")?.extract()?,
            place: p.get_item("place")?.extract()?,
            reason: p.get_item("reason")?.extract()?,
            given: None,
            hint: p.get_item("hint")?.extract()?,
        });
    }
    let error = wrong(found.to_string());
    error.value(py).setattr("_problems", problems)?;
    Ok(error.into_value(py).into_any())
}

/// How to write a number given as a text, if it is one.
#[pyfunction]
fn _number_hint(text: &str) -> Option<String> {
    number_hint(&text.into())
}

/// Line of a place such as `views[1].mode` in a text, or of the closest thing around it.
#[pyfunction]
fn _line(text: &str, place: &str) -> Option<usize> {
    line_of(text, place)
}

/// Python values to YAML text.
#[pyfunction]
fn _dump(data: &Bound<'_, PyAny>) -> PyResult<String> {
    yaml_serde::to_string(&from_python(data)?).map_err(|e| wrong(e.to_string()))
}

/// Text of a file shipped with Raylith: "settings", or the name of a rock.
#[pyfunction]
fn _source(name: &str) -> Option<&'static str> {
    if name == "settings" {
        return Some(DEFAULTS);
    }
    RECIPES.iter().find(|r| r.0 == name).map(|r| r.1)
}

/// JSON Schema of a rock recipe.
#[pyfunction]
fn _rock_schema(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    let text = Rock::schema().as_value().to_string();
    py.import("json")?.call_method1("loads", (text,))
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

/// One array per column of a table of grains.
fn columns(py: Python<'_>, g: raylith_core::measure::Grains) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    out.set_item("grain", PyArray1::from_vec(py, g.grain))?;
    out.set_item("mineral", py.import("numpy")?.call_method1("array", (g.mineral, "U"))?)?;
    out.set_item("matrix", PyArray1::from_vec(py, g.matrix))?;
    out.set_item("area_px", PyArray1::from_vec(py, g.area_px))?;
    for (name, values) in [
        ("area_um2", g.area_um2),
        ("diameter_um", g.diameter_um),
        ("perimeter_um", g.perimeter_um),
        ("x_um", g.x_um),
        ("y_um", g.y_um),
        ("aspect", g.aspect),
        ("direction_deg", g.direction_deg),
        ("circularity", g.circularity),
        ("solidity", g.solidity),
        ("phi1_deg", g.phi1_deg),
        ("phi_deg", g.phi_deg),
        ("phi2_deg", g.phi2_deg),
    ] {
        out.set_item(name, PyArray1::from_vec(py, values))?;
    }
    out.set_item("neighbors", PyArray1::from_vec(py, g.neighbors))?;
    out.set_item("cut", PyArray1::from_vec(py, g.cut))?;
    for (k, name) in ["left_px", "top_px", "right_px", "bottom_px"].into_iter().enumerate() {
        let side: Vec<u32> = g.box_px.iter().map(|b| b[k]).collect();
        out.set_item(name, PyArray1::from_vec(py, side))?;
    }
    Ok(out)
}

/// Follows the calculations that a thread starts. For `raylith.progress`.
#[pyclass(name = "_Meter", frozen)]
struct PyMeter(Arc<Meter>);

type ReadStep = (&'static str, f64, u64);
type ReadRunning = (&'static str, f64, u64, u64);

#[pymethods]
impl PyMeter {
    #[new]
    fn new() -> Self {
        Self(Arc::default())
    }

    /// Follows the thread that calls, or no longer.
    fn watch(&self, on: bool) {
        watch(on.then(|| self.0.clone()));
    }

    /// Stops the calculation under way, which raises a `PanicException`.
    fn cancel(&self) {
        self.0.cancel();
    }

    /// Steps finished since the last time (name, seconds, count), and the one under way (name, seconds, done, total).
    fn read(&self) -> (Vec<ReadStep>, Option<ReadRunning>) {
        let (finished, running) = self.0.read();
        (
            finished.into_iter().map(|f| (f.name, f.seconds, f.count)).collect(),
            running.map(|r| (r.name, r.seconds, r.done, r.total)),
        )
    }
}

#[pymodule]
fn _raylith(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<PyCatalog>()?;
    m.add_class::<PyRock>()?;
    m.add_class::<PyCamera>()?;
    m.add_class::<PyMeter>()?;
    m.add("RaylithError", m.py().get_type::<RaylithError>())?;
    m.add_function(wrap_pyfunction!(minerals, m)?)?;
    m.add_function(wrap_pyfunction!(settings, m)?)?;
    m.add_function(wrap_pyfunction!(fabrics, m)?)?;
    m.add_function(wrap_pyfunction!(set_threads, m)?)?;
    m.add_function(wrap_pyfunction!(_quaternions, m)?)?;
    m.add_function(wrap_pyfunction!(_eulers, m)?)?;
    m.add_function(wrap_pyfunction!(_parse, m)?)?;
    m.add_function(wrap_pyfunction!(read_file, m)?)?;
    m.add_function(wrap_pyfunction!(_dump, m)?)?;
    m.add_function(wrap_pyfunction!(_refusal, m)?)?;
    m.add_function(wrap_pyfunction!(_line, m)?)?;
    m.add_function(wrap_pyfunction!(check_figure, m)?)?;
    m.add_function(wrap_pyfunction!(_number_hint, m)?)?;
    m.add_function(wrap_pyfunction!(_source, m)?)?;
    m.add_function(wrap_pyfunction!(_rock_schema, m)?)?;
    m.add_class::<PyThinSection>()?;
    m.add_function(wrap_pyfunction!(rocks, m)?)?;
    m.add_function(wrap_pyfunction!(michel_levy, m)?)
}
