//! Mineral catalogue: YAML in, optical models out.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;
use thiserror::Error;
use yaml_serde::{Mapping, Value};

use crate::color::{decode_srgb, encode_srgb, wavelengths, Colorimeter, Illuminant};
use crate::crystal::{Crystal, CrystalEntry};
use crate::lattice::{Laue, System};
use crate::optics::{beta_from_2v, Dispersion, Transparent};
use crate::recipe::PhaseColor;

const DEFAULT: &str = include_str!("../../../catalog/mineral_catalog.yml");

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("invalid catalogue: {0}")]
    Yaml(#[from] yaml_serde::Error),
    #[error("'{0}': {1}")]
    Invalid(String, yaml_serde::Error),
    #[error("unknown mineral '{0}'")]
    UnknownMineral(String),
    #[error("'{0}' is opaque: it has no transmitted-light model")]
    Opaque(String),
    #[error("'{0}' has no reflectance data")]
    NoReflectance(String),
    #[error("'{0}' has a fixed composition")]
    FixedComposition(String),
    #[error("composition {value} of '{mineral}' is outside [{min}, {max}]")]
    Composition { mineral: String, value: f64, min: f64, max: f64 },
    #[error("'{mineral}': {problem}")]
    Entry { mineral: String, problem: &'static str },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum OpticalClass {
    Isotropic,
    Uniaxial,
    Biaxial,
    Opaque,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
struct Indices {
    alpha: Option<f64>,
    gamma: Option<f64>,
    omega: Option<f64>,
    epsilon: Option<f64>,
}

/// How the indices change with the colour of light.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "model", rename_all = "snake_case")]
enum Spread {
    Ghosh {
        omega: [f64; 5],
        epsilon: [f64; 5],
    },
    /// `B` of each index, in square micrometres.
    Cauchy {
        #[serde(default)]
        omega: f64,
        #[serde(default)]
        epsilon: f64,
        #[serde(default)]
        alpha: f64,
        #[serde(default)]
        gamma: f64,
    },
}

#[derive(Clone, Debug, Deserialize)]
struct Node {
    x: f64,
    indices: Indices,
    two_v_z: f64,
}

#[derive(Clone, Debug, Deserialize)]
struct SolidSolution {
    /// What the composition measures, for instance `anorthite_content`.
    parameter: Option<String>,
    default: f64,
    #[serde(default = "full_range")]
    range: [f64; 2],
    nodes: Vec<Node>,
}

fn full_range() -> [f64; 2] {
    [0.0, 1.0]
}

#[derive(Clone, Debug, Deserialize)]
struct PerAxis<T> {
    #[serde(rename = "X")]
    x: T,
    #[serde(rename = "Y")]
    y: T,
    #[serde(rename = "Z")]
    z: T,
}

#[derive(Clone, Debug, Deserialize)]
struct Reflectance {
    wavelength_nm: Vec<f64>,
    #[serde(rename = "R")]
    r: Option<Vec<f64>>,
    #[serde(rename = "R1")]
    r1: Option<Vec<f64>>,
    #[serde(rename = "R2")]
    r2: Option<Vec<f64>>,
}

/// What a mineral can take from the usual one.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Usual {
    #[serde(rename = "crystal")]
    _crystal: CrystalEntry,
}

/// The same mineral with another colour, from another rock.
#[derive(Clone, Debug, Deserialize)]
struct Variety {
    thin_section_color: PerAxis<[f64; 3]>,
    /// When its colours between crossed polars differ too.
    indices: Option<Indices>,
    dispersion: Option<Spread>,
}

#[derive(Clone, Debug, Deserialize)]
struct Entry {
    optical_class: OpticalClass,
    n: Option<f64>,
    #[serde(default)]
    indices: Indices,
    two_v_z: Option<f64>,
    dispersion: Option<Spread>,
    solid_solution: Option<SolidSolution>,
    absorption_per_mm: Option<PerAxis<f64>>,
    thin_section_color: Option<PerAxis<[f64; 3]>>,
    /// Other usual colours, by name.
    #[serde(default)]
    varieties: BTreeMap<String, Variety>,
    reflectance: Option<Reflectance>,
    #[serde(default)]
    crystal: CrystalEntry,
    crystal_system: Option<System>,
    cell: Option<[f64; 6]>,
    /// When it is not the most symmetrical of the system.
    laue_class: Option<Laue>,
}

/// Entry that gives what the others do not say.
const USUAL: &str = "usual";

/// The one shipped with Raylith, for the catalogues that have none.
static SHIPPED_USUAL: LazyLock<Value> = LazyLock::new(|| {
    let file: File = yaml_serde::from_str(DEFAULT).expect("the shipped catalogue is valid");
    file.minerals.get(USUAL).expect("shipped").clone()
});

#[derive(Clone, Debug)]
pub struct Catalog {
    minerals: BTreeMap<String, Entry>,
    /// The same as read, to change some values later.
    source: Mapping,
}

#[derive(Deserialize)]
struct File {
    minerals: Mapping,
}

/// Puts `changes` over `base`, going down into groups.
pub fn overlay(base: &mut Value, changes: &Value) {
    match (base, changes) {
        (Value::Mapping(base), Value::Mapping(changes)) => {
            for (name, value) in changes {
                overlay(base.entry(name.clone()).or_insert(Value::Null), value);
            }
        }
        (base, changes) => *base = changes.clone(),
    }
}

/// Blue, green and red absorption per mm giving an sRGB colour through 30 um.
fn absorption_from_color(srgb: [f64; 3]) -> [f64; 3] {
    let mu = srgb.map(|v| -decode_srgb(v.max(1e-3)).ln() / 0.03);
    [mu[2], mu[1], mu[0]]
}

/// Piecewise-linear interpolation, extended in a straight line past both ends.
pub(crate) fn interpolate(points: &[(f64, f64)], x: f64) -> f64 {
    if points.len() == 1 {
        return points[0].1;
    }
    let i = points.partition_point(|p| p.0 <= x).clamp(1, points.len() - 1);
    let ((x0, y0), (x1, y1)) = (points[i - 1], points[i]);
    y0 + (x - x0) / (x1 - x0) * (y1 - y0)
}

impl Catalog {
    /// The catalogue shipped with Raylith.
    pub fn builtin() -> Self {
        Self::from_yaml(DEFAULT).expect("the shipped catalogue is valid")
    }

    /// The same, read only once.
    pub fn shared() -> &'static Self {
        static SHARED: LazyLock<Catalog> = LazyLock::new(Catalog::builtin);
        &SHARED
    }

    pub fn from_yaml(text: &str) -> Result<Self, CatalogError> {
        let file: File = yaml_serde::from_str(text)?;
        Self::read(file.minerals)
    }

    fn read(source: Mapping) -> Result<Self, CatalogError> {
        let mut minerals = BTreeMap::new();
        let mut usual = SHIPPED_USUAL.clone();
        if let Some(own) = source.get(USUAL) {
            overlay(&mut usual, own);
        }
        for (name, value) in &source {
            let name = name.as_str().unwrap_or_default();
            if name == USUAL {
                yaml_serde::from_value::<Usual>(usual.clone())
                    .map_err(|e| CatalogError::Invalid(name.into(), e))?;
                continue;
            }
            let mut whole = usual.clone();
            overlay(&mut whole, value);
            let entry: Entry =
                yaml_serde::from_value(whole).map_err(|e| CatalogError::Invalid(name.into(), e))?;
            entry.check(name)?;
            minerals.insert(name.to_owned(), entry);
        }
        for (name, entry) in &minerals {
            if entry.crystal.guest().is_some_and(|guest| !minerals.contains_key(guest)) {
                let problem = "crystal.exsolution names an unknown mineral";
                return Err(CatalogError::Entry { mineral: name.clone(), problem });
            }
        }
        Ok(Self { minerals, source })
    }

    /// The same catalogue with entries changed or added: only what differs has to be given.
    pub fn with(&self, changes: &Mapping) -> Result<Self, CatalogError> {
        let mut source = Value::Mapping(self.source.clone());
        overlay(&mut source, &Value::Mapping(changes.clone()));
        let Value::Mapping(source) = source else { unreachable!("a mapping stays one") };
        Self::read(source)
    }

    /// The same, leaving out the entries that cannot be used: each comes with its reason.
    pub fn with_sound(&self, changes: &Mapping) -> (Self, Vec<(String, String)>) {
        let (mut left, mut wrong) = (changes.clone(), Vec::new());
        loop {
            let (name, reason) = match self.with(&left) {
                Ok(catalog) => return (catalog, wrong),
                Err(CatalogError::Invalid(name, e)) => (name, e.to_string()),
                Err(CatalogError::Entry { mineral, problem }) => (mineral, problem.to_owned()),
                Err(e) => (String::new(), e.to_string()),
            };
            // A name that is not among the changes suffers from one of them: `usual`, or a host without its guest.
            let own = left.remove(name.as_str()).is_some();
            if own || wrong.is_empty() {
                wrong.push((name, reason));
            }
            if !own {
                return (self.clone(), wrong);
            }
        }
    }

    /// Everything the catalogue holds about a mineral, as written.
    pub fn source(&self, name: &str) -> Result<&Value, CatalogError> {
        self.source.get(name).ok_or_else(|| CatalogError::UnknownMineral(name.into()))
    }

    /// Faces, cleavages, twins and optical orientation of a mineral.
    pub fn crystal(&self, name: &str) -> Result<Crystal, CatalogError> {
        let entry = self.entry(name)?;
        let usual = entry.crystal_system.map_or(Laue::default(), System::laue);
        let mut crystal = entry.crystal.build(entry.laue_class.unwrap_or(usual));
        crystal.cell = entry.cell;
        Ok(crystal)
    }

    /// Whether the mineral transmits light in a thin section.
    pub fn is_transparent(&self, name: &str) -> Result<bool, CatalogError> {
        Ok(!matches!(self.entry(name)?.optical_class, OpticalClass::Opaque))
    }

    /// Default composition and allowed range of a solid solution.
    pub fn composition_range(&self, name: &str) -> Result<Option<(f64, [f64; 2])>, CatalogError> {
        Ok(self.entry(name)?.solid_solution.as_ref().map(|s| (s.default, s.range)))
    }

    /// What the composition of a solid solution measures.
    pub fn composition_name(&self, name: &str) -> Option<&str> {
        self.minerals.get(name)?.solid_solution.as_ref()?.parameter.as_deref()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.minerals.keys().map(String::as_str)
    }

    fn entry(&self, name: &str) -> Result<&Entry, CatalogError> {
        self.minerals.get(name).ok_or_else(|| CatalogError::UnknownMineral(name.into()))
    }

    /// Names of the other colours of a mineral.
    pub fn varieties(&self, name: &str) -> Vec<&str> {
        self.minerals
            .get(name)
            .map_or(Vec::new(), |e| e.varieties.keys().map(String::as_str).collect())
    }

    /// As [`Catalog::transparent`], with the colour that a recipe asks for.
    pub fn colored(
        &self,
        name: &str,
        composition: Option<f64>,
        color: &PhaseColor,
    ) -> Result<Transparent, CatalogError> {
        let mut mineral = match &color.variety {
            None => self.transparent(name, composition)?,
            Some(asked) => {
                let problem = "has no variety of this name";
                let mut entry = self.entry(name)?.clone();
                let variety = (entry.varieties.remove(asked))
                    .ok_or_else(|| CatalogError::Entry { mineral: name.into(), problem })?;
                entry.thin_section_color = Some(variety.thin_section_color);
                entry.indices = variety.indices.unwrap_or(entry.indices);
                entry.dispersion = variety.dispersion.or(entry.dispersion);
                entry.transparent(name, composition)?
            }
        };
        mineral.absorption_per_mm.iter_mut().flatten().for_each(|mu| *mu *= color.depth);
        Ok(mineral)
    }

    /// Transmitted-light model of a mineral. `composition` is the molar fraction named in the
    /// catalogue (anorthite, forsterite, enstatite); `None` takes the default.
    pub fn transparent(
        &self,
        name: &str,
        composition: Option<f64>,
    ) -> Result<Transparent, CatalogError> {
        self.entry(name)?.transparent(name, composition)
    }
    /// sRGB colour (0..1) in reflected light under D65, averaged over R1 and R2.
    /// A perfect mirror is white.
    pub fn reflected_color(&self, name: &str) -> Result<[f64; 3], CatalogError> {
        self.reflected_linear(name)?
            .map(|[a, b]| encode_srgb(std::array::from_fn(|k| 0.5 * (a[k] + b[k]))))
            .ok_or_else(|| CatalogError::NoReflectance(name.into()))
    }

    /// Linear RGB reflectance (R1, R2), if measured. Held constant outside the measured range.
    pub fn reflected_linear(&self, name: &str) -> Result<Option<[[f64; 3]; 2]>, CatalogError> {
        let Some(data) = &self.entry(name)?.reflectance else { return Ok(None) };
        let colorimeter = Colorimeter::new(Illuminant::D65);
        let color = |curve: &Vec<f64>| {
            let points: Vec<(f64, f64)> =
                data.wavelength_nm.iter().zip(curve).map(|(&l, r)| (l, r / 100.0)).collect();
            let (first, last) = (points[0].0, points[points.len() - 1].0);
            colorimeter
                .linear_rgb(wavelengths().map(|l| interpolate(&points, l.clamp(first, last))))
        };
        Ok([&data.r1, &data.r2]
            .map(|r| r.as_ref().or(data.r.as_ref()).map(color))
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .map(|pair| [pair[0], pair[1]]))
    }
}

impl Entry {
    fn transparent(
        &self,
        name: &str,
        composition: Option<f64>,
    ) -> Result<Transparent, CatalogError> {
        let entry = self;
        if composition.is_some() && entry.solid_solution.is_none() {
            return Err(CatalogError::FixedComposition(name.into()));
        }
        let missing =
            || CatalogError::Entry { mineral: name.into(), problem: "missing refractive index" };
        let c = Dispersion::Constant;
        let spread = |n: f64, b: f64| if b == 0.0 { c(n) } else { Dispersion::Cauchy(n, b) };
        let i = entry.indices;
        let indices = match entry.optical_class {
            OpticalClass::Opaque => return Err(CatalogError::Opaque(name.into())),
            OpticalClass::Isotropic => [c(entry.n.ok_or_else(missing)?); 3],
            OpticalClass::Uniaxial => {
                let (o, e) = match &entry.dispersion {
                    Some(Spread::Ghosh { omega, epsilon }) => {
                        (Dispersion::Ghosh(*omega), Dispersion::Ghosh(*epsilon))
                    }
                    other => {
                        let (o, e) = match other {
                            Some(Spread::Cauchy { omega, epsilon, .. }) => (*omega, *epsilon),
                            _ => (0.0, 0.0),
                        };
                        (
                            spread(i.omega.ok_or_else(missing)?, o),
                            spread(i.epsilon.ok_or_else(missing)?, e),
                        )
                    }
                };
                [o, o, e]
            }
            OpticalClass::Biaxial => {
                let (alpha, gamma, two_v) = match &entry.solid_solution {
                    Some(s) => s.at(name, composition)?,
                    None => (
                        i.alpha.ok_or_else(missing)?,
                        i.gamma.ok_or_else(missing)?,
                        entry.two_v_z.ok_or_else(missing)?,
                    ),
                };
                let (a, g) = match &entry.dispersion {
                    Some(Spread::Cauchy { alpha, gamma, .. }) => (*alpha, *gamma),
                    _ => (0.0, 0.0),
                };
                let beta = beta_from_2v(alpha, gamma, two_v);
                // Beta follows its neighbours, so that the optic angle hardly changes.
                let b = a + (g - a) * (beta - alpha) / (gamma - alpha).max(1e-9);
                [spread(alpha, a), spread(beta, b), spread(gamma, g)]
            }
        };
        let absorption_per_mm = match (&entry.thin_section_color, &entry.absorption_per_mm) {
            (Some(c), _) => [c.x, c.y, c.z].map(absorption_from_color),
            (None, Some(a)) => [a.x, a.y, a.z].map(|mu| [mu; 3]),
            (None, None) => [[0.0; 3]; 3],
        };
        Ok(Transparent { indices, absorption_per_mm })
    }
}

impl SolidSolution {
    /// (alpha, gamma, 2V around Z) at a composition.
    fn at(&self, name: &str, composition: Option<f64>) -> Result<(f64, f64, f64), CatalogError> {
        let x = composition.unwrap_or(self.default);
        let [min, max] = self.range;
        if !(min..=max).contains(&x) {
            return Err(CatalogError::Composition { mineral: name.into(), value: x, min, max });
        }
        let along = |get: fn(&Node) -> Option<f64>| {
            let points: Option<Vec<_>> =
                self.nodes.iter().map(|n| get(n).map(|v| (n.x, v))).collect();
            points.map(|p| interpolate(&p, x)).ok_or(CatalogError::Entry {
                mineral: name.into(),
                problem: "missing refractive index in a node",
            })
        };
        Ok((along(|n| n.indices.alpha)?, along(|n| n.indices.gamma)?, along(|n| Some(n.two_v_z))?))
    }
}

impl Entry {
    fn check(&self, name: &str) -> Result<(), CatalogError> {
        let fail = |problem| Err(CatalogError::Entry { mineral: name.into(), problem });
        if let Some(s) = &self.solid_solution {
            if s.nodes.is_empty() || s.nodes.windows(2).any(|w| w[0].x >= w[1].x) {
                return fail("solid-solution nodes must be present and in increasing order");
            }
        }
        if let Some(r) = &self.reflectance {
            let n = r.wavelength_nm.len();
            let curves: Vec<_> = [&r.r, &r.r1, &r.r2].into_iter().flatten().collect();
            if n < 2 || curves.is_empty() || curves.iter().any(|c| c.len() != n) {
                return fail("reflectance needs one value per wavelength");
            }
        }
        self.crystal.check().or_else(fail)?;
        let mut crystal = self.crystal.build(Laue::default());
        crystal.cell = self.cell;
        if crystal.crosses.iter().any(|c| !crystal.direction(c.on).iter().all(|v| v.is_finite())) {
            return fail("crystal.crosses: not a direction, or a plane or a row without the cell of the mineral");
        }
        Ok(())
    }
}
