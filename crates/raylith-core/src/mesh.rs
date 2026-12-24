//! Surfaces between grains, to look at them and to export them. The light never uses them: it follows
//! the exact formulas.

/// Quadrilaterals between two grains, and between grains and the void.
#[derive(Clone, Debug, Default)]
pub struct Surface {
    pub points: Vec<[f32; 3]>,
    /// Ranks of four points. The label of the first of `sides` is behind, seen from where they turn
    /// counter-clockwise in a right-handed frame.
    pub quads: Vec<[u32; 4]>,
    pub sides: Vec<[u32; 2]>,
}

/// Surface nets (Gibson, 1998) with any number of labels: neighbours share their points, so that no
/// gap opens between them. `labels` are those at the centres of voxels of side `step`, x first; 0 is
/// void. The points on the faces of the box stay there.
pub fn surface(
    labels: &[u32],
    size: [usize; 3],
    origin: [f64; 3],
    step: [f64; 3],
    rounds: usize,
) -> Surface {
    let [nx, ny, nz] = size;
    assert_eq!(labels.len(), nx * ny * nz);
    // Coordinates start at 1, so that 0 and n + 1 are outside.
    let label = |c: [usize; 3]| {
        let inside = (0..3).all(|k| c[k] >= 1 && c[k] <= size[k]);
        if inside {
            labels[((c[2] - 1) * ny + c[1] - 1) * nx + c[0] - 1]
        } else {
            0
        }
    };
    let corner = |c: [usize; 3]| (c[2] * (ny + 1) + c[1]) * (nx + 1) + c[0];
    let mut number = vec![u32::MAX; (nx + 1) * (ny + 1) * (nz + 1)];
    let mut places: Vec<[u32; 3]> = Vec::new();
    let mut out = Surface::default();
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                let c = [i, j, k];
                let here = label(c);
                for a in 0..3 {
                    let mut next = c;
                    next[a] += 1;
                    let there = label(next);
                    if here == there {
                        continue;
                    }
                    // Voxel c, counted from 1, has the corners c - 1 and c.
                    let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                    let mut quad = [0u32; 4];
                    for (n, (du, dv)) in [(1, 1), (0, 1), (0, 0), (1, 0)].into_iter().enumerate() {
                        let mut p = c;
                        (p[u], p[v]) = (p[u] - du, p[v] - dv);
                        let at = corner(p);
                        if number[at] == u32::MAX {
                            number[at] = places.len() as u32;
                            places.push(p.map(|v| v as u32));
                        }
                        quad[n] = number[at];
                    }
                    // The faces of the box are flat: only the walls behind them pull their points.
                    let flat = c[a] == 0 || c[a] == size[a];
                    for n in (0..4).filter(|_| !flat) {
                        let (p, q) = (quad[n], quad[(n + 1) % 4]);
                        edges.push((p.min(q), p.max(q)));
                    }
                    out.quads.push(quad);
                    out.sides.push([here, there]);
                }
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    let start: Vec<[f64; 3]> = places.iter().map(|p| p.map(f64::from)).collect();
    let mut points = start.clone();
    for _ in 0..rounds {
        let mut sum = vec![([0.0; 3], 0.0); points.len()];
        for &(p, q) in &edges {
            for (p, q) in [(p as usize, q as usize), (q as usize, p as usize)] {
                for (total, v) in sum[p].0.iter_mut().zip(points[q]) {
                    *total += v;
                }
                sum[p].1 += 1.0;
            }
        }
        for (at, (sum, count)) in sum.iter().enumerate() {
            for a in 0..3 {
                let first = start[at][a];
                if first > 0.0 && first < size[a] as f64 && *count > 0.0 {
                    // Never more than half a voxel away.
                    points[at][a] = (sum[a] / count).clamp(first - 0.5, first + 0.5);
                }
            }
        }
    }
    out.points = points
        .iter()
        .map(|p| std::array::from_fn(|a| (origin[a] + p[a] * step[a]) as f32))
        .collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Volume behind the faces of one label.
    fn volume(s: &Surface, label: u32) -> f64 {
        let point = |k: u32| s.points[k as usize].map(f64::from);
        let mut sum = 0.0;
        for (quad, sides) in s.quads.iter().zip(&s.sides) {
            let sign =
                f64::from(u8::from(sides[0] == label)) - f64::from(u8::from(sides[1] == label));
            for t in [[0, 1, 2], [0, 2, 3]] {
                let [a, b, c] = t.map(|k| point(quad[k]));
                sum += sign * crate::math::dot(a, crate::math::cross(b, c)) / 6.0;
            }
        }
        sum
    }

    #[test]
    fn two_halves_of_a_ball_fill_it_without_a_gap() {
        let n = 40;
        let mut labels = vec![0; n * n * n];
        for (at, l) in labels.iter_mut().enumerate() {
            let p = [at % n, at / n % n, at / n / n].map(|v| v as f64 + 0.5 - 20.0);
            if p.iter().map(|v| v * v).sum::<f64>() < 15.0 * 15.0 {
                *l = if p[0] < 0.0 { 1 } else { 2 };
            }
        }
        let s = surface(&labels, [n; 3], [0.0; 3], [2.0; 3], 10);
        let ball = 4.0 / 3.0 * std::f64::consts::PI * 30f64.powi(3);
        let (a, b) = (volume(&s, 1), volume(&s, 2));
        assert!((a / b - 1.0).abs() < 1e-3, "{a} {b}");
        assert!(((a + b) / ball - 1.0).abs() < 0.04, "{}", (a + b) / ball);
        // Smoothed points are close to the ball.
        for (quad, sides) in s.quads.iter().zip(&s.sides) {
            for &k in quad.iter().filter(|_| sides.contains(&0)) {
                let r = s.points[k as usize].iter().map(|v| (v - 40.0).powi(2)).sum::<f32>().sqrt();
                assert!((r - 30.0).abs() < 1.8, "{r}");
            }
        }
    }

    #[test]
    fn a_full_box_keeps_its_faces() {
        let s = surface(&[3; 24], [2, 3, 4], [1.0, 2.0, 3.0], [1.0; 3], 20);
        assert!((volume(&s, 3) - 24.0).abs() < 1e-5);
    }
}
