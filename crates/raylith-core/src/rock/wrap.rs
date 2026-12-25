//! Foliation that bends around hard grains.
//!
//! The rock is drawn before it flowed, without its hard grains. Each of them then opened a hole that pushed the rock
//! aside, keeping its volume: a point at the distance r of the centre of a ball of radius 1 comes from the distance
//! (r^3 - 1)^(1/3).

use crate::math::*;

/// A hard grain, as an ellipsoid.
#[derive(Clone, Debug)]
struct Clast {
    center: Vec3,
    /// Takes a way from the centre to that of a ball of radius 1.
    round: Mat3,
    /// Beyond this distance, nothing bends.
    far: f64,
    /// Heights of the slide that this grain misses, where it must change nothing, and its own height.
    apart: Option<([f64; 2], f64)>,
}

/// Where the points of the rock come from.
#[derive(Clone, Debug)]
pub struct Wrap {
    clasts: Vec<Clast>,
    reach: f64,
    least: f64,
    extent: [f64; 2],
    /// Angle of the foliation in the image, radians.
    tilt: f64,
}

impl Wrap {
    pub fn new(reach: f64, least: f64, extent: [f64; 2], tilt: f64) -> Self {
        Self { clasts: Vec::new(), reach, least, extent, tilt }
    }

    /// `rotation`: frame of its axes to that of the rock. `axes`: half lengths. `apart`: heights of a slide that it does
    /// not reach.
    pub fn add(&mut self, center: Vec3, rotation: &Mat3, axes: Vec3, apart: Option<[f64; 2]>) {
        let round = std::array::from_fn(|i| std::array::from_fn(|j| rotation[j][i] / axes[i]));
        let longest = axes.iter().copied().fold(0.0, f64::max);
        let apart = apart.map(|heights| (heights, longest));
        self.clasts.push(Clast { center, round, far: self.reach * longest, apart });
    }

    fn shift(&self, [x, y]: [f64; 2], z: f64) -> [f64; 2] {
        let mut shift = [0.0; 2];
        for clast in &self.clasts {
            let d = sub([x, y, z], clast.center);
            if dot(d, d) > clast.far * clast.far {
                continue;
            }
            let q = apply(&clast.round, d);
            let r = dot(q, q).sqrt();
            if r >= self.reach {
                continue;
            }
            let from = (1.0 - r.max(1e-6).powi(-3)).max(self.least.powi(3)).cbrt();
            let near = (1.0 - (r / self.reach).powi(2)).powi(2);
            let seen = clast
                .apart
                .map_or(1.0, |([low, high], size)| smoothstep(0.0, size, (low - z).max(z - high)));
            let moved = (1.0 - from) * near * seen;
            shift = [shift[0] - moved * d[0], shift[1] - moved * d[1]];
        }
        shift
    }

    /// Where the rock at a point was before it flowed.
    pub fn undo(&self, [x, y]: [f64; 2], z: f64) -> [f64; 2] {
        let shift = self.shift([x, y], z);
        let back = |v: f64, end: f64| {
            // The rock goes on beyond the image as in a mirror.
            let v = v.abs();
            (if v > end { 2.0 * end - v } else { v }).clamp(0.0, end)
        };
        [back(x + shift[0], self.extent[0]), back(y + shift[1], self.extent[1])]
    }

    /// How much the foliation turned there, radians, counted like the angles of the image.
    pub fn turn(&self, [x, y]: [f64; 2], z: f64) -> f64 {
        const STEP: f64 = 1.0;
        let slope = |a: [f64; 2], b: [f64; 2]| {
            let (a, b) = (self.shift(a, z), self.shift(b, z));
            [0, 1].map(|k| (b[k] - a[k]) / (2.0 * STEP))
        };
        let along_x = slope([x - STEP, y], [x + STEP, y]);
        let along_y = slope([x, y - STEP], [x, y + STEP]);
        // Direction that the flow brought onto the foliation.
        let (s, c) = self.tilt.sin_cos();
        let (a, b, d, e) = (1.0 + along_x[0], along_y[0], along_x[1], 1.0 + along_y[1]);
        let way = [e * c - b * s, a * s - d * c];
        let turn = (way[1] * c - way[0] * s).atan2(way[0] * c + way[1] * s);
        // A line has no sense.
        let half = std::f64::consts::FRAC_PI_2;
        if turn > half {
            turn - 2.0 * half
        } else if turn < -half {
            turn + 2.0 * half
        } else {
            turn
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    fn one() -> Wrap {
        let mut wrap = Wrap::new(4.0, 0.3, [2000.0, 2000.0], 0.0);
        wrap.add([1000.0, 1000.0, 0.0], &NONE, [100.0; 3], None);
        wrap
    }

    #[test]
    fn far_from_the_grain_nothing_moves() {
        assert_eq!(one().undo([1500.0, 1000.0], 0.0), [1500.0, 1000.0]);
        assert_eq!(one().turn([100.0, 1000.0], 0.0), 0.0);
    }

    #[test]
    fn layers_are_pressed_above_the_grain_and_turn_on_its_shoulders() {
        let wrap = one();
        // Straight above, 60 um of rock at 130 um of the centre come from much less.
        let height = |y: f64| wrap.undo([1000.0, 1000.0 + y], 0.0)[1] - 1000.0;
        assert!(height(101.0) < 40.0 && height(160.0) > 120.0);
        assert!((height(1.3 * 100.0) - 100.0 * (1.3f64.powi(3) - 1.0).cbrt()).abs() < 12.0);
        assert!(wrap.turn([1000.0, 1120.0], 0.0).abs() < 1e-6);
        let (left, right) = (wrap.turn([920.0, 1090.0], 0.0), wrap.turn([1080.0, 1090.0], 0.0));
        assert!((left + right).abs() < 1e-9 && left.abs() > 0.2, "{left} {right}");
        // A line that climbs over the grain rises on the left, and goes down on the right.
        assert!(left > 0.0, "{left}");
    }

    /// The turn is that of the lines that were straight, followed by hand.
    #[test]
    fn the_turn_follows_the_lines() {
        let wrap = one();
        for x in [870.0, 930.0, 1040.0, 1150.0] {
            let height = |x: f64| {
                // Height where the line that was at 1060 passes, found by halving.
                let (mut low, mut high) = (1000.0, 1300.0);
                for _ in 0..50 {
                    let middle = 0.5 * (low + high);
                    if wrap.undo([x, middle], 0.0)[1] < 1060.0 {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                low
            };
            let slope = (height(x + 0.5) - height(x - 0.5)).atan();
            assert!((wrap.turn([x, height(x)], 0.0) - slope).abs() < 0.02, "{x} {slope}");
        }
    }
}
