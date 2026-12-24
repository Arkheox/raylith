//! Long breaks of a brittle rock: nearly straight, they run through several grains and gather in
//! bundles of finer ones.

use crate::math::*;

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

const FAMILIES: [Family; 3] = [
    Family {
        cell_um: 1000.0,
        per_cell: 3,
        width_um: [5.0, 12.0],
        half: [0.45, 1.0],
        stray_deg: 14.0,
        bundled: 0.0,
    },
    Family {
        cell_um: 380.0,
        per_cell: 6,
        width_um: [2.5, 6.0],
        half: [0.3, 1.0],
        stray_deg: 22.0,
        bundled: 0.75,
    },
    Family {
        cell_um: 130.0,
        per_cell: 5,
        width_um: [1.2, 2.6],
        half: [0.2, 0.95],
        stray_deg: 30.0,
        bundled: 1.0,
    },
];

/// Main directions, degrees from the first one.
const DIRECTIONS: [f64; 4] = [0.0, 8.0, 62.0, 105.0];

#[derive(Clone, Copy, Debug)]
pub struct Breaks {
    amount: f64,
    seed: u64,
}

impl Breaks {
    /// `None` when `amount` is zero; 1 is a heavily broken rock.
    pub fn new(amount: f64, seed: u64) -> Option<Self> {
        (amount > 0.0).then_some(Self { amount, seed: seed ^ 0xB4EA })
    }

    /// How crowded breaks are around a point, 0..1.
    fn crowd(&self, x: f64, y: f64) -> f64 {
        smoothstep(-0.3, 0.45, fractal([x / 900.0, y / 900.0, 0.5], 2, self.seed ^ 0xC0))
    }

    /// Calls `found` with the distance to the axis, the local width and a hash of each break that
    /// passes near the point.
    fn near(&self, x: f64, y: f64, families: usize, mut found: impl FnMut(f64, f64, u64)) {
        let first = 180.0 * unit(hash(self.seed ^ 0xD1));
        // Breaks waver slightly, all together where they are close.
        let shift = |k: u64| {
            34.0 * noise([x / 260.0, y / 260.0, 0.5], self.seed ^ (0xD1 + k))
                + 9.0 * noise([x / 60.0, y / 60.0, 0.5], self.seed ^ (0xD3 + k))
                + 2.6 * noise([x / 14.0, y / 14.0, 0.5], self.seed ^ (0xD5 + k))
        };
        let (x, y) = (x + shift(0), y + shift(1));
        for (k, f) in FAMILIES.iter().take(families).enumerate() {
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
                        let main = DIRECTIONS[(4.0 * draw(4)) as usize % 4];
                        let angle = first + main + f.stray_deg * (2.0 * draw(5) - 1.0);
                        let (s, c) = angle.to_radians().sin_cos();
                        let (along, across) = (dx * c + dy * s, dy * c - dx * s);
                        // A gentle arc, up to a fifteenth of the length.
                        let sag = 0.13 * half * (2.0 * draw(6) - 1.0);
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

    /// Optical density of the dark filling.
    pub fn darkness(&self, x: f64, y: f64, step_um: f64) -> f64 {
        let mut density: f64 = 0.0;
        self.near(x, y, FAMILIES.len(), |distance, width, name| {
            // A break thinner than a sample darkens it in proportion.
            let seen = width.max(1.4 * step_um);
            let core = (1.5 - 2.0 * distance / seen).clamp(0.0, 1.0) * width / seen;
            // Open in places, nearly closed in others.
            let open = 0.75 + 0.8 * noise([x / 90.0, y / 90.0, 0.5], name);
            // Oxides stain both sides a little.
            let halo = 0.10 * (-distance / (1.5 * width)).exp();
            density += (0.7 + 1.5 * unit(hash(name ^ 11))) * (1.3 * core * open.max(0.1) + halo);
        });
        // Between them, a fine net of short breaks, longer in the main direction, and brown dust.
        let crowd = self.amount * self.crowd(x, y);
        if crowd > 0.0 {
            let (s, c) = (180.0 * unit(hash(self.seed ^ 0xD1))).to_radians().sin_cos();
            for (k, scale, chance) in [(0, 150.0, 0.75), (1, 62.0, 0.5)] {
                let seed = self.seed ^ (0xF0 + k);
                let q = [(x * c + y * s) / 1.9, y * c - x * s, 0.5 * scale];
                let bent: Vec3 = std::array::from_fn(|i| {
                    q[i] / scale + 0.09 * fractal(q.map(|v| 3.0 * v / scale), 3, seed ^ i as u64)
                });
                let (distance, _, name) = nearest_edge(bent, seed ^ 0xA);
                if unit(name) < chance * crowd {
                    let width = 1.2 + 1.8 * unit(hash(name));
                    let seen = width.max(1.4 * step_um);
                    let core = (1.5 - 2.0 * distance * scale / seen).clamp(0.0, 1.0) * width / seen;
                    let open = 0.6 + noise([x / 40.0, y / 40.0, 0.5], name);
                    density += 1.5 * core * open.max(0.0);
                }
            }
            let cloud = fractal([x / 80.0, y / 80.0, 0.5], 3, self.seed ^ 0xC4);
            let grit = noise([x / 6.0, y / 6.0, 0.5], self.seed ^ 0xC5);
            density += crowd * (0.10 + 0.45 * smoothstep(-0.05, 0.55, cloud) * (0.7 + 0.7 * grit));
        }
        density.min(4.0)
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
pub fn dashes(x: f64, y: f64, along: [f64; 2], step_um: f64, seed: u64) -> f64 {
    let u = x * along[0] + y * along[1];
    let v = y * along[0] - x * along[1];
    let (long, short) = (46.0, 11.0);
    let home = [(u / long).floor() as i64, (v / short).floor() as i64];
    let mut density = 0.0;
    for i in -1..=1 {
        for j in -1..=1 {
            let cell = [home[0] + i, home[1] + j, 3];
            let h = hash_cell(cell, seed);
            let draw = |m: u64| unit(hash(h ^ m));
            let cu = (cell[0] as f64 + draw(1)) * long;
            let cv = (cell[1] as f64 + draw(2)) * short;
            let zone = noise([cu / 170.0, cv / 170.0, 0.5], seed ^ 5);
            if draw(3) > 0.55 * smoothstep(-0.1, 0.5, zone) {
                continue;
            }
            let half = 4.0 + 13.0 * draw(4) * draw(4);
            let width = 0.8 + 1.5 * draw(5);
            let seen = f64::max(width, step_um);
            let end = smoothstep(half, 0.6 * half, (u - cu).abs());
            let core = (1.5 - 2.0 * (v - cv).abs() / seen).clamp(0.0, 1.0);
            density += 1.6 * end * core * width / seen;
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
            let breaks = Breaks::new(amount, 3).unwrap();
            let at = |i: usize| (i % 90) as f64 * 40.0 + shift;
            let sum: f64 = (0..8100)
                .map(|i| breaks.darkness(at(i), (i / 90) as f64 * 40.0 + shift, 3.0))
                .sum();
            sum / 8100.0
        };
        assert!(Breaks::new(0.0, 3).is_none());
        assert!(mean(0.9, 0.0) > 1.5 * mean(0.3, 0.0));
        assert!((mean(0.9, 0.0) / mean(0.9, 13.0) - 1.0).abs() < 0.15);
    }

    #[test]
    fn no_jump_at_cell_borders() {
        let breaks = Breaks::new(1.0, 5).unwrap();
        for k in 0..4000 {
            let y = k as f64 * 3.7;
            let gap = breaks.darkness(1000.0 - 1e-6, y, 3.0) - breaks.darkness(1000.0, y, 3.0);
            assert!(gap.abs() < 1e-3, "{gap} at {y}");
        }
    }
}
