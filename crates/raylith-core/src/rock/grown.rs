//! Light and dark layers of a rock, and grains with a structure of their own: coated grains, shells, chambers.

use std::f64::consts::{PI, TAU};

use super::{Grain, Material, State};
use crate::math::*;
use crate::recipe::{self, Chambers, Fibres};
use crate::settings::Settings;

/// Layers of a foliated rock, before it was folded.
#[derive(Clone, Debug)]
pub struct Layers {
    spacing: f64,
    share: f64,
    /// Direction of the foliation in the image.
    along: [f64; 2],
    set: crate::settings::Layers,
    seed: u64,
}

impl Layers {
    pub fn new(asked: &recipe::Layers, tilt: f64, set: &Settings, seed: u64) -> Self {
        let (s, c) = tilt.sin_cos();
        let (spacing, share) = (asked.spacing_um, asked.share);
        Self { spacing, share, along: [c, s], set: set.layers.clone(), seed: hash(seed ^ 0x1A4E) }
    }

    /// Whether a point is in a dark layer.
    pub fn is_dark(&self, p: Vec3) -> bool {
        let set = &self.set;
        let [c, s] = self.along;
        let [x, y, z] = [p[0] * c + p[1] * s, p[1] * c - p[0] * s, p[2]].map(|v| v / self.spacing);
        let at = |size: f64| [x / size, y / size, z / size];
        let u = y + set.wave * noise(at(set.wave_size), self.seed) + unit(self.seed);
        let own = hash(self.seed ^ u.floor() as i64 as u64);
        // Each layer has its thickness and its place, and pinches out here and there.
        let uneven = 1.0 + set.uneven * (2.0 * unit(own) - 1.0);
        let [x, _, z] = at(set.pinch_size);
        let pinch = 1.0 + set.pinch * noise([x, 0.5, z], own);
        let wide = (self.share * uneven * pinch).clamp(0.0, 1.0);
        let start = unit(hash(own)) * (1.0 - wide);
        let within = u - u.floor() - start;
        (0.0..wide).contains(&within)
    }

    /// Chance that a crystal starts at a point: `layering` is 1 for those of the dark layers, -1 for those of the
    /// light ones, 0 for those found anywhere.
    pub fn welcome(&self, p: Vec3, layering: f64) -> f64 {
        if layering == 0.0 {
            return 1.0;
        }
        if self.is_dark(p) == (layering > 0.0) {
            1.0
        } else {
            1.0 - layering.abs()
        }
    }
}

/// What a grain is made of at a point.
enum Part {
    /// Crystals set side by side.
    Fibres,
    /// Crystals without order, as fine as mud.
    Mud,
    /// Cement of a chamber.
    Cement(f64),
}

impl Material {
    /// Whether its grains have a structure that depends on the place.
    pub(crate) fn is_grown(&self) -> bool {
        let inside = &self.phase.inside;
        self.is_aggregate()
            && (inside.fibres.is_some() || inside.growth_um.is_some() || inside.chambers.is_some())
    }

    /// Grown of fibres alone, such as an ooid: no chambers filled with clear crystals.
    pub(crate) fn is_fibrous(&self) -> bool {
        self.is_grown()
            && self.phase.inside.fibres.is_some()
            && self.phase.inside.chambers.is_none()
    }

    /// Same as [`Material::crumbs`] for such a grain, whose centre is known.
    pub(crate) fn built(
        &self,
        grain: &Grain,
        at: [f64; 2],
        [z0, z1]: [f64; 2],
    ) -> Vec<(State, f64)> {
        let (set, inside) = (&self.set.skeleton, &self.phase.inside);
        let Some(optics) = &self.optics else { return Vec::new() };
        let size = inside.aggregate_um.unwrap_or(1.0);
        let count = ((z1 - z0) / size).ceil().clamp(1.0, set.most_layers as f64);
        let step = (z1 - z0) / count;
        let wide = (self.phase.shape.shortest_axis() + 1) % 3;
        // Slightly off the axis, so that no point of the grain has its slope that way exactly.
        let across = grain.outline_rotation().map(|row| row[wide] + 1e-6 * row[(wide + 1) % 3]);
        let axes = self.crystal.optical_axes(self.phase.composition.value());
        let mut out: Vec<(State, f64)> = Vec::with_capacity(count as usize);
        // Crystal of cement that the light is still in.
        let mut still = None;
        for k in 0..count as u64 {
            let p = [at[0], at[1], z0 + (k as f64 + 0.5) * step];
            let (part, normal, dark) = self.part(grain, p);
            let fine = |scale: f64| {
                let cell = p.map(|v| (v / scale).floor() as i64);
                hash_cell(cell, grain.seed)
            };
            let any = |h: u64| {
                let mut state = self.crumbs[(h % self.crumbs.len() as u64) as usize];
                state.angle = (unit(hash(h)) * PI) as f32;
                state
            };
            let before = still.take();
            let (mut state, mut dark) = match part {
                Part::Fibres => {
                    let mut rng = Rng::new(nearest_cell(p.map(|v| v / size), grain.seed).3);
                    let axis = match inside.fibres.unwrap_or(Fibres::Across) {
                        Fibres::Across => normal,
                        // One direction for the whole grain, bent with its layers.
                        Fibres::Along => normalize(cross(normal, across)),
                    };
                    let lean = rotation(rng.direction(), set.lean_deg.to_radians() * rng.normal());
                    let axis = apply(&lean, axis);
                    let other = if axis[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                    let u = normalize(cross(other, axis));
                    let turn = from_columns(u, cross(axis, u), axis);
                    (State::new(optics, &mul(&turn, &axes)), dark)
                }
                Part::Mud => {
                    // Several crystals on the way: their path differences add up as the steps of a random walk.
                    let mut state = any(fine(size.min(set.mud_um)));
                    let together = (step / size.min(set.mud_um)).max(1.0).sqrt() as f32;
                    let mean = 0.5 * (state.n_slow + state.n_fast);
                    let half = 0.5 * (state.n_slow - state.n_fast) / together;
                    (state.n_slow, state.n_fast) = (mean + half, mean - half);
                    (state, dark)
                }
                Part::Cement(cement) => {
                    let (edge, _, _, cell) = nearest_cell(p.map(|v| v / cement), grain.seed);
                    let line = 1.0 - smoothstep(0.0, set.contact_um, edge * cement);
                    still = Some(cell);
                    (any(cell), dark + set.contact * line)
                }
            };
            dark = dark.max(0.0);
            for (j, color) in set.color.iter().enumerate() {
                state.absorption_slow[j] += (dark * color) as f32;
                state.absorption_fast[j] += (dark * color) as f32;
            }
            // One crystal is one layer: its rays keep their delays from one place looked at to the next.
            match out.last_mut() {
                Some((whole, long)) if still.is_some() && still == before => {
                    let share = (step / (*long + step)) as f32;
                    for j in 0..3 {
                        let more = state.absorption_slow[j] - whole.absorption_slow[j];
                        whole.absorption_slow[j] += share * more;
                        let more = state.absorption_fast[j] - whole.absorption_fast[j];
                        whole.absorption_fast[j] += share * more;
                    }
                    *long += step;
                }
                _ => out.push((state, step)),
            }
        }
        out
    }

    /// What is at a point, the direction across the layers there, and how dark it is.
    fn part(&self, grain: &Grain, p: Vec3) -> (Part, Vec3, f64) {
        let (set, inside) = (&self.set.skeleton, &self.phase.inside);
        let stretch = self.phase.shape.stretch;
        let q = grain.to_outline(grain.to_crystal(p));
        let depth = self.depth_in(q, grain).max(1e-6);
        // Across the layers: the slope of the ellipsoid, and that of the bow.
        let mut slope: Vec3 = std::array::from_fn(|k| q[k] / (stretch[k] * stretch[k]));
        if let Some((thin, bow)) = grain.bow {
            let raw = grain.flat_outline(grain.to_crystal(p));
            for k in (0..3).filter(|&k| k != thin) {
                slope[k] += slope[thin] * 2.0 * bow * raw[k];
            }
        }
        let normal = apply(&grain.outline_rotation(), normalize(slope));
        let out = |part: Part, dark: f64| (part, normal, dark);
        let narrow = 0.5 * grain.size_um * stretch.iter().copied().fold(f64::MAX, f64::min);
        let own = |k: u64| unit(hash(grain.seed ^ (0x5CE1 + k)));
        let core = inside.core * (1.0 + set.core_spread * (2.0 * own(0) - 1.0));
        if depth < core {
            return out(Part::Mud, set.core);
        }
        if let Some(chambers) = &inside.chambers {
            let radius = dot(q, q).sqrt() / depth;
            if !self.is_wall(chambers, q, depth, radius) {
                return match chambers.cement_um {
                    Some(size) => out(Part::Cement(size), 0.0),
                    None => out(Part::Mud, set.mud),
                };
            }
        }
        let mut dark = set.wall;
        if let Some(growth) = inside.growth_um {
            let place = depth * narrow / growth;
            let ring = hash(grain.seed ^ place.floor() as u64);
            let wide = set.growth_share * (1.0 + set.growth_spread * (2.0 * unit(ring) - 1.0));
            if place - place.floor() < wide {
                dark += set.growth * (0.5 + unit(hash(ring)));
            }
        }
        out(if inside.fibres.is_some() { Part::Fibres } else { Part::Mud }, dark)
    }

    /// Whether a point is in a wall between chambers wound in a spiral, or around a hollow. `q` is in the frame of the
    /// outline, `radius` the distance from the centre to the edge that way.
    fn is_wall(&self, c: &Chambers, q: Vec3, depth: f64, radius: f64) -> bool {
        if (1.0 - depth) * radius < c.wall_um {
            return true;
        }
        if c.turns <= 0.0 {
            return false;
        }
        let set = &self.set.skeleton;
        let stretch = self.phase.shape.stretch;
        let thin = (0..3).min_by(|&a, &b| stretch[a].total_cmp(&stretch[b])).unwrap_or(1);
        let (a, b) = ((thin + 1) % 3, (thin + 2) % 3);
        let around = (q[b] / stretch[b]).atan2(q[a] / stretch[a]) / TAU + 0.5;
        let place = depth * c.turns - around;
        let (turn, within) = (place.floor(), place - place.floor());
        if turn < 0.0 {
            return false;
        }
        if (1.0 - within) * radius / c.turns < c.wall_um {
            return true;
        }
        if c.per_turn <= 0.0 {
            return false;
        }
        // Chambers keep about the same length: more of them in the outer turns. Their walls lean back.
        let wound = turn + around - set.septum_bend * within * within / c.per_turn;
        let number = 0.5 * c.per_turn * wound * wound / c.turns;
        let length = TAU * q[a].hypot(q[b]) / (c.per_turn * wound / c.turns).max(1e-6);
        (number - number.round()).abs() * length < 0.5 * set.septum * c.wall_um
    }
}
