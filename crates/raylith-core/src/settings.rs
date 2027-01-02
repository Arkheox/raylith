//! Settings of the engine: their defaults, limits and explanations are in `catalog/settings.yml`.

use std::sync::LazyLock;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use yaml_serde::{Mapping, Value};

use crate::color::Illuminant;
use crate::problem::{meant, number_hint, told, Problem, Problems};
use crate::recipe::RockError;

/// The settings shipped with Raylith, with an explanation of each.
pub const DEFAULTS: &str = include_str!("../../../catalog/settings.yml");

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lamp {
    Daylight,
    Halogen,
}

impl Lamp {
    pub fn illuminant(self) -> Illuminant {
        match self {
            Lamp::Daylight => Illuminant::D65,
            Lamp::Halogen => Illuminant::A,
        }
    }
}

macro_rules! settings {
    ($($group:ident: $Group:ident { $($name:ident: $kind:ty,)* })*) => {
        $(
            #[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
            #[serde(deny_unknown_fields)]
            pub struct $Group { $(pub $name: $kind,)* }
        )*

        /// Every value, resolved. Written and read as the difference with the defaults.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Settings { $(pub $group: $Group,)* }

        impl Settings {
            fn from_values(values: &Mapping) -> Result<Self, yaml_serde::Error> {
                let group = |name: &str| values.get(name).cloned().unwrap_or(Value::Null);
                Ok(Self { $($group: yaml_serde::from_value(group(stringify!($group)))?,)* })
            }

            /// All values, group by group.
            pub fn values(&self) -> Mapping {
                let mut out = Mapping::new();
                $(out.insert(
                    stringify!($group).into(),
                    yaml_serde::to_value(&self.$group).expect("plain numbers"),
                );)*
                out
            }
        }
    };
}

settings! {
    precision: Precision {
        largest_fragment_um: f64,
        fragment_crystals: f64,
        fragment_room: f64,
        bands: usize,
        depths: usize,
        bisections: usize,
        zones: usize,
        fill_turns: usize,
        most_grains: f64,
    }
    exposure: Exposure {
        ppl: f64,
        xpl: f64,
        rl: f64,
    }
    light: Light {
        leak: [f64; 3],
        cone: f64,
        lamp: Lamp,
    }
    focus: Focus {
        blur_um: f64,
        acceptance_rad: f64,
        wavelength_nm: f64,
        darkest: f64,
        limits: [f64; 2],
    }
    sensor: Sensor {
        read_noise: f64,
        knee: f64,
    }
    mount: Mount {
        index: f64,
        absorption_per_mm: [f64; 3],
    }
    resin: Resin {
        dust_size_um: f64,
        dust_patch_um: f64,
        dust: f64,
        dust_limits: [f64; 2],
        dust_crowding: f64,
    }
    slide: Slide {
        wedge: f64,
        wedge_scale_um: f64,
        uneven: f64,
        uneven_scale_um: f64,
        rough: [f64; 2],
        rough_scale_um: [f64; 2],
    }
    scratch: Scratch {
        spacing_um: f64,
        width_um: f64,
        fade: f64,
        length_um: f64,
        dark: f64,
        place: [f64; 2],
        least_light: f64,
        by_hardness: [f64; 2],
    }
    reflected: Reflected {
        absorption_per_um: f64,
        pit_patch_um: f64,
        pit_large_um: f64,
        pit_small_um: f64,
        pit_crowding: [f64; 2],
        pit_large: [f64; 2],
        pit_small: [f64; 2],
        pit_light: f64,
        plucked_um: [f64; 2],
        plucked_row_um: [f64; 2],
        plucked_flat: [f64; 2],
        torn_um: [f64; 2],
        torn_scale_um: f64,
        torn_light: f64,
        crack_gain: f64,
        crack_level: f64,
        glow_limits: [f64; 2],
        glow_um: f64,
        glow_color: [f64; 3],
        glow_color_dark: [f64; 3],
        glow_dark_limit: f64,
    }
    contact: Contact {
        closed_um: f64,
        resin_um: [f64; 2],
        chipped: f64,
        dark: f64,
        index_gain: f64,
        index_max: f64,
        resin_edge: f64,
        patch_um: f64,
        open: f64,
        open_limits: [f64; 2],
        grit: f64,
        grit_um: f64,
        stain: f64,
        stain_limits: [f64; 2],
        grit_gain: f64,
        line_um: f64,
        broken: [f64; 2],
        grit_level: f64,
    }
    tint: Tint {
        fragments: [f64; 3],
        streaks: [f64; 3],
        clouds: [f64; 3],
        stains: [f64; 3],
        breaks: [f64; 3],
        cracks: [f64; 3],
        contacts: [f64; 3],
        patches: [[f64; 3]; 2],
    }
    line: Line {
        contrast: [f64; 2],
        width_um: f64,
    }
    cleavage: Cleavage {
        waver_um: f64,
        waver_length: f64,
        jagged: f64,
        jagged_scale_um: f64,
        patch_size: f64,
        patchy: f64,
        patchy_limits: [f64; 2],
        flat_limits: [f64; 2],
        bend: f64,
        bend_length: f64,
        wide_waver_um: f64,
        wide_waver_scale_um: f64,
        wide_strength: f64,
        blend_limits: [f64; 2],
        wide_chance: f64,
        blend: f64,
        wide_slope: f64,
        dash_length: f64,
        dash_min_um: f64,
        open_limits: [f64; 2],
        open_level: f64,
        strength: [f64; 2],
        calm_limits: [f64; 2],
    }
    fracture: Fracture {
        upright_limits: [f64; 2],
        slope: f64,
        width: f64,
        uneven: [f64; 2],
        uneven_um: f64,
        strength: [f64; 2],
        spacing_um: [f64; 2],
        bend: f64,
        bend_rate: f64,
    }
    fluid: Fluid {
        plane_um: [f64; 2],
        bend: f64,
        width_um: f64,
        bubble_um: f64,
        strength: f64,
        limits: [f64; 2],
    }
    gap: Gap {
        patch_um: f64,
        limits: [f64; 2],
        uneven_um: f64,
        uneven: f64,
        least_size: f64,
        most_width: f64,
    }
    flaw: Flaw {
        cross: f64,
        cross_um: f64,
        cross_widening: f64,
        cross_limits: [f64; 2],
        magnetite_um: f64,
        magnetite: f64,
        magnetite_reach: f64,
        magnetite_limits: [f64; 2],
        dash_tilt: f64,
        break_size: f64,
        break_min_um: f64,
        break_bend: f64,
        break_chance: f64,
        break_width_um: f64,
        break_strength: f64,
        break_slope: f64,
        dash_cell_um: [f64; 2],
        dash_patch_um: f64,
        dash_chance: f64,
        dash_half_um: [f64; 2],
        dash_width_um: [f64; 2],
        dash_strength: f64,
        dash_patch_limits: [f64; 2],
        magnetite_core_um: f64,
        dash_taper: f64,
        break_width_range: [f64; 2],
        gulf_count: f64,
        gulf_width: [f64; 2],
        gulf_depth: [f64; 2],
        gulf_bend: [f64; 2],
    }
    strain: Strain {
        wave_size: f64,
        wave_length: f64,
        amount: [f64; 2],
        ripple: f64,
        ripple_rate: f64,
        mottling_um: f64,
    }
    twin: Twin {
        albite_chance: f64,
        lamellar_chance: f64,
        strain_chance: f64,
        cross_chance: f64,
        cross_size: [f64; 2],
        third_chance: f64,
        tartan_um: [f64; 2],
        lamellar_size: [f64; 2],
        width: f64,
        width_limits_um: [f64; 2],
        width_spread: f64,
        fade_size: f64,
        fade: f64,
        waver: f64,
        waver_length: f64,
        split: [f64; 5],
        stop_size: f64,
        stop_level: f64,
        wide_length: f64,
        wide: f64,
        bend_um: f64,
        bend_size: f64,
        pericline_size: f64,
        pericline_level: f64,
        pericline_width: f64,
        carlsbad_offset: [f64; 2],
        tartan_length: [f64; 2],
        tartan_bend: f64,
        tartan_share: f64,
        tartan_patch: f64,
        tartan_plane: [f64; 2],
        tartan_calm: f64,
        strain_spacing: f64,
        strain_present: f64,
        strain_width: f64,
        strain_width_spread: f64,
        strain_second: f64,
        carlsbad_chance: [f64; 2],
        pericline_chance: f64,
        pericline_plane: [f64; 2],
        strain_place: f64,
    }
    exsolution: Exsolution {
        width: [f64; 2],
        crowd: f64,
        crowd_um: f64,
        level: [f64; 2],
    }
    zoning: Zoning {
        rhythm: f64,
        rhythm_rate: f64,
    }
    inclusion: Inclusion {
        size: [f64; 2],
        flat: f64,
        uneven: f64,
        crowd: f64,
        core_uneven: f64,
    }
    myrmekite: Myrmekite {
        patch_um: f64,
        depth_um: f64,
        level: f64,
        bend_um: f64,
        worm_um: f64,
        worm_length_um: f64,
        worm_level: f64,
    }
    replacement: Replacement {
        wobble_rad: f64,
        wave_min_um: f64,
        spot_um: f64,
        limits: [f64; 2],
        share_gain: f64,
        edge: [f64; 2],
        crack_uneven: f64,
        grid_um: f64,
        grid_gain: f64,
        grid_bend: f64,
        grid_rate: f64,
        crack_width: f64,
    }
    halo: Halo {
        darkening: f64,
        radius_um: f64,
        core: f64,
        edge: [f64; 2],
    }
    mica: Mica {
        curl: f64,
        curl_length: f64,
        wedge_radius: f64,
        wedge_blunt: f64,
        frill_um: [f64; 3],
        fray_um: f64,
        frill: f64,
        fray: f64,
        curl_limit: f64,
        thin_edge: f64,
    }
    shape: Shape {
        lobes: f64,
        domain_wobble_rad: f64,
        bump_rate: f64,
        bump: f64,
        chip_flat: f64,
        chip_side: [f64; 2],
        lobe_size: f64,
        rough_size: f64,
        rough_min: f64,
        side_size: f64,
        side_smooth: f64,
        side_limits: [f64; 2],
        size_limit: f64,
        clearance: f64,
        chip_corner: usize,
        domain_bend: f64,
    }
    vein: Vein {
        jog_length: [f64; 2],
        fine_um: f64,
        fine_scale_um: f64,
        jog_um: [f64; 2],
        jog_small: f64,
        jog_slant: f64,
        jog_place: f64,
        branch_size: [f64; 2],
        branch_angle_deg: [f64; 2],
    }
    wrap: Wrap {
        reach: f64,
        least: f64,
    }
    figure: Figure {
        blur: f64,
        dust: usize,
        dust_size: [f64; 2],
        dust_dark: f64,
    }
    drift: Drift {
        size: f64,
        tint: [f64; 3],
        bands: f64,
    }
    cluster: Cluster {
        gap: [f64; 2],
        depth: f64,
    }
    mosaic: Mosaic {
        suture_size: f64,
        suture_min_um: f64,
    }
    glass: Glass {
        index: f64,
        absorption_per_mm: [f64; 3],
    }
    cloud: Cloud {
        streak_patch: f64,
        streak_patch_um: f64,
        patch_stretch: f64,
        patch_fray: f64,
        streak: f64,
        streak_um: [f64; 3],
        patch_um: f64,
        grain: [f64; 2],
        streak_dust_um: f64,
        crowd_um: f64,
        fine_um: f64,
        coarse_um: f64,
        level: f64,
        fine: f64,
        fine_step: f64,
        coarse_steps: [f64; 2],
        offset: f64,
        dense_index: f64,
        dense_gain: f64,
        strength: f64,
        patch_limits: [f64; 2],
        dust: [f64; 2],
        coarse: f64,
        crowding: f64,
    }
    aggregate: Aggregate {
        draws: usize,
        most_layers: usize,
        bend: f64,
        coarse: f64,
        coarse_size: f64,
        mixed_nm: f64,
        uneven: f64,
        cone: f64,
        contact: f64,
    }
    skeleton: Skeleton {
        most_layers: usize,
        lean_deg: f64,
        color: [f64; 3],
        wall: f64,
        growth: f64,
        growth_share: f64,
        growth_spread: f64,
        core: f64,
        core_spread: f64,
        mud: f64,
        mud_um: f64,
        contact: f64,
        contact_um: f64,
        septum: f64,
        septum_bend: f64,
    }
    layers: Layers {
        wave: f64,
        wave_size: f64,
        uneven: f64,
        pinch: f64,
        pinch_size: f64,
    }
    sericite: Sericite {
        patch_um: f64,
        turn_um: f64,
        flake_um: [f64; 3],
        cross_um: [f64; 3],
        bend: f64,
        bend_um: f64,
        density: f64,
        patch_limit: f64,
        max_share: f64,
        thickness_um: [f64; 2],
        index: f64,
        birefringence: f64,
    }
    fragment: Fragment {
        patch_um: f64,
        dust_um: f64,
        strength: f64,
        haze: f64,
        patch: f64,
        dust: f64,
    }
    fold: Fold {
        drift_length: f64,
        drift: f64,
        small_share: f64,
        small_rate: f64,
        drift_height: f64,
    }
    shear: Shear {
        crushed_limits: [f64; 2],
        powder: f64,
        cracks: [f64; 2],
        bend_length: [f64; 2],
        bend: f64,
        swell_length: [f64; 2],
        ragged_um: f64,
        limits: [f64; 2],
        swell: f64,
        splinter_um: [f64; 2],
        splinter_shift_um: f64,
        splinter_turn_deg: f64,
        splinter_edge_um: f64,
        ragged: f64,
    }
    cracks: Cracks {
        width_um: f64,
        patch_limits: [f64; 2],
        patch_um: f64,
        powder: f64,
        powder_limits: [f64; 2],
        powder_um: f64,
        levels: [[f64; 2]; 3],
        bend: f64,
        bend_rate: f64,
        width_range: [f64; 2],
        strength: f64,
        open_limits: [f64; 2],
        open_um: f64,
    }
    breaks: Breaks {
        cell_um: [f64; 3],
        width_um: [[f64; 2]; 3],
        length_share: [[f64; 2]; 3],
        stray_deg: [f64; 3],
        bundled: [f64; 3],
        directions_deg: [f64; 4],
        patch_limits: [f64; 2],
        patch_um: f64,
        waver_um: [f64; 3],
        waver_scale_um: [f64; 3],
        sag: f64,
        open: [f64; 2],
        open_um: f64,
        halo: f64,
        halo_width: f64,
        strength: [f64; 2],
        core: f64,
        net_stretch: f64,
        net_bend: f64,
        net_rate: f64,
        net_width_um: [f64; 2],
        net_open: f64,
        net_open_um: f64,
        net_strength: f64,
        cloud_um: f64,
        grit_um: f64,
        veil: f64,
        cloud: f64,
        cloud_limits: [f64; 2],
        grit: [f64; 2],
        darkest: f64,
        per_cell: [usize; 3],
        net_levels: [[f64; 2]; 2],
        least_open: f64,
    }
    seam: Seam {
        swell_um: f64,
        reach_um: f64,
        swell_limits: [f64; 2],
        min_reach_um: f64,
        core: f64,
        bend: f64,
        bend_rate: f64,
        width_um: [f64; 2],
        knot_um: f64,
        knot: [f64; 2],
        spot: f64,
        spot_limits: [f64; 2],
        spot_um: f64,
        warm_level: f64,
        powder_um: f64,
        powder_limits: [f64; 2],
        veil: f64,
        strength: [f64; 2],
        levels: [[f64; 2]; 2],
        powder: f64,
        least_knot: f64,
    }
    stain: Stain {
        bend: f64,
        bend_rate: f64,
        min_share: f64,
        width_um: f64,
        open_limits: [f64; 2],
        open_um: f64,
        halo: f64,
        halo_um: f64,
        strength: f64,
        patch_limits: [f64; 2],
        patch_um: f64,
        speck_um: f64,
        speck: f64,
        speck_limits: [f64; 2],
        levels: [[f64; 2]; 2],
    }
    patch: Patch {
        spread: f64,
        soft: f64,
        kind_size: f64,
        kind_limits: [f64; 2],
        fibre_um: [f64; 2],
        contrast: f64,
        dust: [f64; 2],
        strength: f64,
        least: f64,
        eaten: f64,
        turn_deg: f64,
        crack_reach: f64,
    }
    measure: Measure {
        crack_level: f64,
        crack_turn_deg: f64,
        least_aspect: f64,
        texture_halfwidth_deg: f64,
        edge_blur_px: f64,
    }
    solid: Solid {
        points: usize,
        crystals: usize,
        smoothing: usize,
    }
}

/// `settings.yml` as read, and its values alone.
struct Shipped {
    entries: Mapping,
    values: Mapping,
    settings: Settings,
}

static SHIPPED: LazyLock<Shipped> = LazyLock::new(|| {
    let entries: Mapping = yaml_serde::from_str(DEFAULTS).expect("settings.yml is valid");
    let mut values = Mapping::new();
    for (group, items) in &entries {
        let items = items.as_mapping().expect("a group of settings");
        let plain: Mapping = items
            .iter()
            .filter(|(name, _)| name.as_str() != Some("about"))
            .map(|(name, item)| (name.clone(), item["value"].clone()))
            .collect();
        values.insert(group.clone(), plain.into());
    }
    let settings = Settings::from_values(&values).expect("settings.yml matches the engine");
    Shipped { entries, values, settings }
});

impl Default for Settings {
    fn default() -> Self {
        SHIPPED.settings.clone()
    }
}

fn names(map: &Mapping) -> impl Iterator<Item = &str> {
    map.keys().filter_map(Value::as_str).filter(|n| *n != "about")
}

/// Checks a value against its default (same shape) and its limits.
fn check(place: &str, value: &Value, model: &Value, item: &Value, found: &mut Problems) {
    let plain = || serde_json::to_value(value).unwrap_or_default();
    let mut wrong = |reason: String, hint| {
        let reason = format!("must be {reason}, got {}", told(&plain()));
        found.push(Problem::new(place, reason).given(plain()).hint(hint));
    };
    if let Some(choices) = item.get("choices").and_then(Value::as_sequence) {
        if !choices.contains(value) {
            let list: Vec<String> = choices.iter().map(text).collect();
            let hint = value.as_str().and_then(|v| meant(v, list.iter().map(String::as_str)));
            wrong(format!("one of {}", list.join(", ")), hint);
        }
        return;
    }
    if let Some(models) = model.as_sequence() {
        let Some(list) = value.as_sequence().filter(|v| v.len() == models.len()) else {
            return wrong(format!("a list of {} values", models.len()), None);
        };
        for (i, (v, m)) in list.iter().zip(models).enumerate() {
            check(&format!("{place}[{i}]"), v, m, item, found);
        }
        return;
    }
    let whole = model.is_u64() || model.is_i64();
    let Some(v) = value.as_f64().filter(|v| v.is_finite() && (!whole || value.is_u64())) else {
        return wrong(
            (if whole { "a whole number" } else { "a number" }).into(),
            number_hint(&plain()),
        );
    };
    let limit = |name: &str| item.get(name).and_then(Value::as_f64);
    if let Some(min) = limit("min").filter(|m| v < *m) {
        wrong(format!("at least {min}"), None);
    } else if let Some(max) = limit("max").filter(|m| v > *m) {
        wrong(format!("at most {max}"), None);
    }
}

/// JSON Schema of a value like `model`, with the limits of its entry.
fn value_schema(model: &Value, item: &Value) -> serde_json::Value {
    if let Some(list) = model.as_sequence() {
        // The parts are alike.
        let inside = list.first().map_or(serde_json::json!({}), |v| value_schema(v, item));
        return serde_json::json!({
            "type": "array", "items": inside, "minItems": list.len(), "maxItems": list.len()
        });
    }
    if let Some(choices) = item.get("choices") {
        return serde_json::json!({ "enum": choices });
    }
    let kind = if model.is_u64() || model.is_i64() { "integer" } else { "number" };
    let mut out = serde_json::json!({ "type": kind });
    for (ours, theirs) in [("min", "minimum"), ("max", "maximum")] {
        if let Some(limit) = item.get(ours).and_then(Value::as_f64) {
            out[theirs] = limit.into();
        }
    }
    out
}

/// JSON Schema of `settings` in a recipe: names, meanings, limits and defaults.
pub(crate) fn schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut groups = serde_json::Map::new();
    for (group, entries) in &SHIPPED.entries {
        let entries = entries.as_mapping().expect("a group");
        let mut inside = serde_json::Map::new();
        for (name, item) in entries.iter().filter(|(name, _)| name.as_str() != Some("about")) {
            let mut entry = value_schema(&item["value"], item);
            entry["description"] = serde_json::json!(item["about"]);
            entry["default"] = serde_json::json!(item["value"]);
            inside.insert(text(name), entry);
        }
        let about = serde_json::json!(entries.get("about"));
        groups.insert(
            text(group),
            serde_json::json!({
                "type": "object", "description": about, "additionalProperties": false, "properties": inside
            }),
        );
    }
    schemars::json_schema!({ "type": "object", "additionalProperties": false, "properties": groups })
}

fn text(value: &Value) -> String {
    yaml_serde::to_string(value).unwrap_or_default().trim().to_owned()
}

impl Settings {
    /// These settings with some values replaced: `changes` holds groups of names.
    pub fn with(&self, changes: &Mapping) -> Result<Self, RockError> {
        Ok(self.merge(changes)?)
    }

    fn merge(&self, changes: &Mapping) -> Result<Self, Problems> {
        let mut values = self.values();
        let mut found = Problems::default();
        for (group, items) in changes {
            let group = group.as_str().unwrap_or_default();
            let place = format!("settings.{group}");
            let Some(entries) = SHIPPED.entries.get(group).and_then(Value::as_mapping) else {
                let near = meant(group, names(&SHIPPED.entries));
                found
                    .push(Problem::new(place, "unknown group of settings").given(group).hint(near));
                continue;
            };
            let Some(items) = items.as_mapping() else {
                found.push(Problem::new(place, "must hold names and values"));
                continue;
            };
            for (name, value) in items {
                let name = name.as_str().unwrap_or_default();
                let place = format!("{place}.{name}");
                let Some(item) = entries.get(name).filter(|_| name != "about") else {
                    let near = meant(name, names(entries));
                    let near = near.or_else(|| {
                        Some(format!(
                            "choose among {}",
                            names(entries).collect::<Vec<_>>().join(", ")
                        ))
                    });
                    found.push(Problem::new(place, "unknown setting").given(name).hint(near));
                    continue;
                };
                let before = found.0.len();
                check(&place, value, &item["value"], item, &mut found);
                let ends = value.as_sequence().map(|v| v.iter().filter_map(Value::as_f64));
                let unsorted = ends.is_some_and(|v| !v.is_sorted_by(|a, b| a < b));
                if name.ends_with("limits") && unsorted && found.0.len() == before {
                    let given = serde_json::to_value(value).unwrap_or_default();
                    let reason = format!("must be in increasing order, got {}", told(&given));
                    found.push(Problem::new(place, reason).given(given));
                }
                values[group][name] = value.clone();
            }
        }
        found.ok()?;
        Self::from_values(&values).map_err(|e| Problem::new("settings", e.to_string()).into())
    }

    /// Everything wrong in `changes`. `place` is where these settings sit in the file.
    pub(crate) fn problems(place: &str, changes: &serde_json::Value) -> Vec<Problem> {
        let Ok(Value::Mapping(changes)) = yaml_serde::to_value(changes) else { return Vec::new() };
        let mut found = Self::default().merge(&changes).err().unwrap_or_default().0;
        for p in &mut found {
            p.place.replace_range(.."settings".len(), place);
        }
        found
    }

    /// What differs from the settings shipped with Raylith.
    pub fn changes(&self) -> Mapping {
        let mut out = Mapping::new();
        for (group, items) in self.values() {
            let shipped = &SHIPPED.values[&group];
            let changed: Mapping = items
                .as_mapping()
                .into_iter()
                .flatten()
                .filter(|(name, value)| shipped[*name] != **value)
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            if !changed.is_empty() {
                out.insert(group, changed.into());
            }
        }
        out
    }

    pub fn is_default(&self) -> bool {
        *self == SHIPPED.settings
    }
}

impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let changes = Mapping::deserialize(deserializer)?;
        Self::default().merge(&changes).map_err(D::Error::custom)
    }
}

impl Serialize for Settings {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.changes().serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Settings, String> {
        yaml_serde::from_str(text).map_err(|e| e.to_string())
    }

    #[test]
    fn defaults_respect_their_own_limits() {
        let defaults = Settings::default();
        assert_eq!(defaults.with(&SHIPPED.values).unwrap(), defaults);
        assert!(defaults.changes().is_empty());
        for (group, items) in &SHIPPED.entries {
            for (name, item) in items.as_mapping().unwrap() {
                let about = if name == "about" { Some(item) } else { item.get("about") };
                assert!(about.is_some_and(Value::is_string), "{group:?} {name:?}");
            }
        }
    }

    #[test]
    fn only_changes_are_written() {
        let text = "light:\n  lamp: halogen\nhalo:\n  radius_um: 25.0\n";
        let changed = read(text).unwrap();
        assert_eq!(changed.light.lamp, Lamp::Halogen);
        assert_eq!(changed.halo.radius_um, 25.0);
        assert_eq!(changed.mount, Settings::default().mount);
        let again = read(&yaml_serde::to_string(&changed).unwrap()).unwrap();
        assert_eq!(again, changed);
        assert_eq!(changed.changes().len(), 2);
    }

    #[test]
    fn mistakes_are_located() {
        for (text, expected) in [
            (
                "halos: { radius_um: 25 }",
                "settings.halos: unknown group of settings, did you mean 'halo'?",
            ),
            ("halo: { radius: 25 }", "settings.halo.radius: unknown setting; choose among"),
            ("halo: { radius_um: wide }", "settings.halo.radius_um must be a number, got 'wide'"),
            ("mount: { index: 0.5 }", "settings.mount.index must be at least 1, got 0.5"),
            ("light: { lamp: candle }", "must be one of daylight, halogen, got 'candle'"),
            ("halo: { edge: 0.5 }", "settings.halo.edge must be a list of 2 values"),
            ("stain: { patch_limits: [0.5, 0.5] }", "must be in increasing order"),
            ("precision: { depths: 2.5 }", "must be a whole number"),
            ("precision: { bands: 40 }", "must be one of 27, 81, got 40"),
        ] {
            let message = read(text).unwrap_err();
            assert!(message.contains(expected), "{message}");
        }
    }
}
