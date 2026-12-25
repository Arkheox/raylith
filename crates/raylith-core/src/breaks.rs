//! Long breaks of a brittle rock: nearly straight, they run through several grains and gather in
//! bundles of finer ones.

use std::sync::Arc;

use crate::math::*;
use crate::settings::Settings;

/// One size of breaks. Each cell of a square grid holds a few.
struct Family {
    cell_um: f64,
    per_cell: u64,
    width_um: [f64; 2],
    /// Half length, relative to the cell.
    half: [f64; 2],
    /// How far they stray from the main directions, degrees.
    stray_deg: f64,
    /// 0 for breaks found everywhere, 1 for those kept to the bundles.
    bundled: f64,
}

const SIZES: usize = 3;

impl Family {
    fn new(set: &Settings, size: usize) -> Self {
        let b = &set.breaks;
        Self {
            cell_um: b.cell_um[size],
            per_cell: b.per_cell[size] as u64,
            width_um: b.width_um[size],
            half: b.length_share[size],
            stray_deg: b.stray_deg[size],
            bundled: b.bundled[size],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Breaks {
    amount: f64,
    seed: u64,
    set: Arc<Settings>,
}

impl Breaks {
    /// `None` when `amount` is zero; 1 is a heavily broken rock.
    pub fn new(amount: f64, seed: u64, set: Arc<Settings>) -> Option<Self> {
        (amount > 0.0).then_some(Self { amount, seed: seed ^ 0xB4EA, set })
    }

    /// How crowded breaks are around a point, 0..1.
    fn crowd(&self, x: f64, y: f64) -> f64 {
        let set = &self.set;
        smoothstep(
            set.breaks.patch_limits[0],
            set.breaks.patch_limits[1],
            fractal([x / set.breaks.patch_um, y / set.breaks.patch_um, 0.5], 2, self.seed ^ 0xC0),
        )
    }

    /// Calls `found` with the distance to the axis, the local width and a hash of each break that
    /// passes near the point.
    fn near(&self, x: f64, y: f64, families: usize, mut found: impl FnMut(f64, f64, u64)) {
        let set = &self.set;
        let first = 180.0 * unit(hash(self.seed ^ 0xD1));
        // Breaks waver slightly, all together where they are close.
        let shift = |k: u64| {
            set.breaks.waver_um[0]
                * noise(
                    [x / set.breaks.waver_scale_um[0], y / set.breaks.waver_scale_um[0], 0.5],
                    self.seed ^ (0xD1 + k),
                )
                + set.breaks.waver_um[1]
                    * noise(
                        [x / set.breaks.waver_scale_um[1], y / set.breaks.waver_scale_um[1], 0.5],
                        self.seed ^ (0xD3 + k),
                    )
                + set.breaks.waver_um[2]
                    * noise(
                        [x / set.breaks.waver_scale_um[2], y / set.breaks.waver_scale_um[2], 0.5],
                        self.seed ^ (0xD5 + k),
                    )
        };
        let (x, y) = (x + shift(0), y + shift(1));
        for k in 0..families {
            let f = Family::new(set, k);
            let seed = self.seed ^ (0xE0 + k as u64);
            let home = [x, y].map(|v| (v / f.cell_um).floor() as i64);
            for i in -1..=1 {
                for j in -1..=1 {
                    let cell = [home[0] + i, home[1] + j];
                    for n in 0..f.per_cell {
                        let h = hash_cell([cell[0], cell[1], n as i64], seed);
                        let draw = |m: u64| unit(hash(h ^ m));
                        let cx = (cell[0] as f64 + draw(1)) * f.cell_um;
                        let cy = (cell[1] as f64 + draw(2)) * f.cell_um;
                        let (dx, dy) = (x - cx, y - cy);
                        // Never longer than what the nine cells can see.
                        let half = f.cell_um * (f.half[0] + (f.half[1] - f.half[0]) * draw(3));
                        if dx * dx + dy * dy > 1.1 * half * half {
                            continue;
                        }
                        let main = set.breaks.directions_deg[(4.0 * draw(4)) as usize % 4];
                        let angle = first + main + f.stray_deg * (2.0 * draw(5) - 1.0);
                        let (s, c) = angle.to_radians().sin_cos();
                        let (along, across) = (dx * c + dy * s, dy * c - dx * s);
                        // A gentle arc, up to a fifteenth of the length.
                        let sag = set.breaks.sag * half * (2.0 * draw(6) - 1.0);
                        let u = along / half;
                        let distance = (across - sag * u * u).abs();
                        let width = f.width_um[0] + (f.width_um[1] - f.width_um[0]) * draw(7);
                        if u.abs() >= 1.0 || distance > 12.0 * width {
                            continue;
                        }
                        let crowd = 1.0 - f.bundled * (1.0 - self.crowd(cx, cy));
                        if draw(8) < self.amount * crowd {
                            // They thin out towards their tips.
                            found(distance, width * (1.0 - u * u).sqrt(), h);
                        }
                    }
                }
            }
        }
    }

    /// Optical density of the dark filling, and the part of it that lies in the breaks themselves.
    pub fn darkness(&self, x: f64, y: f64, step_um: f64) -> (f64, f64) {
        let set = &self.set;
        let (mut density, mut cracked) = (0.0f64, 0.0f64);
        self.near(x, y, SIZES, |distance, width, name| {
            // A break thinner than a sample darkens it in proportion.
            let seen = width.max(1.4 * step_um);
            let core = (1.5 - 2.0 * distance / seen).clamp(0.0, 1.0) * width / seen;
            // Open in places, nearly closed in others.
            let open = set.breaks.open[0]
                + set.breaks.open[1]
                    * noise([x / set.breaks.open_um, y / set.breaks.open_um, 0.5], name);
            // Oxides stain both sides a little.
            let halo = set.breaks.halo * (-distance / (set.breaks.halo_width * width)).exp();
            let strength = set.breaks.strength[0] + set.breaks.strength[1] * unit(hash(name ^ 11));
            cracked += strength * (set.breaks.core * core * open.max(set.breaks.least_open));
            density += strength * (set.breaks.core * core * open.max(set.breaks.least_open) + halo);
        });
        // Between them, a fine net of short breaks, longer in the main direction, and brown dust.
        let crowd = self.amount * self.crowd(x, y);
        if crowd > 0.0 {
            let (s, c) = (180.0 * unit(hash(self.seed ^ 0xD1))).to_radians().sin_cos();
            for (k, [scale, chance]) in set.breaks.net_levels.into_iter().enumerate() {
                let seed = self.seed ^ (0xF0 + k as u64);
                let q = [(x * c + y * s) / set.breaks.net_stretch, y * c - x * s, 0.5 * scale];
                let bent: Vec3 = std::array::from_fn(|i| {
                    q[i] / scale
                        + set.breaks.net_bend
                            * fractal(
                                q.map(|v| set.breaks.net_rate * v / scale),
                                3,
                                seed ^ i as u64,
                            )
                });
                let (distance, _, name) = nearest_edge(bent, seed ^ 0xA);
                if unit(name) < chance * crowd {
                    let width =
                        set.breaks.net_width_um[0] + set.breaks.net_width_um[1] * unit(hash(name));
                    let seen = width.max(1.4 * step_um);
                    let core = (1.5 - 2.0 * distance * scale / seen).clamp(0.0, 1.0) * width / seen;
                    let open = set.breaks.net_open
                        + noise(
                            [x / set.breaks.net_open_um, y / set.breaks.net_open_um, 0.5],
                            name,
                        );
                    cracked += set.breaks.net_strength * core * open.max(0.0);
                    density += set.breaks.net_strength * core * open.max(0.0);
                }
            }
            let cloud = fractal(
                [x / set.breaks.cloud_um, y / set.breaks.cloud_um, 0.5],
                3,
                self.seed ^ 0xC4,
            );
            let grit =
                noise([x / set.breaks.grit_um, y / set.breaks.grit_um, 0.5], self.seed ^ 0xC5);
            density += crowd
                * (set.breaks.veil
                    + set.breaks.cloud
                        * smoothstep(
                            set.breaks.cloud_limits[0],
                            set.breaks.cloud_limits[1],
                            cloud,
                        )
                        * (set.breaks.grit[0] + set.breaks.grit[1] * grit));
        }
        (density.min(set.breaks.darkest), cracked.min(set.breaks.darkest))
    }

    /// Distance to the wall of the nearest of the wider breaks, or a large number.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        let mut least = f64::MAX;
        self.near(x, y, 2, |distance, width, _| {
            least = least.min((distance - 0.5 * width).max(0.0));
        });
        least
    }

    /// Whether the point lies within `reach_um` of the wall of one of the wider breaks.
    pub fn beside(&self, x: f64, y: f64, reach_um: f64) -> bool {
        let mut beside = false;
        self.near(x, y, 2, |distance, width, name| {
            let reach = reach_um * 2.0 * unit(hash(name ^ 13));
            beside |= distance < 0.5 * width + reach;
        });
        beside
    }
}

/// Short parallel dashes that follow one plane of a crystal, whose trace in the section is `along`.
pub fn dashes(set: &Settings, x: f64, y: f64, along: [f64; 2], step_um: f64, seed: u64) -> f64 {
    let u = x * along[0] + y * along[1];
    let v = y * along[0] - x * along[1];
    let (long, short) = (set.flaw.dash_cell_um[0], set.flaw.dash_cell_um[1]);
    let home = [(u / long).floor() as i64, (v / short).floor() as i64];
    let mut density = 0.0;
    for i in -1..=1 {
        for j in -1..=1 {
            let cell = [home[0] + i, home[1] + j, 3];
            let h = hash_cell(cell, seed);
            let draw = |m: u64| unit(hash(h ^ m));
            let cu = (cell[0] as f64 + draw(1)) * long;
            let cv = (cell[1] as f64 + draw(2)) * short;
            let zone =
                noise([cu / set.flaw.dash_patch_um, cv / set.flaw.dash_patch_um, 0.5], seed ^ 5);
            if draw(3)
                > set.flaw.dash_chance
                    * smoothstep(set.flaw.dash_patch_limits[0], set.flaw.dash_patch_limits[1], zone)
            {
                continue;
            }
            let half = set.flaw.dash_half_um[0] + set.flaw.dash_half_um[1] * draw(4) * draw(4);
            let width = set.flaw.dash_width_um[0] + set.flaw.dash_width_um[1] * draw(5);
            let seen = f64::max(width, step_um);
            let end = smoothstep(half, set.flaw.dash_taper * half, (u - cu).abs());
            let core = (1.5 - 2.0 * (v - cv).abs() / seen).clamp(0.0, 1.0);
            density += set.flaw.dash_strength * end * core * width / seen;
        }
    }
    density
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_grow_with_the_amount_and_never_with_the_grid() {
        let mean = |amount: f64, shift: f64| {
            let breaks = Breaks::new(amount, 3, Arc::default()).unwrap();
            let at = |i: usize| (i % 90) as f64 * 40.0 + shift;
            let sum: f64 = (0..8100)
                .map(|i| breaks.darkness(at(i), (i / 90) as f64 * 40.0 + shift, 3.0).0)
                .sum();
            sum / 8100.0
        };
        assert!(Breaks::new(0.0, 3, Arc::default()).is_none());
        assert!(mean(0.9, 0.0) > 1.5 * mean(0.3, 0.0));
        assert!((mean(0.9, 0.0) / mean(0.9, 13.0) - 1.0).abs() < 0.15);
    }

    #[test]
    fn no_jump_at_cell_borders() {
        let breaks = Breaks::new(1.0, 5, Arc::default()).unwrap();
        for k in 0..4000 {
            let y = k as f64 * 3.7;
            let gap = breaks.darkness(1000.0 - 1e-6, y, 3.0).0 - breaks.darkness(1000.0, y, 3.0).0;
            assert!(gap.abs() < 1e-3, "{gap} at {y}");
        }
    }
}
