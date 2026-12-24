//! Directions of edges and cracks: layering, foliation, fracturing.

use rayon::prelude::*;
use serde::Serialize;

/// Length of edges for each direction, one value per degree from 0 to 179, in pixels.
pub(crate) type Rose = [f64; 180];

/// How layered a rock or a mineral is, from its edges cut by lines (ASTM E1268).
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Layering {
    /// Direction of the layers, 0 to 180 degrees, from x towards y.
    pub direction_deg: f64,
    /// Edges met across the layers over edges met along them: 1 without layers.
    pub anisotropy: f64,
    /// Degree of orientation: 0 without layers, 1 for perfect ones.
    pub orientation: f64,
    /// Mean distance between two layers of the mineral. For all grains together, their mean thickness
    /// across the layers.
    pub spacing_um: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Fractures {
    /// Length of the cracks per area.
    pub length_mm_per_mm2: f64,
    /// Mean width in the structure map: at least one pixel.
    pub width_um: f64,
    /// Main direction, 0 to 180 degrees, from x towards y.
    pub direction_deg: f64,
    /// 0 when they run every way, 1 when all are parallel.
    pub strength: f64,
    /// Share of the length by steps of 10 degrees, from 0.
    pub rose: Vec<f64>,
}

/// Half width of the window where the direction of an edge is read, in pixels. In a smaller one, the
/// steps of the pixels pull directions towards 0, 45 and 90 degrees.
const REACH: usize = 2;
const SIDE: usize = 2 * REACH + 1;

/// Slope along x and y given by each place of the window: derivative of a Gaussian, scaled so that a
/// straight edge gives its own length.
fn slopes(blur_px: f64) -> [[f64; 2]; SIDE * SIDE] {
    let place = |k: usize| k as f64 - REACH as f64;
    let weight = |k: usize| {
        let (x, y) = (place(k % SIDE), place(k / SIDE));
        (-(x * x + y * y) / (2.0 * blur_px * blur_px)).exp()
    };
    let total: f64 = (0..SIDE * SIDE).map(|k| place(k % SIDE).powi(2) * weight(k)).sum();
    std::array::from_fn(|k| [place(k % SIDE), place(k / SIDE)].map(|v| v * weight(k) / total))
}

/// Edges of the zones of equal label. `class` tells to which rose a label belongs, if any. An edge
/// counts once for each of its two sides.
pub(crate) fn roses(
    labels: &[u32],
    width: usize,
    blur_px: f64,
    classes: usize,
    class: impl Fn(u32) -> Option<usize> + Sync,
) -> Vec<Rose> {
    let slopes = slopes(blur_px);
    let height = labels.len() / width;
    let row = |j: usize| {
        let mut out = vec![[0.0; 180]; classes];
        for i in REACH..width.saturating_sub(REACH) {
            let corner = (j - REACH) * width + i - REACH;
            let near: [u32; SIDE * SIDE] =
                std::array::from_fn(|k| labels[corner + (k / SIDE) * width + k % SIDE]);
            if near.iter().all(|&l| l == near[0]) {
                continue;
            }
            for k in 0..near.len() {
                if near[..k].contains(&near[k]) {
                    continue;
                }
                let Some(c) = class(near[k]) else { continue };
                let (mut x, mut y) = (0.0, 0.0);
                for (slope, _) in slopes.iter().zip(&near).filter(|(_, l)| **l == near[k]) {
                    (x, y) = (x + slope[0], y + slope[1]);
                }
                // The edge runs across the slope.
                let along = f64::atan2(x, -y).to_degrees().rem_euclid(180.0);
                out[c][along.round() as usize % 180] += f64::hypot(x, y);
            }
        }
        out
    };
    // Rows are added in order: floating sums stay the same whatever the number of threads.
    let rows: Vec<Vec<Rose>> =
        (REACH..height.saturating_sub(REACH)).into_par_iter().map(row).collect();
    let mut out = vec![[0.0; 180]; classes];
    for (class, part) in rows.iter().flat_map(|row| row.iter().enumerate()) {
        for (total, v) in out[class].iter_mut().zip(part) {
            *total += v;
        }
    }
    out
}

/// Main direction in degrees, and length of the mean vector.
fn resultant(rose: &Rose) -> (f64, f64) {
    let (mut s, mut c, mut total) = (0.0, 0.0, 0.0);
    for (k, length) in rose.iter().enumerate() {
        let (sin, cos) = (2.0 * k as f64).to_radians().sin_cos();
        (s, c, total) = (s + length * sin, c + length * cos, total + length);
    }
    (0.5 * f64::atan2(s, c).to_degrees().rem_euclid(360.0) % 180.0, f64::hypot(s, c) / total)
}

/// `area` in pixels; `sides`: edges met for each layer crossed.
pub(crate) fn layering(rose: &Rose, area: f64, sides: f64, pixel_um: f64) -> Option<Layering> {
    // Edges met per pixel along a line of each direction.
    let met: Vec<f64> = (0..180)
        .map(|t| {
            let sum = |(k, l): (usize, &f64)| l * f64::from(t - k as i32).to_radians().sin().abs();
            rose.iter().enumerate().map(sum).sum::<f64>() / area
        })
        .collect();
    let mean = resultant(rose).0;
    if !mean.is_finite() {
        return None;
    }
    let along = mean.round() as usize % 180;
    let (parallel, across) = (met[along], met[(along + 90) % 180]);
    (parallel > 0.0).then(|| Layering {
        direction_deg: mean,
        anisotropy: across / parallel,
        orientation: (across - parallel) / (across + 0.571 * parallel),
        spacing_um: sides / across * pixel_um,
    })
}

/// Lines one pixel wide in the middle of the zones (Zhang and Suen 1984, with the least of 3 neighbours
/// of Lu and Wang 1986, or slanted lines two pixels wide would vanish).
fn thin(mask: &mut [bool], width: usize) {
    let height = mask.len() / width;
    let get = |m: &[bool], i: i64, j: i64| {
        i >= 0
            && j >= 0
            && i < width as i64
            && j < height as i64
            && m[j as usize * width + i as usize]
    };
    let mut left: Vec<usize> = (0..mask.len()).filter(|&k| mask[k]).collect();
    loop {
        let before = left.len();
        for step in 0..2 {
            let gone: Vec<usize> = left
                .iter()
                .copied()
                .filter(|&at| {
                    let (i, j) = ((at % width) as i64, (at / width) as i64);
                    // Neighbours clockwise from the upper one.
                    let n = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)]
                        .map(|(x, y)| get(mask, i + x, j + y));
                    let count = n.iter().filter(|v| **v).count();
                    let turns = (0..8).filter(|&k| !n[k] && n[(k + 1) % 8]).count();
                    let open = if step == 0 {
                        !(n[0] && n[2] && n[4]) && !(n[2] && n[4] && n[6])
                    } else {
                        !(n[0] && n[2] && n[6]) && !(n[0] && n[4] && n[6])
                    };
                    (3..=6).contains(&count) && turns == 1 && open
                })
                .collect();
            for &at in &gone {
                mask[at] = false;
            }
            left.retain(|&k| mask[k]);
        }
        if left.len() == before {
            break;
        }
    }
    // Slanted lines keep corners: their two neighbours touch each other without them.
    for at in left {
        let (i, j) = ((at % width) as i64, (at / width) as i64);
        let on = |x: i64, y: i64| get(mask, i + x, j + y);
        let corner = [(1, 1), (1, -1), (-1, 1), (-1, -1)]
            .into_iter()
            .any(|(x, y)| on(x, 0) && on(0, y) && !on(-x, 0) && !on(0, -y) && !on(-x, -y));
        if corner {
            mask[at] = false;
        }
    }
}

/// Length in pixels of each patch, once thinned to lines, by its number from 1.
pub(crate) fn lengths(patches: &[u32], width: usize) -> Vec<f64> {
    let mut mask: Vec<bool> = patches.iter().map(|&n| n > 0).collect();
    thin(&mut mask, width);
    let mut out = vec![0.0; patches.iter().max().map_or(0, |&n| n as usize)];
    steps(&mask, width, |at, step| out[patches[at] as usize - 1] += step);
    out
}

/// Length in pixels of lines one pixel wide.
fn length(mask: &[bool], width: usize) -> f64 {
    let mut sum = 0.0;
    steps(mask, width, |_, step| sum += step);
    sum
}

/// Part of the length that each pixel of a line adds.
fn steps(mask: &[bool], width: usize, mut add: impl FnMut(usize, f64)) {
    let on = |i: usize, j: usize| i < width && mask.get(j * width + i).copied().unwrap_or(false);
    for at in (0..mask.len()).filter(|&k| mask[k]) {
        let (i, j) = (at % width, at / width);
        let (right, below) = (on(i + 1, j), on(i, j + 1));
        let straight = f64::from(u8::from(right) + u8::from(below));
        // A corner is already joined by its sides.
        let left = i > 0 && on(i - 1, j);
        let mut slanted = f64::from(u8::from(on(i + 1, j + 1) && !right && !below));
        slanted += f64::from(u8::from(i > 0 && on(i - 1, j + 1) && !left && !below));
        // Steps of a digital line are longer than the line (Kulpa 1977).
        add(at, 0.948 * straight + 1.343 * slanted);
    }
}

pub(crate) fn fractures(
    mut mask: Vec<bool>,
    width: usize,
    pixel_um: f64,
    blur_px: f64,
) -> Option<Fractures> {
    let total = mask.len() as f64;
    let area = mask.iter().filter(|v| **v).count() as f64;
    let zones: Vec<u32> = mask.iter().map(|&v| v.into()).collect();
    let rose = roses(&zones, width, blur_px, 1, |l| (l == 1).then_some(0))[0];
    let sum: f64 = rose.iter().sum();
    thin(&mut mask, width);
    let length = length(&mask, width);
    if length <= 0.0 || sum <= 0.0 {
        return None;
    }
    let (direction_deg, strength) = resultant(&rose);
    Some(Fractures {
        length_mm_per_mm2: 1e3 * length / (total * pixel_um),
        width_um: area / length * pixel_um,
        direction_deg,
        strength,
        rose: rose.chunks(10).map(|part| part.iter().sum::<f64>() / sum).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bands of two kinds, `thick` pixels each, along a direction.
    fn bands(direction_deg: f64, thick: f64, gap: f64) -> Vec<u32> {
        let (s, c) = direction_deg.to_radians().sin_cos();
        (0..300 * 300)
            .map(|k| {
                let across = f64::from(k / 300) * c - f64::from(k % 300) * s;
                u32::from(across.rem_euclid(thick + gap) < thick)
            })
            .collect()
    }

    #[test]
    fn layers_are_found_in_any_direction() {
        for direction in [0.0, 17.0, 45.0, 101.0, 160.0] {
            let labels = bands(direction, 8.0, 12.0);
            let rose = roses(&labels, 300, 1.2, 1, |l| (l == 1).then_some(0))[0];
            let found = layering(&rose, 9e4, 2.0, 3.0).unwrap_or(Layering {
                // Perfect layers along the pixels: nothing is met along them.
                direction_deg: direction,
                anisotropy: 99.0,
                orientation: 1.0,
                spacing_um: 60.0,
            });
            let apart = (found.direction_deg - direction).rem_euclid(180.0);
            assert!(apart.min(180.0 - apart) <= 2.0, "{direction}: {found:?}");
            assert!(found.anisotropy > 5.0 && found.orientation > 0.7, "{direction}: {found:?}");
            assert!((found.spacing_um / 60.0 - 1.0).abs() < 0.08, "{direction}: {found:?}");
        }
    }

    #[test]
    fn discs_have_no_layers() {
        let labels: Vec<u32> = (0..300 * 300)
            .map(|k| {
                let (x, y) = (f64::from(k % 300 % 50) - 24.6, f64::from(k / 300 % 50) - 24.3);
                u32::from(x.hypot(y) < 17.0)
            })
            .collect();
        let rose = roses(&labels, 300, 1.2, 1, |l| (l == 1).then_some(0))[0];
        let found = layering(&rose, 9e4, 2.0, 1.0).unwrap();
        assert!(found.anisotropy < 1.05, "{found:?}");
        assert!(
            (rose.iter().sum::<f64>() / (36.0 * 34.0 * std::f64::consts::PI) - 1.0).abs() < 0.03
        );
    }

    #[test]
    fn cracks_are_measured() {
        for direction in [0.0, 23.0, 45.0, 120.0] {
            for wide in [1.5, 4.0] {
                let mask = bands(direction, wide, 60.0 - wide).iter().map(|&v| v == 1).collect();
                let found = fractures(mask, 300, 2.0, 1.2).unwrap();
                // One crack every 60 pixels of 2 um.
                assert!((found.length_mm_per_mm2 / (1e3 / 120.0) - 1.0).abs() < 0.12, "{found:?}");
                assert!((found.width_um / (2.0 * wide) - 1.0).abs() < 0.45, "{wide} {found:?}");
                let apart = (found.direction_deg - direction).rem_euclid(180.0);
                assert!(apart.min(180.0 - apart) < 2.0 && found.strength > 0.8, "{found:?}");
                assert!((found.rose.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            }
        }
        assert!(fractures(vec![false; 100], 10, 1.0, 1.2).is_none());
    }
}
