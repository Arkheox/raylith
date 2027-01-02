//! Rock recipe: what a user writes, and the checks it goes through.

use std::borrow::Cow;

use std::fmt;
use std::sync::LazyLock;

use schemars::{json_schema, schema_for, JsonSchema, Schema, SchemaGenerator};
use serde::de::value::MapAccessDeserializer;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use thiserror::Error;
use yaml_serde::Mapping;

use crate::catalog::{Catalog, CatalogError};
use crate::crystal::{Crystal, Twinning};
use crate::lattice::{Preferred, NAMED};
use crate::math::Rng;
use crate::problem::{meant, Guide, Problem, Problems};
use crate::rock::{AIR, FRAGMENT, GLASS, PORE};
use crate::settings::Settings;

/// Version of the file format.
pub const VERSION: u32 = 1;
/// Short names of the solid solutions, as petrographers write them: An25, Fo85, En70.
const NOTATIONS: [(&str, &str); 3] =
    [("An", "anorthite_content"), ("Fo", "forsterite_content"), ("En", "enstatite_content")];

#[derive(Debug, Error)]
pub enum RockError {
    /// What is wrong in a recipe, all of it.
    #[error(transparent)]
    Wrong(#[from] Problems),
    #[error("{0}")]
    Yaml(#[from] yaml_serde::Error),
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error("{0}")]
    Recipe(String),
}

impl From<Problem> for RockError {
    fn from(one: Problem) -> Self {
        Self::Wrong(one.into())
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    /// Fills the space left by the others, as interlocking grains.
    #[default]
    Mosaic,
    /// Shows its own crystal faces.
    Crystal,
    /// Worn or resorbed: a bumpy ellipsoid.
    Rounded,
    /// Lobed and embayed, without faces of its own.
    Anhedral,
    /// Broken chip with flat sides and blunt corners, different for every grain.
    Angular,
}

/// Rock that a phase of fragments comes from.
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum Source {
    Name(String),
    Recipe(Box<Rock>),
}

impl<'de> Deserialize<'de> for Source {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Form;
        impl<'de> Visitor<'de> for Form {
            type Value = Source;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("the name of a rock or a recipe")
            }
            fn visit_str<E: de::Error>(self, name: &str) -> Result<Source, E> {
                Ok(Source::Name(name.into()))
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Source, A::Error> {
                Rock::deserialize(MapAccessDeserializer::new(map))
                    .map(|r| Source::Recipe(Box::new(r)))
            }
        }
        deserializer.deserialize_any(Form)
    }
}

impl Source {
    pub fn rock(&self) -> Result<Rock, RockError> {
        let mut rock = match self {
            Self::Name(name) => Rock::builtin(name)?,
            Self::Recipe(rock) => (**rock).clone(),
        };
        // A piece of rock is taken between the veins.
        let veins: f64 = rock.phases.iter().filter(|p| p.placement.vein).map(|p| p.fraction).sum();
        if veins > 0.0 && veins < 1.0 {
            rock.phases.retain(|p| !p.placement.vein);
            rock.phases.iter_mut().for_each(|p| p.fraction /= 1.0 - veins);
        }
        Ok(rock)
    }
}

/// Outline of the grains.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Shape {
    /// Spread of the logarithm of the size, 0..1.
    pub size_spread: f64,
    /// Stretch along a*, b and c.
    pub stretch: [f64; 3],
    /// How far the outline departs from the ideal shape.
    pub roughness_um: f64,
    /// Depth of the embayments of anhedral grains, relative to their size.
    pub lobes: Option<f64>,
    /// Turns the outline on its own, whatever the crystal inside: 0 at random, 1 with the short side across the
    /// foliation and the long one along the lineation. For `rounded`, `angular` and `anhedral` grains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment: Option<f64>,
    /// Bends a `rounded` grain along its shortest axis, as a valve of a shell: 0 is flat, 1 an arch a quarter
    /// as high as it is wide.
    #[serde(skip_serializing_if = "is_zero")]
    pub bow: f64,
}

impl Shape {
    /// The axis along which a grain is the thinnest.
    pub fn shortest_axis(&self) -> usize {
        (0..3).min_by(|&a, &b| self.stretch[a].total_cmp(&self.stretch[b])).unwrap_or(0)
    }
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            size_spread: 0.3,
            stretch: [1.0; 3],
            roughness_um: 0.0,
            lobes: None,
            alignment: None,
            bow: 0.0,
        }
    }
}

/// A molar share, written as a number (0.25) or as petrographers do (An25).
#[derive(Clone, Copy, Debug)]
pub struct Amount {
    pub value: f64,
    /// What the notation measures, to check it against the mineral.
    measures: Option<&'static str>,
}

struct AmountForm;

impl Visitor<'_> for AmountForm {
    type Value = Amount;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a number between 0 and 1, or a notation such as An25, Fo85 or En70")
    }
    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Amount, E> {
        Ok(Amount { value, measures: None })
    }
    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Amount, E> {
        self.visit_f64(value as f64)
    }
    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Amount, E> {
        self.visit_f64(value as f64)
    }
    fn visit_str<E: de::Error>(self, text: &str) -> Result<Amount, E> {
        NOTATIONS
            .iter()
            .find_map(|(short, parameter)| {
                let percent: f64 = text.strip_prefix(short)?.parse().ok()?;
                Some(Amount { value: percent / 100.0, measures: Some(parameter) })
            })
            .ok_or_else(|| E::invalid_value(de::Unexpected::Str(text), &self))
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(AmountForm)
    }
}

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.value)
    }
}

/// Composition of a solid solution. A single amount is its mean.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Composition {
    /// `None` takes the usual composition of the mineral.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean: Option<Amount>,
    /// Grain-to-grain variation.
    pub spread: f64,
    /// Difference between core and rim.
    pub zoning: f64,
}

impl Composition {
    pub fn value(&self) -> Option<f64> {
        self.mean.map(|a| a.value)
    }
}

impl<'de> Deserialize<'de> for Composition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Default, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        struct Full {
            mean: Option<Amount>,
            spread: f64,
            zoning: f64,
        }
        struct Form;
        let alone = |mean| Composition { mean: Some(mean), ..Default::default() };
        impl<'de> Visitor<'de> for Form {
            type Value = Result<Amount, Full>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                AmountForm.expecting(f)?;
                f.write_str(", or { mean, spread, zoning }")
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Self::Value, E> {
                AmountForm.visit_f64(v).map(Ok)
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
                AmountForm.visit_i64(v).map(Ok)
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
                AmountForm.visit_u64(v).map(Ok)
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                AmountForm.visit_str(v).map(Ok)
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                Full::deserialize(MapAccessDeserializer::new(map)).map(Err)
            }
        }
        Ok(match deserializer.deserialize_any(Form)? {
            Ok(mean) => alone(mean),
            Err(f) => Composition { mean: f.mean, spread: f.spread, zoning: f.zoning },
        })
    }
}

/// Colour of a mineral in plane-polarized light.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct PhaseColor {
    /// Another usual colour of the mineral, by its name in the catalogue: `red` for a biotite rich in titanium. By default,
    /// the most common one.
    pub variety: Option<String>,
    /// How deep the colour is: 2 absorbs as a slide twice as thick, 0 is colourless.
    pub depth: f64,
}

impl Default for PhaseColor {
    fn default() -> Self {
        Self { variety: None, depth: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Twins {
    /// Typical width of the lamellae. By default it follows the grain size.
    pub width_um: Option<f64>,
    /// How far lamellae taper and vanish, 0..1. High in deformed rocks.
    pub taper: f64,
    /// Share of the crystals that are twinned, 0..1. By default, the usual one of the mineral.
    pub share: Option<f64>,
    /// Angle of the crosses of staurolite: 60 or 90 degrees. By default, both are met.
    pub cross_deg: Option<f64>,
}

impl Default for Twins {
    fn default() -> Self {
        Self { width_um: None, taper: 0.25, share: None, cross_deg: None }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Alteration {
    /// Cloudiness and tiny secondary micas, 0..1.
    pub clouding: f64,
    /// White mica flakes in plagioclase, when they differ from the clouding.
    pub sericite: Option<f64>,
    /// Mineral that eats the grain from its edges and cracks.
    pub replaced: Option<Replacement>,
}

/// Reaction rim or alteration.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Replacement {
    pub by: String,
    /// Width of the rim. It varies along the edge.
    #[serde(default)]
    pub edge_um: f64,
    /// Width along the fractures of the grain.
    #[serde(default)]
    pub cracks_um: f64,
    /// Share of the edges affected, 0..1.
    #[serde(default = "one")]
    pub share: f64,
}

/// Small crystals of another mineral held inside a grain, as the quartz that riddles a staurolite or the core of a garnet.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Inclusions {
    #[serde(default = "default_held")]
    pub mineral: String,
    /// Share of the grain that they take, 0..0.4.
    #[serde(default = "default_included")]
    pub share: f64,
    /// Longest dimension of a typical one.
    #[serde(default = "default_inclusion")]
    pub size_um: f64,
    /// Part of the grain that holds them, from its centre, 0..1: 1 for the whole grain, less for a core with a clear rim.
    #[serde(default = "one")]
    pub core: f64,
    /// 1 when they all lie flat in the foliation, as the rock had it while the grain closed around them; 0 for any direction.
    #[serde(default = "default_aligned")]
    pub aligned: f64,
}

fn default_held() -> String {
    "quartz".into()
}

fn default_aligned() -> f64 {
    0.7
}

fn default_included() -> f64 {
    0.05
}

fn default_inclusion() -> f64 {
    60.0
}

/// How the tiny crystals of a grain are set.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fibres {
    /// Optic axes across the layers of the grain: a dark cross between crossed polars in a round one.
    Across,
    /// Optic axes in the layers, all near one direction of the grain.
    Along,
}

/// Room left inside a grain by the animal that built it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chambers {
    /// Thickness of the walls, micrometres.
    #[serde(default = "default_wall")]
    pub wall_um: f64,
    /// Turns of the spiral that the chambers follow. 0 leaves one hollow inside a single wall.
    #[serde(default)]
    pub turns: f64,
    /// Chambers in the last turn; there are fewer in the inner ones. 0 leaves a spiral without partitions.
    #[serde(default)]
    pub per_turn: f64,
    /// Size of the crystals that fill the chambers, micrometres. Without it, they hold mud.
    #[serde(default)]
    pub cement_um: Option<f64>,
}

fn default_wall() -> f64 {
    25.0
}

/// What is seen inside a grain. `None` takes the usual value of the mineral.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Inside {
    /// Undulose extinction: how far the crystal is bent.
    pub undulose_deg: Option<f64>,
    /// Fractures, 0..1.
    pub fractures: Option<f64>,
    /// Share of exsolved lamellae: perthite in potassic feldspar, augite in orthopyroxene.
    pub exsolution: Option<f64>,
    /// Worm-like quartz where plagioclase meets potassic feldspar, 0..1.
    pub myrmekite: f64,
    /// Holes torn out by polishing, seen in reflected light, 0..1.
    pub pits: f64,
    /// Dark dust along the edges of the prism, as wide as this share of the crystal, 0..1: the cross of chiastolite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross: Option<f64>,
    /// How much the colour changes little by little inside a crystal, 0..1.
    #[serde(skip_serializing_if = "is_zero")]
    pub color_drift: f64,
    /// Size of the crystals, micrometres, when each grain is a mass of countless tiny ones turned at random: clay,
    /// chert, fine serpentine. Such a grain has no cleavage, twin nor orientation of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_um: Option<f64>,
    /// Sets these tiny crystals in order, as in a coated grain or a shell: `across` the layers of the grain or `along`
    /// them. For `rounded` grains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fibres: Option<Fibres>,
    /// Thickness of the growth layers, some darker than others, micrometres. For `rounded` grains with `aggregate_um`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub growth_um: Option<f64>,
    /// Width of a core without order, dark as mud, over that of the grain, 0..1. It goes with `fibres` or `growth_um`.
    #[serde(skip_serializing_if = "is_zero")]
    pub core: f64,
    /// Chambers of a shell, wound in a spiral or single. For `rounded` grains with `aggregate_um`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chambers: Option<Chambers>,
}

/// Where the grains sit and how they turn.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Placement {
    /// 0 = random, 1 = all grains lie flat in the foliation.
    pub alignment: f64,
    /// Chance to grow against another clustered crystal, 0..1.
    pub clustering: f64,
    /// Grains less than this apart share one orientation: pieces of a single large crystal.
    pub domain_um: Option<f64>,
    /// Grains keep clear of each other, as sand set in resin.
    pub loose: bool,
    /// Walls in steps, as high as `roughness_um`, for a sheet so long that it cuts the whole rock. Left out when the rock is itself broken into fragments.
    pub vein: bool,
    /// Thinner veins that leave each vein, for a `vein`.
    pub branches: u32,
    /// Hard grains in a rock that flowed: the foliation, and every phase named after them, bend around them.
    pub wrapped: bool,
    /// Which `foliation.layers` the grains prefer: 1 the dark ones only, -1 the light ones only, 0 no matter which.
    #[serde(skip_serializing_if = "is_zero")]
    pub layering: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// Left out when the grains are pieces of a rock.
    #[serde(default, skip_serializing_if = "is_fragment")]
    pub mineral: String,
    /// Each grain is a piece of this rock: the name of a recipe, or a recipe written in place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rock: Option<Source>,
    /// Share of the rock volume, 0..1. One phase may say `rest`.
    #[serde(deserialize_with = "fraction")]
    #[schemars(schema_with = "fraction_schema")]
    pub fraction: f64,
    #[serde(default)]
    pub habit: Habit,
    /// Longest dimension of a typical grain. Ignored for the mosaic.
    #[serde(default = "default_size")]
    pub size_um: f64,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub composition: Composition,
    #[serde(default)]
    pub color: PhaseColor,
    #[serde(default)]
    pub twins: Twins,
    #[serde(default)]
    pub alteration: Alteration,
    #[serde(default)]
    pub inside: Inside,
    /// Small crystals of another mineral held inside the grains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusions: Option<Inclusions>,
    #[serde(default)]
    pub placement: Placement,
    /// Families of crystals turned alike, or the name of a published fabric such as `olivine_a`.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "families")]
    #[schemars(schema_with = "families_schema")]
    pub lattice: Vec<Preferred>,
}

impl Phase {
    /// Something that fills a space and is never placed.
    pub(crate) fn void(mineral: &str) -> Self {
        Self {
            mineral: mineral.to_owned(),
            rock: None,
            fraction: 0.0,
            habit: Habit::Crystal,
            size_um: 1.0,
            shape: Shape::default(),
            composition: Composition::default(),
            color: PhaseColor::default(),
            twins: Twins::default(),
            alteration: Alteration::default(),
            inside: Inside::default(),
            inclusions: None,
            placement: Placement::default(),
            lattice: Vec::new(),
        }
    }
}

/// Widest waves of a contact, over the size of the grains: beyond, no grain is left to tell.
const MOST_SUTURE: f64 = 2.0;

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

fn is_fragment(mineral: &str) -> bool {
    mineral == FRAGMENT
}

/// `rest` is read as NaN, then replaced by [`Rock::fill`].
fn fraction<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    struct Form;
    impl Visitor<'_> for Form {
        type Value = f64;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a number between 0 and 1, or 'rest'")
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<f64, E> {
            if v.is_nan() {
                return Err(E::invalid_value(de::Unexpected::Float(v), &self));
            }
            Ok(v)
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<f64, E> {
            Ok(v as f64)
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<f64, E> {
            Ok(v as f64)
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<f64, E> {
            if v == "rest" {
                Ok(f64::NAN)
            } else {
                Err(E::invalid_value(de::Unexpected::Str(v), &self))
            }
        }
    }
    deserializer.deserialize_any(Form)
}

/// A list of families, or the name of one that is published.
fn families<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Preferred>, D::Error> {
    struct Form;
    impl<'de> Visitor<'de> for Form {
        type Value = Vec<Preferred>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a list of families, or the name of a fabric such as olivine_a")
        }
        fn visit_str<E: de::Error>(self, name: &str) -> Result<Self::Value, E> {
            NAMED
                .get(name)
                .map(|n| {
                    let mut lattice = n.lattice.clone();
                    lattice.iter_mut().for_each(|f| f.made_for = Some(&n.mineral));
                    lattice
                })
                .ok_or_else(|| E::custom(format!("unknown fabric '{name}'")))
        }
        fn visit_seq<A: de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
            Vec::deserialize(de::value::SeqAccessDeserializer::new(seq))
        }
    }
    deserializer.deserialize_any(Form)
}

fn families_schema(generator: &mut SchemaGenerator) -> Schema {
    let list = generator.subschema_for::<Vec<Preferred>>();
    let names: Vec<&str> = NAMED.keys().map(String::as_str).collect();
    json_schema!({ "anyOf": [list, { "enum": names }] })
}

fn fraction_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [{ "type": "number", "minimum": 0, "maximum": 1 }, { "const": "rest" }] })
}

fn minerals_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "object", "additionalProperties": { "type": "object" } })
}

impl JsonSchema for Amount {
    fn schema_name() -> Cow<'static, str> {
        "Amount".into()
    }
    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A molar share: 0.25, or a notation such as An25, Fo85 or En70.",
            "anyOf": [
                { "type": "number", "minimum": 0, "maximum": 1 },
                { "type": "string", "title": "a notation such as An25, Fo85 or En70",
                  "pattern": r"^(An|Fo|En)[0-9.]+$" }
            ]
        })
    }
}

impl JsonSchema for Composition {
    fn schema_name() -> Cow<'static, str> {
        "Composition".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let amount = generator.subschema_for::<Amount>();
        json_schema!({
            "description": "Composition of a solid solution. A single amount is its mean.",
            "anyOf": [amount, {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "mean": amount,
                    "spread": { "type": "number", "description": "Grain-to-grain variation." },
                    "zoning": { "type": "number", "description": "Difference between core and rim." }
                }
            }]
        })
    }
}

impl JsonSchema for Source {
    fn schema_name() -> Cow<'static, str> {
        "Source".into()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let rock = generator.subschema_for::<Rock>();
        json_schema!({ "anyOf": [{ "type": "string", "enum": RECIPES.iter().map(|r| r.0).collect::<Vec<_>>() }, rock] })
    }
}

fn default_size() -> f64 {
    300.0
}
fn default_spread() -> f64 {
    0.3
}
fn one() -> f64 {
    1.0
}
fn version() -> u32 {
    VERSION
}

/// Interlocking grains that fill the space left by the others.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mosaic {
    pub size_um: f64,
    /// 0 = even-grained, 1 = strongly uneven.
    #[serde(default = "default_spread")]
    pub size_spread: f64,
    /// Amplitude of the boundary waviness.
    #[serde(default)]
    pub suture_um: f64,
    /// Horizontal over vertical size of the grains.
    #[serde(default = "one")]
    pub flattening: f64,
    /// It is a matrix or a cement between the grains, not the rock itself. Changes the measurements
    /// only, not the images.
    #[serde(default)]
    pub matrix: bool,
}

/// What bends or tilts the whole rock.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Foliation {
    /// Slope of the foliation in the image.
    pub tilt_deg: f64,
    /// From the plane of the image, 0, to the light path, 90: how far the lineation leaves the image.
    pub lineation_deg: f64,
    pub fold: Option<Fold>,
    /// Light and dark layers along the foliation, as in a gneiss. `placement.layering` says which minerals go where.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layers: Option<Layers>,
}

/// Light and dark layers of a rock.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layers {
    /// Usual distance from one dark layer to the next, micrometres.
    #[serde(default = "default_spacing")]
    pub spacing_um: f64,
    /// Share of the rock that the dark layers take, 0..1.
    #[serde(default = "default_layers")]
    pub share: f64,
}

fn default_spacing() -> f64 {
    2000.0
}

fn default_layers() -> f64 {
    0.4
}

/// Folds the whole rock after the grains have grown.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fold {
    pub wavelength_um: f64,
    pub amplitude_um: f64,
}

/// What cracked, crushed or stained the whole rock. Shares go from 0 to 1.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Damage {
    /// Brown-stained cracks crossing the grains and specks of dust.
    pub weathering: f64,
    /// Dark open cracks, bundled as in a strained rock.
    pub cracks: f64,
    /// Long, nearly straight breaks that run through several grains.
    pub breaks: f64,
    /// Contacts turned into seams of short dark cracks and powder, wide here and closed there.
    pub crushed_contacts: f64,
    /// Contacts that came apart and hold resin: largest width, micrometres. They stay closed in places.
    #[serde(skip_serializing_if = "is_zero")]
    pub open_contacts_um: f64,
    pub shear: Option<Shear>,
    /// Zones where fluids altered the rock more than elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patches: Option<Patches>,
}

/// Zones of the rock where altered minerals hold more fine brown and green products. Their `alteration.clouding` says how
/// much each mineral suffers: 0 leaves it clean.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Patches {
    /// Typical distance between two zones.
    pub size_um: f64,
    /// Share of the rock that they cover, 0..1.
    pub share: f64,
    /// From faint, 0, to nearly opaque, 1.
    pub strength: f64,
    /// 0..1: from anywhere in the rock to all along its cracks.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub along_cracks: f64,
}

/// Bands where the rock is cracked and crushed.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Shear {
    /// Direction of the bands, counted like the angles of the image.
    #[serde(default)]
    pub angle_deg: f64,
    /// Typical distance between two bands.
    pub spacing_um: f64,
    /// 0..1: from cracked to crushed.
    pub crushing: f64,
}

/// Phases are listed from the first to crystallize to the last: the earlier keeps its shape.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rock {
    #[serde(default = "version")]
    pub version: u32,
    pub name: String,
    pub mosaic: Mosaic,
    #[serde(default)]
    pub foliation: Foliation,
    #[serde(default)]
    pub damage: Damage,
    pub phases: Vec<Phase>,
    /// Settings of the engine that differ from those shipped with Raylith.
    #[serde(default, skip_serializing_if = "Settings::is_default")]
    #[schemars(schema_with = "crate::settings::schema")]
    pub settings: Settings,
    /// Entries of the catalogue changed or added for this rock.
    #[serde(default, skip_serializing_if = "Mapping::is_empty")]
    #[schemars(schema_with = "minerals_schema")]
    pub minerals: Mapping,
}

macro_rules! builtin {
    ($($name:literal),*) => {
        /// Recipes shipped with Raylith: (name, YAML).
        pub const RECIPES: &[(&str, &str)] =
            &[$(($name, include_str!(concat!("../../../rocks/", $name, ".yml")))),*];
    };
}
builtin!(
    "basalt",
    "charnockite",
    "dunite",
    "gabbro",
    "granite",
    "lithic_sandstone",
    "foliated_gabbro",
    "marble",
    "mica_schist",
    "quartz_mylonite",
    "quartzite",
    "sand",
    "sandstone",
    "sulfide_ore",
    "muscovite_schist",
    "tholeiitic_basalt"
);

impl Rock {
    /// JSON Schema of a recipe, made from the types that read it. The engine stays the judge: it also knows
    /// limits that depend on several values.
    pub fn schema() -> Schema {
        schema_for!(Rock)
    }

    /// Reads a recipe, in YAML or JSON, and checks it against the minerals shipped with Raylith.
    pub fn from_yaml(text: &str) -> Result<Self, RockError> {
        Self::read(text, Catalog::shared())
    }

    /// The same with another catalogue. Every mistake is told at once.
    pub fn read(text: &str, catalog: &Catalog) -> Result<Self, RockError> {
        let read = yaml_serde::from_str(text).map_err(|e| Self::diagnose(text, &e, catalog));
        let checked = read.and_then(|rock: Self| rock.finish(catalog));
        checked.map_err(|found| found.locate(text).into())
    }

    /// The same for values already read.
    pub fn from_value(value: &yaml_serde::Value, catalog: &Catalog) -> Result<Self, RockError> {
        let text = yaml_serde::to_string(value)?;
        Self::read(&text, catalog).map_err(|e| match e {
            // There is no file to look at.
            RockError::Wrong(mut found) => {
                found.0.iter_mut().for_each(|p| p.line = None);
                found.into()
            }
            other => other,
        })
    }

    /// Works out the `rest` and checks everything.
    fn finish(mut self, catalog: &Catalog) -> Result<Self, Problems> {
        let mut found = Problems::default();
        self.fill("", &mut found);
        self.check_at(catalog, "", &mut found);
        found.ok().map(|()| self)
    }

    /// Everything wrong in a text that serde refused with `first`.
    fn diagnose(text: &str, first: &yaml_serde::Error, catalog: &Catalog) -> Problems {
        let value: serde_json::Value = match yaml_serde::from_str(text) {
            Ok(value) => value,
            Err(e) => return Problem::unreadable(&e).into(),
        };
        if !value.is_object() {
            let reason =
                "a recipe holds names and values: start from one with `raylith show granite`";
            return Problem::new("", reason).into();
        }
        static SCHEMA: LazyLock<serde_json::Value> = LazyLock::new(|| Rock::schema().to_value());
        let mut guide = Guide {
            root: &SCHEMA,
            settings: &Settings::problems,
            notation: &|text| AmountForm.visit_str::<de::value::Error>(text).is_ok(),
            strict: false,
        };
        let mut walk = guide.walk(&SCHEMA, &value, "", true);
        if walk.found.is_empty() {
            guide.strict = true;
            walk = guide.walk(&SCHEMA, &value, "", true);
        }
        if walk.found.is_empty() {
            return Problem::unreadable(first).into();
        }
        // The rest can be checked once the wrong parts are replaced.
        let mut whole = value;
        walk.mend(&mut whole);
        if let Ok(rock) = serde_json::from_value::<Self>(whole) {
            let others = rock.finish(catalog).err().unwrap_or_default();
            let new: Vec<_> = others.0.into_iter().filter(|p| !walk.explains(&p.place)).collect();
            walk.found.extend(new);
        }
        Problems(walk.found)
    }

    /// The complete recipe, defaults included.
    pub fn to_yaml(&self) -> Result<String, RockError> {
        Ok(yaml_serde::to_string(self)?)
    }

    pub fn builtin(name: &str) -> Result<Self, RockError> {
        if let Some((_, text)) = RECIPES.iter().find(|r| r.0 == name) {
            return Self::from_yaml(text);
        }
        let file = [".yml", ".yaml", ".json"].iter().any(|end| name.ends_with(end));
        let problem = if file {
            Problem::new("", format!("'{name}' is a file")).hint(Some(
                "open it with Rock.open, this takes the name of an included rock".into(),
            ))
        } else {
            Problem::new("", format!("unknown rock '{name}'"))
                .hint(meant(name, RECIPES.iter().map(|r| r.0)))
        };
        Err(problem.given(name).into())
    }

    /// Works out the share of the `rest`, and names the fragments.
    fn fill(&mut self, place: &str, found: &mut Problems) {
        for (i, p) in self.phases.iter_mut().enumerate() {
            let place = format!("{place}phases[{i}]");
            if p.mineral.is_empty() == p.rock.is_none() {
                found.push(Problem::new(&place, "needs either a mineral or a rock"));
                p.rock = None;
            }
            if let Some(source) = &mut p.rock {
                p.mineral = FRAGMENT.into();
                if let Source::Recipe(inner) = source {
                    inner.fill(&format!("{place}.rock."), found);
                }
            }
        }
        let fractions = || self.phases.iter().map(|p| p.fraction);
        let given: f64 = fractions().filter(|f| !f.is_nan()).sum();
        let open = fractions().filter(|f| f.is_nan()).count();
        let large = fractions().any(|f| f > 1.0);
        let place = format!("{place}phases");
        if open > 1 {
            found.push(Problem::new(&place, "only one fraction can be 'rest'"));
        } else if open == 1 && given >= 1.0 && !large {
            let reason =
                format!("nothing is left for 'rest', the other fractions add up to {given}");
            found.push(Problem::new(&place, reason));
        }
        let left = (1.0 - given).clamp(0.0, 1.0);
        self.phases.iter_mut().filter(|p| p.fraction.is_nan()).for_each(|p| p.fraction = left);
    }

    /// Same rock type, different sample: proportions, sizes and alteration drift by about `amount`
    /// (0.2 = 20 %).
    pub fn vary(&self, amount: f64, seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x7A21);
        let mut drift = || (amount * rng.normal().clamp(-2.0, 2.0)).exp();
        let mut rock = self.clone();
        rock.mosaic.size_um *= drift();
        rock.mosaic.suture_um *= drift();
        for p in &mut rock.phases {
            p.fraction *= drift();
            p.size_um *= drift();
            p.alteration.clouding = (p.alteration.clouding * drift().powi(2)).min(1.0);
            p.inside.undulose_deg = p.inside.undulose_deg.map(|u| u * drift());
        }
        let total: f64 = rock.phases.iter().map(|p| p.fraction).sum();
        rock.phases.iter_mut().for_each(|p| p.fraction /= total);
        // Another sample has its own chemistry: colours deeper or paler, now and then of another variety.
        let mut own = Rng::new(seed ^ 0xC0_1053);
        for p in &mut rock.phases {
            p.color.depth *= (amount * own.normal().clamp(-2.0, 2.0)).exp();
            let (draw, which) = (own.uniform(), own.uniform());
            let known = Catalog::shared().varieties(&p.mineral);
            if draw < amount && p.color.variety.is_none() && !known.is_empty() {
                p.color.variety = Some(known[(which * known.len() as f64) as usize].to_owned());
            }
        }
        rock
    }

    pub fn check(&self, catalog: &Catalog) -> Result<(), RockError> {
        let mut found = Problems::default();
        self.check_at(catalog, "", &mut found);
        Ok(found.ok()?)
    }

    /// `place` is where the recipe sits in the file, for the messages.
    fn check_at(&self, catalog: &Catalog, place: &str, found: &mut Problems) {
        let at = |name: &str| format!("{place}{name}");
        if self.version != VERSION {
            let reason = format!("must be {VERSION}, got {}", self.version);
            found.push(Problem::new(at("version"), reason).given(self.version));
        }
        let own;
        let (mut catalog, mut unusable) = (catalog, Vec::new());
        if !self.minerals.is_empty() {
            (own, unusable) = catalog.with_sound(&self.minerals);
            catalog = &own;
        }
        for (name, reason) in &unusable {
            found.push(Problem::new(at(&format!("minerals.{name}")), reason));
        }
        for (i, p) in self.phases.iter().enumerate() {
            // Its entry in `minerals` is told already.
            if !unusable.iter().any(|(name, _)| *name == p.mineral) {
                p.check(catalog, &at(&format!("phases[{i}]")), found);
            }
        }
        let phases = at("phases");
        let total: f64 = self.phases.iter().map(|p| p.fraction).sum();
        // One wrong fraction explains a wrong sum.
        if self.phases.is_empty() {
            found.push(Problem::new(&phases, "needs at least one mineral or rock"));
        }
        let told = found.0.iter().any(|p| p.place == phases)
            || self.phases.iter().any(|p| !(0.0..=1.0).contains(&p.fraction));
        if (total - 1.0).abs() > 1e-6 && !told {
            let reason = format!("fractions add up to {total}, not 1");
            found.push(
                Problem::new(&phases, reason)
                    .given(total)
                    .hint(Some("one of them can be 'rest'".into())),
            );
        }
        let mut fillers = self.phases.iter().filter(|p| p.habit == Habit::Mosaic).peekable();
        // With a sum of 0, the fractions are to blame.
        if !self.phases.is_empty()
            && (fillers.peek().is_none() || (total > 0.0 && !fillers.any(|p| p.fraction > 0.0)))
        {
            let reason = "at least one phase must have the habit 'mosaic', to fill the space";
            found.push(Problem::new(&phases, reason));
        }
        let m = &self.mosaic;
        found.positive(&at("mosaic.size_um"), m.size_um);
        found.positive(&at("mosaic.flattening"), m.flattening);
        found.within(&at("mosaic.size_spread"), m.size_spread, 0.0, 1.0);
        found.zero_or_more(&at("mosaic.suture_um"), m.suture_um);
        if m.suture_um > MOST_SUTURE * m.size_um && m.size_um > 0.0 {
            let reason = format!("must be at most {MOST_SUTURE} times mosaic.size_um");
            found.push(Problem::new(at("mosaic.suture_um"), reason));
        }
        let d = &self.damage;
        found.within(&at("damage.weathering"), d.weathering, 0.0, 1.0);
        found.within(&at("damage.cracks"), d.cracks, 0.0, 1.0);
        found.within(&at("damage.breaks"), d.breaks, 0.0, 1.0);
        found.within(&at("damage.crushed_contacts"), d.crushed_contacts, 0.0, 1.0);
        found.zero_or_more(&at("damage.open_contacts_um"), d.open_contacts_um);
        if let Some(s) = d.shear {
            found.finite(&at("damage.shear.angle_deg"), s.angle_deg);
            found.positive(&at("damage.shear.spacing_um"), s.spacing_um);
            found.within(&at("damage.shear.crushing"), s.crushing, 0.0, 1.0);
        }
        if let Some(p) = d.patches {
            found.positive(&at("damage.patches.size_um"), p.size_um);
            found.within(&at("damage.patches.share"), p.share, 0.0, 1.0);
            found.within(&at("damage.patches.strength"), p.strength, 0.0, 1.0);
            let place = at("damage.patches.along_cracks");
            found.within(&place, p.along_cracks, 0.0, 1.0);
            if p.along_cracks > 0.0 && d.cracks <= 0.0 && d.breaks <= 0.0 {
                let reason =
                    "the zones have no crack to follow: set damage.cracks or damage.breaks";
                found.push(Problem::new(place, reason));
            }
        }
        found.finite(&at("foliation.tilt_deg"), self.foliation.tilt_deg);
        found.finite(&at("foliation.lineation_deg"), self.foliation.lineation_deg);
        if let Some(f) = self.foliation.fold {
            found.positive(&at("foliation.fold.wavelength_um"), f.wavelength_um);
            found.zero_or_more(&at("foliation.fold.amplitude_um"), f.amplitude_um);
        }
        if let Some(l) = self.foliation.layers {
            found.positive(&at("foliation.layers.spacing_um"), l.spacing_um);
            found.within(&at("foliation.layers.share"), l.share, 0.0, 1.0);
        } else if let Some(i) = self.phases.iter().position(|p| p.placement.layering != 0.0) {
            let reason = "there are no layers to choose from: add foliation.layers";
            found.push(Problem::new(at(&format!("phases[{i}].placement.layering")), reason));
        }
    }
}

/// Minerals that fill holes, without an entry in the catalogue.
const FILLINGS: [&str; 3] = [PORE, AIR, GLASS];

/// Checks that a mineral exists.
fn known(catalog: &Catalog, place: &str, name: &str, found: &mut Problems) -> bool {
    let there = FILLINGS.contains(&name) || catalog.names().any(|n| n == name);
    if !there {
        let near = meant(name, catalog.names().chain(FILLINGS));
        let near = near
            .or_else(|| Some("see `raylith list minerals`, or describe it in 'minerals'".into()));
        found.push(Problem::new(place, format!("unknown mineral '{name}'")).given(name).hint(near));
    }
    there
}

impl Phase {
    fn check(&self, catalog: &Catalog, place: &str, found: &mut Problems) {
        let at = |name: &str| format!("{place}.{name}");
        if let Some(source) = &self.rock {
            if self.habit == Habit::Mosaic {
                found.push(Problem::new(
                    place,
                    "fragments of rock need a habit other than 'mosaic'",
                ));
            }
            match source.rock() {
                Ok(inner) => {
                    if inner.phases.iter().any(|q| q.rock.is_some()) {
                        found.push(Problem::new(at("rock"), "fragments cannot hold fragments"));
                    }
                    inner.check_at(catalog, &at("rock."), found);
                }
                Err(RockError::Wrong(unknown)) => {
                    found
                        .0
                        .extend(unknown.0.into_iter().map(|p| Problem { place: at("rock"), ..p }));
                }
                Err(e) => found.push(Problem::new(at("rock"), e.to_string())),
            }
            for (name, given) in [
                ("alteration.replaced", self.alteration.replaced.is_some()),
                ("inclusions", self.inclusions.is_some()),
                ("composition", self.composition.mean.is_some()),
                ("lattice", !self.lattice.is_empty()),
            ] {
                if given {
                    found.push(Problem::new(at(name), "works on minerals only"));
                }
            }
        } else if !self.mineral.is_empty() && known(catalog, &at("mineral"), &self.mineral, found) {
            self.check_composition(catalog, &at("composition"), found);
            self.check_variety(catalog, &at("color.variety"), found);
        }
        found.zero_or_more(&at("color.depth"), self.color.depth);
        found.within(&at("fraction"), self.fraction, 0.0, 1.0);
        found.positive(&at("size_um"), self.size_um);
        found.within(&at("shape.size_spread"), self.shape.size_spread, 0.0, 1.0);
        for (i, v) in self.shape.stretch.iter().enumerate() {
            found.positive(&at(&format!("shape.stretch[{i}]")), *v);
        }
        found.zero_or_more(&at("shape.roughness_um"), self.shape.roughness_um);
        if let Some(width) = self.twins.width_um {
            found.positive(&at("twins.width_um"), width);
        }
        let shares = [
            ("shape.lobes", self.shape.lobes),
            ("twins.taper", Some(self.twins.taper)),
            ("twins.share", self.twins.share),
            ("alteration.clouding", Some(self.alteration.clouding)),
            ("alteration.sericite", self.alteration.sericite),
            ("inside.fractures", self.inside.fractures),
            ("inside.exsolution", self.inside.exsolution),
            ("inside.myrmekite", Some(self.inside.myrmekite)),
            ("inside.pits", Some(self.inside.pits)),
            ("inside.cross", self.inside.cross),
            ("inside.color_drift", Some(self.inside.color_drift)),
            ("inside.core", Some(self.inside.core)),
            ("shape.bow", Some(self.shape.bow)),
            ("placement.alignment", Some(self.placement.alignment)),
            ("placement.clustering", Some(self.placement.clustering)),
        ];
        for (name, value) in shares {
            found.within(&at(name), value.unwrap_or(0.0), 0.0, 1.0);
        }
        found.zero_or_more(&at("inside.undulose_deg"), self.inside.undulose_deg.unwrap_or(0.0));
        if let Some(size) = self.inside.aggregate_um {
            let place = at("inside.aggregate_um");
            found.positive(&place, size);
            // An unknown mineral is told already.
            let clear = catalog.is_transparent(&self.mineral).unwrap_or(true);
            if self.rock.is_some() || FILLINGS.contains(&self.mineral.as_str()) || !clear {
                found.push(Problem::new(place, "works on transparent minerals only"));
            }
        }
        self.check_structure(&at, found);
        found.within(&at("placement.layering"), self.placement.layering, -1.0, 1.0);
        if self.placement.layering != 0.0 && self.placement.wrapped {
            let reason = "hard grains that the rock flowed around are placed before its layers: leave one of the two out";
            found.push(Problem::new(at("placement.layering"), reason));
        }
        if let Some(size) = self.placement.domain_um {
            found.positive(&at("placement.domain_um"), size);
        }
        if self.placement.vein && self.shape.roughness_um <= 0.0 {
            let reason = "needs shape.roughness_um, the height of the steps of its walls";
            found.push(Problem::new(at("placement.vein"), reason));
        }
        if self.placement.branches > 0 && !self.placement.vein {
            let reason = "only a vein has branches: add placement.vein: true";
            found.push(Problem::new(at("placement.branches"), reason));
        }
        if self.placement.branches > 50 {
            found.push(Problem::new(at("placement.branches"), "must be at most 50"));
        }
        if self.placement.wrapped && (self.habit == Habit::Mosaic || self.placement.vein) {
            let reason = "works on separate grains: neither the mosaic nor a vein";
            found.push(Problem::new(at("placement.wrapped"), reason));
        }
        let made_for = self.lattice.iter().find_map(|f| f.made_for);
        if let Some(mineral) = made_for.filter(|m| *m != self.mineral && !self.mineral.is_empty()) {
            let reason = format!("this fabric was measured on {mineral}, not on {}", self.mineral);
            let advice = "to use it all the same, copy its list of families: raylith show NAME";
            found.push(Problem::new(at("lattice"), reason).hint(Some(advice.into())));
        }
        let crystal = catalog.crystal(&self.mineral).unwrap_or_else(|_| Crystal::default());
        self.check_twins(&crystal, &at("twins"), found);
        if let Some(alignment) = self.shape.alignment {
            found.within(&at("shape.alignment"), alignment, 0.0, 1.0);
            let own = matches!(self.habit, Habit::Rounded | Habit::Angular | Habit::Anhedral);
            if !own || crystal.mottling_deg > 0.0 {
                found.push(Problem::new(
                    at("shape.alignment"),
                    "is for rounded, angular and anhedral grains: a crystal turns with its faces, by \
                     placement.alignment or lattice",
                ));
            }
        }
        for (i, family) in self.lattice.iter().enumerate() {
            if let Err((field, reason)) = family.check(&crystal) {
                found
                    .push(Problem::new(format!("{}{field}", at(&format!("lattice[{i}]"))), reason));
            }
        }
        if self.lattice.iter().map(|f| f.share).sum::<f64>() > 1.0 + 1e-9 {
            found.push(Problem::new(at("lattice"), "shares add up to more than 1"));
        }
        if let Some(r) = &self.alteration.replaced {
            known(catalog, &at("alteration.replaced.by"), &r.by, found);
            found.zero_or_more(&at("alteration.replaced.edge_um"), r.edge_um);
            found.zero_or_more(&at("alteration.replaced.cracks_um"), r.cracks_um);
            found.within(&at("alteration.replaced.share"), r.share, 0.0, 1.0);
        }
        if let Some(held) = &self.inclusions {
            known(catalog, &at("inclusions.mineral"), &held.mineral, found);
            found.within(&at("inclusions.share"), held.share, 0.0, 0.4);
            found.positive(&at("inclusions.size_um"), held.size_um);
            found.within(&at("inclusions.core"), held.core, 0.0, 1.0);
            found.within(&at("inclusions.aligned"), held.aligned, 0.0, 1.0);
            if self.habit == Habit::Mosaic
                || self.placement.vein
                || self.inside.aggregate_um.is_some()
            {
                let reason = "works on separate grains that are single crystals: neither the mosaic, nor a vein, nor a mass of tiny crystals";
                found.push(Problem::new(at("inclusions"), reason));
            }
        }
    }

    /// What makes coated grains and shells.
    fn check_structure(&self, at: &impl Fn(&str) -> String, found: &mut Problems) {
        let inside = &self.inside;
        let rounded = self.habit == Habit::Rounded;
        if self.shape.bow > 0.0 && !rounded {
            found.push(Problem::new(at("shape.bow"), "is for rounded grains"));
        }
        let given = [
            ("inside.fibres", inside.fibres.is_some()),
            ("inside.growth_um", inside.growth_um.is_some()),
            ("inside.chambers", inside.chambers.is_some()),
        ];
        for (name, _) in given.iter().filter(|g| g.1) {
            if !rounded {
                found.push(Problem::new(at(name), "is for rounded grains"));
            } else if inside.aggregate_um.is_none() {
                let reason =
                    "needs inside.aggregate_um, the size of the crystals that build the grain";
                found.push(Problem::new(at(name), reason));
            }
        }
        if inside.core > 0.0 && inside.fibres.is_none() && inside.growth_um.is_none() {
            let reason = "has nothing around it: add inside.fibres or inside.growth_um";
            found.push(Problem::new(at("inside.core"), reason));
        }
        if let Some(size) = inside.growth_um {
            found.positive(&at("inside.growth_um"), size);
        }
        if let Some(c) = &inside.chambers {
            found.positive(&at("inside.chambers.wall_um"), c.wall_um);
            found.within(&at("inside.chambers.turns"), c.turns, 0.0, 30.0);
            found.within(&at("inside.chambers.per_turn"), c.per_turn, 0.0, 200.0);
            if let Some(size) = c.cement_um {
                found.positive(&at("inside.chambers.cement_um"), size);
            }
            if c.per_turn > 0.0 && c.turns <= 0.0 {
                let reason = "partitions follow a spiral: give inside.chambers.turns";
                found.push(Problem::new(at("inside.chambers.per_turn"), reason));
            }
        }
    }

    /// Whether two of its crystals can grow through each other: it takes faces, that go around both.
    pub(crate) fn can_cross(&self) -> bool {
        matches!(self.habit, Habit::Crystal | Habit::Anhedral)
            && self.shape.alignment.is_none()
            && !self.placement.vein
    }

    fn check_twins(&self, crystal: &Crystal, place: &str, found: &mut Problems) {
        let cross = crystal.twinning == Twinning::Cross;
        // An unknown mineral is told already.
        if self.mineral.is_empty() {
            return;
        }
        if self.twins.share.is_some_and(|s| s > 0.0) && crystal.twinning == Twinning::None {
            let reason = format!("'{}' has no twins", self.mineral);
            found.push(Problem::new(format!("{place}.share"), reason));
        }
        if let Some(angle) = self.twins.cross_deg {
            // The cell of the catalogue gives 59 and 89 degrees, where books say 60 and 90: what one writes is said.
            let angles =
                (0..crystal.crosses.len()).map(|k| 10.0 * (crystal.cross_deg(k) / 10.0).round());
            if !cross {
                let reason =
                    format!("'{}' does not grow in crosses: staurolite does", self.mineral);
                found.push(Problem::new(format!("{place}.cross_deg"), reason));
            } else if crystal.nearest_cross(angle).is_none() {
                let angles: Vec<String> = angles.map(|a| a.to_string()).collect();
                let reason = format!(
                    "the crosses of {} are at {} degrees",
                    self.mineral,
                    angles.join(" or ")
                );
                found.push(Problem::new(format!("{place}.cross_deg"), reason));
            }
        }
        let asked = self.twins.cross_deg.is_some() || self.twins.share.is_some_and(|s| s > 0.0);
        if cross && asked && !self.can_cross() {
            found.push(Problem::new(
                place,
                "crosses need whole crystals: habit 'crystal' or 'anhedral', without shape.alignment nor vein",
            ));
        }
    }

    fn check_variety(&self, catalog: &Catalog, place: &str, found: &mut Problems) {
        let Some(asked) = &self.color.variety else { return };
        let known = catalog.varieties(&self.mineral);
        if known.contains(&asked.as_str()) {
            return;
        }
        let mineral = &self.mineral;
        let reason = if known.is_empty() {
            format!("'{mineral}' has only one colour")
        } else {
            format!("'{mineral}' has no such variety: {}", known.join(", "))
        };
        let near = meant(asked, known.into_iter());
        found.push(Problem::new(place, reason).given(asked.as_str()).hint(near));
    }

    fn check_composition(&self, catalog: &Catalog, place: &str, found: &mut Problems) {
        let c = &self.composition;
        found.zero_or_more(&format!("{place}.spread"), c.spread);
        found.finite(&format!("{place}.zoning"), c.zoning);
        let Some(mean) = c.mean else { return };
        let mineral = &self.mineral;
        let range = catalog.composition_range(mineral).ok().flatten();
        let Some((_, [low, high])) = range else {
            found.push(Problem::new(place, format!("'{mineral}' has a fixed composition")));
            return;
        };
        let wanted = catalog.composition_name(mineral);
        if mean.measures.is_some() && mean.measures != wanted {
            let right = NOTATIONS.iter().find(|n| Some(n.1) == wanted);
            let advice = right.map(|n| format!("write {}50 for example", n.0));
            found.push(Problem::new(place, format!("wrong notation for '{mineral}'")).hint(advice));
            return;
        }
        found.within(place, mean.value, low, high);
    }
}
