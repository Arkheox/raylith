//! What is wrong in a file: every mistake at once, each with its place, its reason and a way out.
//!
//! The types of a recipe are read by serde, which stops at the first mistake. Only then, the file is walked again along
//! its JSON Schema, made from the same types: each wrong part is noted, then replaced by something harmless so that the
//! rest can be checked too.

use std::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::Serialize;
use serde_json::{json, Map, Value};

/// Longest list of names told in full.
const FEW: usize = 14;
/// A reason that starts so follows the place as a sentence, without a colon.
const VERBS: [&str; 8] = ["must", "needs", "works", "is", "are", "has", "cannot", "holds"];

/// One mistake.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Problem {
    /// The file, when it is known.
    pub file: Option<String>,
    /// Line of the file, from 1.
    pub line: Option<usize>,
    /// Where in the file: `phases[2].size_um`. Empty for the whole file.
    pub place: String,
    pub reason: String,
    /// The value found there.
    pub given: Option<Value>,
    /// What to write instead, when it can be guessed.
    pub hint: Option<String>,
}

impl Problem {
    pub fn new(place: impl Into<String>, reason: impl Into<String>) -> Self {
        Self { place: place.into(), reason: reason.into(), ..Self::default() }
    }

    pub fn given(mut self, value: impl Into<Value>) -> Self {
        self.given = Some(value.into());
        self
    }

    pub fn hint(mut self, hint: Option<String>) -> Self {
        self.hint = hint;
        self
    }

    /// Text that cannot be read at all, or that only the reader of YAML understands.
    pub fn unreadable(e: &yaml_serde::Error) -> Self {
        let mut out = Self::new("", format!("the text cannot be read: {e}"));
        out.line = e.location().map(|l| l.line());
        out
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let verb = VERBS.contains(&self.reason.split(' ').next().unwrap_or_default());
        match (self.place.is_empty(), verb) {
            (true, _) => write!(f, "{}", self.reason)?,
            (false, true) => write!(f, "{} {}", self.place, self.reason)?,
            (false, false) => write!(f, "{}: {}", self.place, self.reason)?,
        }
        if let Some(hint) = &self.hint {
            // A question ends the sentence, an advice starts another.
            let joint = if hint.ends_with('?') { "," } else { ";" };
            write!(f, "{joint} {hint}")?;
        }
        match self.line {
            Some(line) if !self.reason.contains(" at line ") => write!(f, " (line {line})"),
            _ => Ok(()),
        }
    }
}

/// All that is wrong, never empty when it is an error.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Problems(pub Vec<Problem>);

impl std::error::Error for Problems {}

impl From<Problem> for Problems {
    fn from(one: Problem) -> Self {
        Self(vec![one])
    }
}

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let file = self.0.first().and_then(|p| p.file.as_ref());
        let shared = file.filter(|_| self.0.iter().all(|p| p.file.as_ref() == file));
        if let Some(file) = shared {
            write!(f, "{file}: ")?;
        }
        if let [one] = self.0.as_slice() {
            return write!(f, "{one}");
        }
        write!(f, "{} problems", self.0.len())?;
        let mut before = shared;
        for p in &self.0 {
            if p.file.as_ref() != before {
                before = p.file.as_ref();
                write!(f, "\n {}", before.map_or("elsewhere", |file| file.as_str()))?;
            }
            write!(f, "\n  - {p}")?;
        }
        Ok(())
    }
}

impl Problems {
    pub fn ok(self) -> Result<(), Self> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(self)
        }
    }

    pub fn push(&mut self, problem: Problem) {
        self.0.push(problem);
    }

    /// Adds the lines where the places are, and sorts by them.
    pub fn locate(mut self, text: &str) -> Self {
        for p in self.0.iter_mut().filter(|p| p.line.is_none()) {
            p.line = line_of(text, &p.place);
        }
        self.0.sort_by_key(|p| p.line);
        self
    }

    pub fn within(&mut self, place: &str, value: f64, low: f64, high: f64) {
        if !(low..=high).contains(&value) {
            let reason = format!("must be between {low} and {high}, got {value}");
            // 20 for 20 %.
            let share = (low, high) == (0.0, 1.0) && value > 1.0 && value <= 100.0;
            let hint = share.then(|| format!("write {} for {value} %", value / 100.0));
            self.push(Problem::new(place, reason).given(value).hint(hint));
        }
    }

    pub fn positive(&mut self, place: &str, value: f64) {
        if !(value.is_finite() && value > 0.0) {
            self.push(
                Problem::new(place, format!("must be more than 0, got {value}")).given(value),
            );
        }
    }

    pub fn zero_or_more(&mut self, place: &str, value: f64) {
        if !(value.is_finite() && value >= 0.0) {
            self.push(Problem::new(place, format!("must be 0 or more, got {value}")).given(value));
        }
    }

    pub fn finite(&mut self, place: &str, value: f64) {
        if !value.is_finite() {
            self.push(Problem::new(place, format!("must be a number, got {value}")).given(value));
        }
    }
}

/// Number of letters to change, add or remove to go from one word to the other.
fn typos(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let best = (corner + usize::from(x != y)).min(row[j].min(row[j + 1]) + 1);
            corner = row[j + 1];
            row[j + 1] = best;
        }
    }
    row[b.len()]
}

/// The name that was meant, when one is close enough.
pub(crate) fn nearest<'a>(name: &str, names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let most = if name.len() < 3 { 1 } else { 2 };
    names.map(|n| (typos(name, n), n)).min().filter(|(count, _)| *count <= most).map(|(_, n)| n)
}

/// "did you mean ...?" when one of the names is close enough.
pub(crate) fn meant<'a>(name: &str, names: impl Iterator<Item = &'a str>) -> Option<String> {
    nearest(name, names).map(|n| format!("did you mean '{n}'?"))
}

// ---- places

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Key(String),
    Index(usize),
}

/// `phases[2].size_um` in steps.
fn steps(place: &str) -> Vec<Step> {
    let mut out = Vec::new();
    for part in place.split('.').filter(|p| !p.is_empty()) {
        let (name, rest) = part.split_at(part.find('[').unwrap_or(part.len()));
        if !name.is_empty() {
            out.push(Step::Key(name.into()));
        }
        let numbers = rest.split(['[', ']']).filter_map(|n| n.parse().ok());
        out.extend(numbers.map(Step::Index));
    }
    out
}

/// Line of a place in a text, or that of the closest thing around it.
pub fn line_of(text: &str, place: &str) -> Option<usize> {
    let steps = steps(place);
    (1..=steps.len()).rev().find_map(|n| {
        let read = yaml_serde::Deserializer::from_str(text);
        // The reader is stopped on purpose there: its error tells the line.
        Follow(&steps[..n]).deserialize(read).err()?.location().map(|l| l.line())
    })
}

/// Goes down to a place and fails there.
struct Follow<'a>(&'a [Step]);

impl<'de> DeserializeSeed<'de> for Follow<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Follow<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("here")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let Some((Step::Key(name), rest)) = self.0.split_first() else {
            return Err(de::Error::custom("here"));
        };
        while let Some(found) = map.next_key_seed(Named { name, stop: rest.is_empty() })? {
            if found {
                map.next_value_seed(Follow(rest))?;
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<(), A::Error> {
        let Some((Step::Index(index), rest)) = self.0.split_first() else {
            return Err(de::Error::custom("here"));
        };
        for _ in 0..*index {
            if list.next_element::<IgnoredAny>()?.is_none() {
                return Ok(());
            }
        }
        list.next_element_seed(Follow(rest))?;
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(())
    }
}

/// Whether a key is the one looked for; fails there when it is the last step.
struct Named<'a> {
    name: &'a str,
    stop: bool,
}

impl<'de> DeserializeSeed<'de> for Named<'_> {
    type Value = bool;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl Visitor<'_> for Named<'_> {
    type Value = bool;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a name")
    }
    fn visit_str<E: de::Error>(self, key: &str) -> Result<bool, E> {
        if key == self.name && self.stop {
            return Err(E::custom("here"));
        }
        Ok(key == self.name)
    }
}

// ---- walk along the schema

/// What a walk found, and how to make the rest readable.
#[derive(Default)]
pub(crate) struct Walk {
    pub found: Vec<Problem>,
    /// Places whose value is not that of the user any more.
    pub broken: Vec<String>,
    /// Replaces what is there, or removes it.
    mends: Vec<(String, Option<Value>)>,
}

impl Walk {
    fn add(&mut self, other: Self) {
        self.found.extend(other.found);
        self.broken.extend(other.broken);
        self.mends.extend(other.mends);
    }

    fn wrong(&mut self, problem: Problem, mend: Option<Value>) {
        self.broken.push(problem.place.clone());
        self.mends.push((problem.place.clone(), mend));
        self.found.push(problem);
    }

    /// Whether a mistake found in the mended values may only come from the mending.
    pub fn explains(&self, place: &str) -> bool {
        let inside = |long: &str, short: &str| {
            long.strip_prefix(short)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
        };
        self.broken.iter().any(|broken| {
            if inside(place, broken) {
                return true;
            }
            if !inside(broken, place) {
                return false;
            }
            // The sum of the fractions depends on a few names only.
            let phases = place == "phases" || place.ends_with(".phases");
            let last = broken.rsplit(['.', ']']).next().unwrap_or_default();
            let direct = broken[place.len()..].matches(['.', '[']).count() <= 2;
            !phases || (direct && ["", "fraction", "mineral", "rock", "habit"].contains(&last))
        })
    }

    pub fn mend(&self, value: &mut Value) {
        for (place, put) in &self.mends {
            let mut steps = steps(place);
            let Some(last) = steps.pop() else {
                *value = put.clone().unwrap_or_default();
                continue;
            };
            let mut at = Some(&mut *value);
            for step in steps {
                at = at.and_then(|v| match step {
                    Step::Key(name) => v.get_mut(name),
                    Step::Index(i) => v.get_mut(i),
                });
            }
            match (at, last, put) {
                (Some(Value::Object(map)), Step::Key(name), Some(put)) => {
                    map.insert(name, put.clone());
                }
                (Some(Value::Object(map)), Step::Key(name), None) => {
                    map.remove(&name);
                }
                (Some(Value::Array(list)), Step::Index(i), Some(put)) if i < list.len() => {
                    list[i] = put.clone();
                }
                _ => {}
            }
        }
    }
}

/// A value in few words, for a message.
pub(crate) fn told(value: &Value) -> String {
    match value {
        Value::Null => "nothing".into(),
        Value::String(text) => format!("'{text}'"),
        Value::Array(list) if list.iter().any(|v| v.is_array() || v.is_object()) => {
            format!("a list of {}", list.len())
        }
        Value::Array(list) => format!("[{}]", list.iter().map(told).collect::<Vec<_>>().join(", ")),
        Value::Object(_) => "names and values".into(),
        other => other.to_string(),
    }
}

/// How to write a number that was given as a text.
pub fn number_hint(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    let end = text.find(|c: char| !"+-.,0123456789eE".contains(c)).unwrap_or(text.len());
    let (digits, unit) =
        (text[..end].trim_end_matches(['e', 'E']).replace(',', "."), text[end..].trim());
    let number: f64 = digits.parse().ok()?;
    Some(match unit {
        "" if text.contains(',') => format!("write {digits}, with a point"),
        "" => format!("write {digits}, without quotes"),
        "%" => format!("write {} for {number} %", number / 100.0),
        _ => format!("write {digits} alone: its name tells the unit"),
    })
}

/// Checks the value of a name in its own way: `settings` have their own judge.
pub(crate) type Special<'a> = dyn Fn(&str, &Value) -> Vec<Problem> + 'a;

pub(crate) struct Guide<'a> {
    pub root: &'a Value,
    /// Called for the `settings` of a recipe, and of the recipes inside it.
    pub settings: &'a Special<'a>,
    /// Whether a text with a `pattern` can be read.
    pub notation: &'a dyn Fn(&str) -> bool,
    /// Refuses `null` for a group. serde takes a group left empty, but not one that says `null`.
    pub strict: bool,
}

impl Guide<'_> {
    fn resolve<'a>(&'a self, schema: &'a Value) -> &'a Value {
        match schema.get("$ref").and_then(Value::as_str) {
            Some("#") => self.root,
            Some(path) => {
                let found = path.rsplit('/').next().and_then(|name| self.root["$defs"].get(name));
                self.resolve(found.unwrap_or(&Value::Null))
            }
            None => schema,
        }
    }

    /// The forms that a value may take, one by one.
    fn forms<'a>(&'a self, schema: &'a Value) -> Vec<&'a Value> {
        let schema = self.resolve(schema);
        match schema.get("anyOf").or_else(|| schema.get("oneOf")).and_then(Value::as_array) {
            Some(list) => list.iter().flat_map(|s| self.forms(s)).collect(),
            None => vec![schema],
        }
    }

    fn kinds(schema: &Value) -> Vec<&str> {
        match &schema["type"] {
            Value::String(one) => vec![one],
            Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        }
    }

    /// Names or values among which to choose.
    fn choices(schema: &Value) -> Option<Vec<&Value>> {
        let list = schema["enum"].as_array().map(|list| list.iter().collect());
        list.or_else(|| schema.get("const").map(|one| vec![one]))
    }

    fn fits(&self, schema: &Value, value: &Value) -> bool {
        if let Some(choices) = Self::choices(schema) {
            return choices.iter().any(|c| c.is_string() == value.is_string());
        }
        let kinds = Self::kinds(schema);
        kinds.is_empty()
            || kinds.iter().any(|kind| match *kind {
                "number" => value.is_number(),
                "integer" => value.is_i64() || value.is_u64(),
                "string" => value.is_string(),
                "boolean" => value.is_boolean(),
                // An empty place holds nothing: missing names are told one by one.
                "array" => value.is_array() || (value.is_null() && !self.strict),
                "object" => value.is_object() || (value.is_null() && !self.strict),
                _ => value.is_null(),
            })
    }

    fn told(schema: &Value) -> String {
        if let Some(title) = schema["title"].as_str() {
            return title.into();
        }
        if let Some(choices) = Self::choices(schema) {
            let names: Vec<_> = choices.iter().map(|c| told(c)).collect();
            return if names.len() > FEW { "a known name".into() } else { names.join(" or ") };
        }
        let kinds: Vec<_> = Self::kinds(schema)
            .iter()
            .filter(|k| **k != "null")
            .map(|kind| match *kind {
                "number" => "a number".into(),
                "integer" => "a whole number".into(),
                "string" => "a text".into(),
                "boolean" => "true or false".into(),
                "array" => match schema["minItems"].as_u64().filter(|n| *n > 1) {
                    Some(n) => format!("a list of {n} values"),
                    None => "a list".into(),
                },
                _ => String::from("names and values"),
            })
            .collect();
        kinds.join(" or ")
    }

    /// Something harmless that can be read there.
    fn harmless(&self, schema: &Value) -> Value {
        let forms = self.forms(schema);
        let Some(form) = forms.first() else { return Value::Null };
        if let Some(choices) = Self::choices(form) {
            return choices[0].clone();
        }
        match Self::kinds(form).first().copied() {
            Some("number" | "integer") => json!(1),
            Some("string") => json!("x"),
            Some("boolean") => json!(false),
            Some("array") => {
                let count = form["minItems"].as_u64().unwrap_or(0) as usize;
                Value::Array(vec![self.harmless(&form["items"]); count])
            }
            Some("object") => {
                let names =
                    form["required"].as_array().into_iter().flatten().filter_map(Value::as_str);
                names
                    .map(|n| (n.to_owned(), self.harmless(&form["properties"][n])))
                    .collect::<Map<_, _>>()
                    .into()
            }
            _ => Value::Null,
        }
    }

    /// Everything in `value` that its schema refuses, except the limits of numbers: the engine checks those.
    pub fn walk(&self, schema: &Value, value: &Value, place: &str, needed: bool) -> Walk {
        let mut out = Walk::default();
        let mend = || needed.then(|| self.harmless(schema));
        let forms = self.forms(schema);
        let fitting: Vec<_> = forms.iter().filter(|f| self.fits(f, value)).collect();
        if fitting.is_empty() {
            let mut kinds: Vec<_> =
                forms.iter().map(|f| Self::told(f)).filter(|k| !k.is_empty()).collect();
            kinds.dedup();
            let numbers = kinds.iter().any(|k| k.contains("number"));
            let hint = match value.as_str() {
                _ if value.is_null() && !needed => Some("remove this line".into()),
                Some("yes" | "on") if kinds.iter().any(|k| k.contains("true")) => {
                    Some("write true".into())
                }
                Some("no" | "off") if kinds.iter().any(|k| k.contains("true")) => {
                    Some("write false".into())
                }
                _ => number_hint(value).filter(|_| numbers),
            };
            let reason = format!("must be {}, got {}", kinds.join(" or "), told(value));
            out.wrong(Problem::new(place, reason).given(value.clone()).hint(hint), mend());
            return out;
        }
        let names: Vec<_> = fitting.iter().filter_map(|f| Self::choices(f)).flatten().collect();
        if names.contains(&value) {
            return out;
        }
        let mut tried: Vec<Walk> = fitting
            .iter()
            .filter(|f| Self::choices(f).is_none())
            .map(|form| self.walk_form(form, value, place, needed))
            .collect();
        if tried.is_empty() {
            let list: Vec<_> =
                names.iter().map(|n| n.as_str().map_or(n.to_string(), str::to_owned)).collect();
            let hint = value.as_str().and_then(|v| meant(v, list.iter().map(String::as_str)));
            let others: Vec<_> = forms
                .iter()
                .filter(|f| Self::choices(f).is_none())
                .map(|f| Self::told(f))
                .collect();
            let number = others.iter().any(|k| k.contains("number"));
            let hint = hint.or_else(|| number_hint(value).filter(|_| number));
            let reason = if number {
                let names: Vec<_> = names.iter().map(|n| told(n)).collect();
                format!(
                    "must be {} or {}, got {}",
                    others.join(" or "),
                    names.join(" or "),
                    told(value)
                )
            } else if list.len() > FEW {
                format!("unknown name {}", told(value))
            } else {
                format!("must be one of {}, got {}", list.join(", "), told(value))
            };
            out.wrong(Problem::new(place, reason).given(value.clone()).hint(hint), mend());
            return out;
        }
        tried.sort_by_key(|walk| walk.found.len());
        tried.swap_remove(0)
    }

    fn walk_form(&self, form: &Value, value: &Value, place: &str, needed: bool) -> Walk {
        let mut out = Walk::default();
        let kinds = Self::kinds(form);
        if form.get("pattern").is_some()
            && !value.as_str().is_some_and(|text| (self.notation)(text))
        {
            let hint = number_hint(value);
            let reason = format!("must be a number or {}, got {}", Self::told(form), told(value));
            out.wrong(
                Problem::new(place, reason).given(value.clone()).hint(hint),
                needed.then(|| self.harmless(form)),
            );
        } else if value.is_null() && !kinds.contains(&"null") {
            // Read as an empty list or an empty group.
            let empty = if kinds.contains(&"array") { json!([]) } else { json!({}) };
            out.mends.push((place.into(), Some(empty.clone())));
            out.add(self.walk_form(form, &empty, place, needed));
        } else if let Value::Array(list) = value {
            let count = |name: &str| form[name].as_u64().map(|n| n as usize);
            let (least, most) =
                (count("minItems").unwrap_or(0), count("maxItems").unwrap_or(usize::MAX));
            if !(least..=most).contains(&list.len()) {
                let reason = format!("must be {}, got {}", Self::told(form), list.len());
                out.wrong(
                    Problem::new(place, reason).given(value.clone()),
                    needed.then(|| self.harmless(form)),
                );
                return out;
            }
            for (i, v) in list.iter().enumerate() {
                out.add(self.walk(&form["items"], v, &format!("{place}[{i}]"), true));
            }
        } else if let Value::Object(map) = value {
            self.walk_names(form, map, place, &mut out);
        }
        out
    }

    fn walk_names(&self, form: &Value, map: &Map<String, Value>, place: &str, out: &mut Walk) {
        let empty = Map::new();
        let known = form["properties"].as_object().unwrap_or(&empty);
        let needed: Vec<&str> =
            form["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let at =
            |name: &str| if place.is_empty() { name.to_owned() } else { format!("{place}.{name}") };
        let rock = std::ptr::eq(form, self.root);
        let mut meant = Vec::new();
        for (name, value) in map {
            let here = at(name);
            if rock && name == "settings" && value.is_object() {
                let found = (self.settings)(&here, value);
                if !found.is_empty() {
                    out.mends.push((here, None));
                    out.found.extend(found);
                }
            } else if let Some(schema) = known.get(name) {
                out.add(self.walk(schema, value, &here, needed.contains(&name.as_str())));
            } else if form["additionalProperties"].is_object() {
                out.add(self.walk(&form["additionalProperties"], value, &here, false));
            } else if form["additionalProperties"] == json!(false) {
                let near = nearest(
                    name,
                    known.keys().map(String::as_str).filter(|n| !map.contains_key(*n)),
                );
                // Known one level down: `clouding` belongs to `alteration`.
                let deeper = || {
                    known.iter().find_map(|(group, schema)| {
                        let inside =
                            self.forms(schema).iter().any(|f| f["properties"].get(name).is_some());
                        inside.then(|| format!("it goes in '{group}'"))
                    })
                };
                let list = || {
                    let names: Vec<_> = known.keys().map(String::as_str).collect();
                    (names.len() <= FEW).then(|| format!("choose among {}", names.join(", ")))
                };
                // `{ fraction: 0,3 }` is read as two names.
                let comma = name.bytes().all(|c| c.is_ascii_digit());
                let hint = if comma {
                    Some("write decimals with a point, not a comma".to_owned())
                } else {
                    near.map(|n| format!("did you mean '{n}'?")).or_else(deeper).or_else(list)
                };
                if let Some(near) = near {
                    out.broken.push(at(near));
                    meant.push(near);
                }
                out.mends.push((here.clone(), None));
                out.found.push(Problem::new(here, "unknown name").given(name.as_str()).hint(hint));
            }
        }
        for name in needed.into_iter().filter(|n| !map.contains_key(*n)) {
            let here = at(name);
            out.broken.push(here.clone());
            out.mends.push((here.clone(), Some(self.harmless(&known[name]))));
            if !meant.contains(&name) {
                out.found.push(Problem::new(here, "is missing"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_have_a_line() {
        let text = "name: a\nmosaic:\n  size_um: 3\nphases:\n  - { mineral: quartz,\n      fraction: 2 }\n  - mineral: x\n";
        for (place, line) in [
            ("name", 1),
            ("mosaic", 2),
            ("mosaic.size_um", 3),
            ("mosaic.flat", 2),
            ("phases", 4),
            ("phases[0]", 5),
            ("phases[0].fraction", 6),
            ("phases[1].mineral", 7),
            ("phases[1].shape.stretch[2]", 7),
        ] {
            assert_eq!(line_of(text, place), Some(line), "{place}");
        }
        assert_eq!(line_of(text, ""), None);
    }

    #[test]
    fn numbers_written_as_texts_are_explained() {
        for (text, hint) in [
            ("300", "write 300, without quotes"),
            ("0,5", "write 0.5, with a point"),
            ("300 um", "write 300 alone: its name tells the unit"),
            ("20%", "write 0.2 for 20 %"),
        ] {
            assert_eq!(number_hint(&json!(text)).as_deref(), Some(hint));
        }
        assert_eq!(number_hint(&json!("large")), None);
    }
}
