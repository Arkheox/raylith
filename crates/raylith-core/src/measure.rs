//! Measurements of the grains and of the whole section, as image analysis does them.
//!
//! Lengths are counted along lines in four directions (Crofton), so that the steps of the pixels do
//! not lengthen slanted edges.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use rayon::prelude::*;
use serde::Serialize;

use crate::crystal::Direction;
use crate::fabric::{fractures, layering, lengths, one_by_one, roses, Fractures, Layering, Rose};
use crate::lattice::{self, Lattice};
use crate::maps::euler_deg;
use crate::math::{mul, Mat3, Rng};
use crate::section::ThinSection;

/// One row per grain and mineral, in the order of the grain numbers. A grain eaten by another mineral
/// gives one row for each of the two. Pores and bubbles are not grains.
#[derive(Clone, Debug, Default)]
pub struct Grains {
    /// Number in the grain map, or in the particle map.
    pub grain: Vec<u32>,
    pub mineral: Vec<String>,
    /// Part of the matrix or cement, see [`crate::recipe::Mosaic::matrix`].
    pub matrix: Vec<bool>,
    pub area_px: Vec<u64>,
    pub area_um2: Vec<f64>,
    /// Of the disc of the same area.
    pub diameter_um: Vec<f64>,
    pub perimeter_um: Vec<f64>,
    pub x_um: Vec<f64>,
    pub y_um: Vec<f64>,
    /// Length over width of the ellipse that spreads the same way.
    pub aspect: Vec<f64>,
    /// Direction of its length, 0 to 180 degrees, from x towards y.
    pub direction_deg: Vec<f64>,
    /// `4 pi area / perimeter^2`: 1 for a disc.
    pub circularity: Vec<f64>,
    /// Area over that of the convex hull: 1 without hollows.
    pub solidity: Vec<f64>,
    /// Other grains that it touches.
    pub neighbors: Vec<u32>,
    /// Cut by the edge of the image: its real size is unknown.
    pub cut: Vec<bool>,
    /// First column and row, last column and row of its pixels.
    pub box_px: Vec<[u32; 4]>,
    /// Mean orientation of its crystal, twins left out: Euler angles as in the orientation map. NaN for a
    /// mineral that has replaced another, for glass and for whole fragments.
    pub phi1_deg: Vec<f64>,
    pub phi_deg: Vec<f64>,
    pub phi2_deg: Vec<f64>,
}

/// Grain sizes: diameters of the discs of the same area, in micrometres.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Sizes {
    pub mean: f64,
    pub std: f64,
    /// Every grain counts the same: 10 % of them are smaller than `d10`.
    pub d10: f64,
    pub d50: f64,
    pub d90: f64,
    /// Grains count by their area: closer to what a sieve gives.
    pub area_d10: f64,
    pub area_d50: f64,
    pub area_d90: f64,
    /// Inclusive graphic standard deviation of Folk and Ward (1957), by area, in phi units: below 0.5
    /// well sorted, above 1 poorly sorted.
    pub sorting: f64,
}

/// Shape-preferred orientation.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Fabric {
    /// Main direction of the grains, 0 to 180 degrees, from x towards y.
    pub direction_deg: f64,
    /// Length of the mean vector: 0 without preferred direction, 1 when all are parallel.
    pub strength: f64,
    /// Grains long enough to have a direction.
    pub grains: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Group {
    /// Share of the area of the section, matrix included.
    pub share: f64,
    /// Grains outside the matrix.
    pub grains: usize,
    /// Those that the edge of the image does not cut. Sizes and directions come from them.
    pub whole: usize,
    pub diameter_um: Option<Sizes>,
    pub fabric: Option<Fabric>,
    /// Measured on the edges, matrix included. None when no edge is seen.
    pub layering: Option<Layering>,
    /// How its crystals are turned, matrix left out. None for all minerals together.
    pub lattice: Option<Lattice>,
}

/// Summary of a section. All shares are parts of its area.
#[derive(Clone, Debug, Serialize)]
pub struct Stats {
    /// From the most abundant; with pores, their shares add up to 1.
    pub minerals: Vec<(String, Group)>,
    /// All minerals together.
    pub all: Group,
    pub pores: f64,
    pub matrix: f64,
    pub cracks: f64,
    pub fractures: Option<Fractures>,
    /// Mean number of neighbours of the whole grains.
    pub neighbors: Option<f64>,
    /// Length of the contacts between grains, and around pores, per area.
    pub contacts_mm_per_mm2: f64,
    /// Length of the contacts between each pair of minerals. A pair is written in both orders.
    pub contacts_um: BTreeMap<String, BTreeMap<String, f64>>,
}

/// What a pixel belongs to: number of the grain in the map, rank of its material.
type Key = (u32, u16);

/// Rank of material of the labels that are pores, each with its own number.
const PORES: u16 = u16::MAX;

struct Labels {
    keys: Vec<Key>,
    /// Rank in `keys` of each pixel.
    of: Vec<u32>,
}

#[derive(Clone, Default)]
struct Sums {
    count: u64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
    /// Crossings of the outline along rows and columns, then along diagonals.
    crossings: [u64; 2],
    cut: bool,
    /// First and last pixel of each row.
    spans: Vec<[u32; 3]>,
}

fn crofton(crossings: [u64; 2], pixel: f64) -> f64 {
    PI / 8.0 * pixel * (crossings[0] as f64 + crossings[1] as f64 / std::f64::consts::SQRT_2)
}

/// Area of the convex hull of pixels given as [row, first, last], from the upper row to the lower.
fn hull_area(spans: &[[u32; 3]]) -> f64 {
    let side = |k: usize| {
        // Corners of the pixels on one side, from top to bottom.
        let mut points: Vec<[f64; 2]> = Vec::new();
        for s in spans {
            let x = f64::from(s[k + 1]) + k as f64;
            for y in [f64::from(s[0]), f64::from(s[0]) + 1.0] {
                while let [.., a, b] = points[..] {
                    let turn = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
                    if turn != 0.0 && (k == 1) == (turn > 0.0) {
                        break;
                    }
                    points.pop();
                }
                points.push([x, y]);
            }
        }
        // Area between the vertical axis and this side.
        points.windows(2).map(|p| 0.5 * (p[0][0] + p[1][0]) * (p[1][1] - p[0][1])).sum::<f64>()
    };
    side(1) - side(0)
}

/// Value below which lies a share of the total weight, between the middles of the steps.
fn percentile(sorted: &[(f64, f64)], share: f64) -> f64 {
    let total: f64 = sorted.iter().map(|v| v.1).sum();
    let (mut before, mut last) = (0.0, None);
    for &(value, weight) in sorted {
        let at = (before + 0.5 * weight) / total;
        if at >= share {
            return match last {
                Some((v, a)) => v + (value - v) * (share - a) / (at - a),
                None => value,
            };
        }
        (before, last) = (before + weight, Some((value, at)));
    }
    sorted.last().map_or(f64::NAN, |v| v.0)
}

fn sizes(diameters: &[f64]) -> Option<Sizes> {
    if diameters.is_empty() {
        return None;
    }
    let n = diameters.len() as f64;
    let mean = diameters.iter().sum::<f64>() / n;
    let mut sorted = diameters.to_vec();
    sorted.sort_by(f64::total_cmp);
    let number = |share: f64| {
        let at = share * (n - 1.0);
        let (low, high) = (sorted[at.floor() as usize], sorted[at.ceil() as usize]);
        low + (high - low) * at.fract()
    };
    let weighted: Vec<(f64, f64)> = sorted.iter().map(|d| (*d, d * d)).collect();
    let area = |share: f64| percentile(&weighted, share);
    // Phi grows as the grains get finer.
    let spread = |a: f64, b: f64| (area(b) / area(a)).log2();
    Some(Sizes {
        mean,
        std: (diameters.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / n).sqrt(),
        d10: number(0.1),
        d50: number(0.5),
        d90: number(0.9),
        area_d10: area(0.1),
        area_d50: area(0.5),
        area_d90: area(0.9),
        sorting: spread(0.16, 0.84) / 4.0 + spread(0.05, 0.95) / 6.6,
    })
}

fn fabric(directions_deg: &[f64]) -> Option<Fabric> {
    if directions_deg.is_empty() {
        return None;
    }
    // A direction and its opposite are the same: angles are doubled to be averaged.
    let (s, c) = directions_deg.iter().fold((0.0, 0.0), |(s, c), d| {
        let (sin, cos) = (2.0 * d).to_radians().sin_cos();
        (s + sin, c + cos)
    });
    Some(Fabric {
        direction_deg: (0.5 * f64::atan2(s, c).to_degrees()).rem_euclid(180.0) % 180.0,
        strength: f64::hypot(s, c) / directions_deg.len() as f64,
        grains: directions_deg.len(),
    })
}

/// Numbers the patches of pixels that touch by a side, or by a corner too, from 1 in the order of the rows.
pub(crate) fn connected(inside: &[bool], width: usize, corners: bool) -> Vec<u32> {
    let mut out = vec![0u32; inside.len()];
    let (mut count, mut todo) = (0, Vec::new());
    for first in 0..inside.len() {
        if !inside[first] || out[first] > 0 {
            continue;
        }
        count += 1;
        out[first] = count;
        todo.push(first);
        while let Some(at) = todo.pop() {
            let column = at % width;
            let (left, right) = (column > 0, column + 1 < width);
            let row = |at: usize, whole: bool| {
                [
                    (left && whole).then(|| at.wrapping_sub(1)),
                    Some(at),
                    (right && whole).then_some(at + 1),
                ]
            };
            let above = at.checked_sub(width).map(|a| row(a, corners));
            let around = [above, Some(row(at, true)), Some(row(at + width, corners))];
            for next in around.into_iter().flatten().flatten().flatten() {
                if next < inside.len() && inside[next] && out[next] == 0 {
                    out[next] = count;
                    todo.push(next);
                }
            }
        }
    }
    out
}

impl ThinSection {
    /// The same number for the pixels of one grain and mineral; particles are whole fragments.
    fn labels(&self, particles: bool) -> Labels {
        let materials = &self.block.materials;
        // Pores of one kind are one and the same void.
        let first: Vec<u16> = materials
            .iter()
            .map(|m| materials.iter().position(|o| o.name() == m.name()).expect("itself") as u16)
            .collect();
        let pixels: Vec<Key> = self.per_pixel(|main, _| {
            let Some(l) = main else { return (0, u16::MAX) };
            let number = self.number(l, particles);
            match self.block.grains[l.grain as usize].parent.filter(|_| particles) {
                Some(whole) => (number, self.block.grains[whole as usize].material as u16),
                None if number == 0 => (0, first[usize::from(l.material)]),
                None => (number, l.material),
            }
        });
        let mut keys = pixels.clone();
        keys.par_sort_unstable();
        keys.dedup();
        let of = pixels.par_iter().map(|p| keys.binary_search(p).expect("listed") as u32).collect();
        Labels { keys, of }
    }

    fn sums(&self, labels: &Labels) -> Vec<Sums> {
        let (width, height) = (self.options.width_px as i64, self.options.height_px as i64);
        let mut sums = vec![Sums::default(); labels.keys.len()];
        for (at, &k) in labels.of.iter().enumerate() {
            let (i, j) = (at as i64 % width, at as i64 / width);
            let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
            let s = &mut sums[k as usize];
            s.count += 1;
            (s.x, s.y) = (s.x + x, s.y + y);
            (s.xx, s.yy, s.xy) = (s.xx + x * x, s.yy + y * y, s.xy + x * y);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                let (a, b) = (i + di, j + dj);
                let outside = a < 0 || b < 0 || a >= width || b >= height;
                s.cut |= outside;
                if outside || labels.of[(b * width + a) as usize] != k {
                    s.crossings[usize::from(di * dj != 0)] += 1;
                }
            }
            match s.spans.last_mut() {
                Some(span) if span[0] == j as u32 => span[2] = i as u32,
                _ => s.spans.push([j as u32, i as u32, i as u32]),
            }
        }
        sums
    }

    /// Crossings from one label to another, each pair once, the smaller first.
    fn contacts(&self, labels: &Labels) -> Vec<((u32, u32), [u64; 2])> {
        let (width, height) = (self.options.width_px, self.options.height_px);
        let mut pairs: Vec<(u32, u32, bool)> = Vec::new();
        for (at, &a) in labels.of.iter().enumerate() {
            let (i, below) = (at % width, at / width + 1 < height);
            let mut meet = |other: usize, slanted: bool| {
                let b = labels.of[other];
                if a != b {
                    pairs.push((a.min(b), a.max(b), slanted));
                }
            };
            if i + 1 < width {
                meet(at + 1, false);
            }
            if below {
                meet(at + width, false);
                if i + 1 < width {
                    meet(at + width + 1, true);
                }
                if i > 0 {
                    meet(at + width - 1, true);
                }
            }
        }
        pairs.par_sort_unstable();
        let mut out: Vec<((u32, u32), [u64; 2])> = Vec::new();
        for (a, b, slanted) in pairs {
            if out.last().is_none_or(|l| l.0 != (a, b)) {
                out.push(((a, b), [0, 0]));
            }
            out.last_mut().expect("just added").1[usize::from(slanted)] += 1;
        }
        out
    }

    /// Mean lattice of each label, bent and folded as the slide shows it.
    fn turns(&self, labels: &Labels, particles: bool) -> Vec<Option<Mat3>> {
        let seen: Vec<Option<(u32, f32, f32)>> = self.per_pixel(|main, _| {
            let l = main?;
            let grain = &self.block.grains[l.grain as usize];
            let own = usize::from(l.material) == grain.material;
            let whole = particles && grain.parent.is_some();
            (own && !whole && self.block.materials[grain.material].is_crystal())
                .then_some((l.grain, l.bend, l.flow))
        });
        let mut sums = vec![(u32::MAX, [0.0; 2], [0.0; 2]); labels.keys.len()];
        for (k, seen) in labels.of.iter().zip(seen) {
            if let Some((grain, bend, flow)) = seen {
                let add = |sum: [f64; 2], angle: f32| {
                    let (sin, cos) = f64::from(angle).sin_cos();
                    [sum[0] + sin, sum[1] + cos]
                };
                let sum = &mut sums[*k as usize];
                *sum = (grain, add(sum.1, bend), add(sum.2, flow));
            }
        }
        let turn = |(grain, bend, flow): (u32, [f64; 2], [f64; 2])| {
            let grain = self.block.grains.get(grain as usize)?;
            Some(mul(
                &self.turn_by(bend[0].atan2(bend[1]), flow[0].atan2(flow[1])),
                &grain.rotation,
            ))
        };
        sums.into_iter().map(turn).collect()
    }

    /// Density of an axis of a mineral in every direction, on an equal-area disc of `size` by `size`:
    /// multiples of a random fabric, NaN outside the disc. Each grain outside the matrix counts once, or by its
    /// area. `lower` shows the ends of the axes that go down. None when no crystal of this mineral is seen.
    pub fn pole_figure(
        &self,
        mineral: &str,
        axis: Direction,
        by_area: bool,
        halfwidth_deg: f64,
        size: usize,
        lower: bool,
    ) -> Option<Vec<f32>> {
        let labels = self.labels(false);
        let mut counts = vec![0u64; labels.keys.len()];
        labels.of.iter().for_each(|&k| counts[k as usize] += 1);
        let turns: Vec<(Mat3, f64)> = self
            .turns(&labels, false)
            .into_iter()
            .enumerate()
            .filter(|(k, _)| self.mineral_name(labels.keys[*k]) == mineral)
            .filter(|(k, _)| labels.keys[*k].0 > 0 && !self.is_matrix(labels.keys[*k].0 - 1))
            .filter_map(|(k, m)| Some((m?, if by_area { counts[k] as f64 } else { 1.0 })))
            .collect();
        let crystal = self.block.crystal(mineral).filter(|_| !turns.is_empty())?;
        Some(lattice::pole_figure(&crystal, axis, &turns, halfwidth_deg, size, lower))
    }

    fn mineral_name(&self, key: Key) -> &str {
        self.block.materials.get(usize::from(key.1)).map_or("", |m| m.name())
    }

    fn lattice_of(
        &self,
        mineral: &str,
        labels: &Labels,
        turns: &[Option<Mat3>],
        contacts: &[((u32, u32), [u64; 2])],
    ) -> Option<Lattice> {
        let crystal = self.block.crystal(mineral)?;
        // Rank of each label among the crystals of the mineral.
        let mut rank = vec![None; turns.len()];
        let mut chosen = Vec::new();
        for (k, turn) in turns.iter().enumerate() {
            let key = labels.keys[k];
            let Some(turn) = turn.filter(|_| self.mineral_name(key) == mineral) else { continue };
            if key.0 > 0 && !self.is_matrix(key.0 - 1) {
                rank[k] = Some(chosen.len());
                chosen.push(turn);
            }
        }
        let touching: Vec<(usize, usize, f64)> = contacts
            .iter()
            .filter_map(|&((a, b), crossings)| {
                Some((rank[a as usize]?, rank[b as usize]?, crofton(crossings, 1.0)))
            })
            .collect();
        let halfwidth_deg = self.block.set.measure.texture_halfwidth_deg;
        lattice::lattice(&crystal, &chosen, &touching, halfwidth_deg)
    }

    /// Number of the pore of each pixel, pores and bubbles alike: from 1, 0 in the grains. Pixels that touch
    /// by a side belong to the same pore.
    pub fn pore_map(&self) -> Vec<u32> {
        let labels = self.labels(false);
        let empty: Vec<bool> = labels.of.iter().map(|&k| labels.keys[k as usize].0 == 0).collect();
        connected(&empty, self.options.width_px, false)
    }

    /// Measurements of every pore, by number in the pore map, as for the grains.
    pub fn pores(&self) -> Grains {
        let of = self.pore_map();
        let count = of.iter().copied().max().unwrap_or(0);
        let labels = Labels { keys: (0..=count).map(|n| (n, PORES)).collect(), of };
        let turns = vec![None; labels.keys.len()];
        self.measure(&labels, &self.sums(&labels), &[], &turns)
    }

    /// Measurements of every grain visible in the section, or of every particle.
    pub fn grains(&self, particles: bool) -> Grains {
        let labels = self.labels(particles);
        let turns = self.turns(&labels, particles);
        self.measure(&labels, &self.sums(&labels), &self.contacts(&labels), &turns)
    }

    fn measure(
        &self,
        labels: &Labels,
        sums: &[Sums],
        contacts: &[((u32, u32), [u64; 2])],
        turns: &[Option<Mat3>],
    ) -> Grains {
        let mut touching: Vec<Vec<u32>> = vec![Vec::new(); sums.len()];
        for &((a, b), crossings) in contacts {
            let (ka, kb) = (labels.keys[a as usize], labels.keys[b as usize]);
            // Corners do not touch; the two minerals of one grain are not neighbours.
            if crossings[0] > 0 && ka.0 != kb.0 && ka.0 > 0 && kb.0 > 0 {
                touching[a as usize].push(kb.0);
                touching[b as usize].push(ka.0);
            }
        }
        let mut out = Grains::default();
        let pixel = self.options.pixel_um;
        for (k, s) in sums.iter().enumerate().filter(|(k, _)| labels.keys[*k].0 > 0) {
            let n = s.count as f64;
            let (x, y) = (s.x / n, s.y / n);
            // Each pixel is a small square, not a point.
            let square = 1.0 / 12.0;
            let (xx, yy) = (s.xx / n - x * x + square, s.yy / n - y * y + square);
            let xy = s.xy / n - x * y;
            let (mean, half) = (0.5 * (xx + yy), (0.25 * (xx - yy).powi(2) + xy * xy).sqrt());
            let area = n * pixel * pixel;
            let perimeter = crofton(s.crossings, pixel);
            let direction = 0.5 * (2.0 * xy).atan2(xx - yy).to_degrees();
            let around = &mut touching[k];
            around.sort_unstable();
            around.dedup();
            out.grain.push(labels.keys[k].0);
            let is_pore = labels.keys[k].1 == PORES;
            out.mineral
                .push(if is_pore { "pore" } else { self.mineral_name(labels.keys[k]) }.to_owned());
            out.matrix.push(!is_pore && self.is_matrix(labels.keys[k].0 - 1));
            out.area_px.push(s.count);
            out.area_um2.push(area);
            out.diameter_um.push((4.0 * area / PI).sqrt());
            out.perimeter_um.push(perimeter);
            out.x_um.push(x * pixel);
            out.y_um.push(y * pixel);
            out.aspect.push(((mean + half) / (mean - half)).sqrt());
            out.direction_deg.push(direction.rem_euclid(180.0) % 180.0);
            // Grains of a few pixels can seem rounder than a disc.
            out.circularity.push((4.0 * PI * area / (perimeter * perimeter)).min(1.0));
            out.solidity.push(n / hull_area(&s.spans));
            out.neighbors.push(around.len() as u32);
            out.cut.push(s.cut);
            let (left, right) =
                s.spans.iter().fold((u32::MAX, 0), |(l, r), s| (l.min(s[1]), r.max(s[2])));
            out.box_px.push([left, s.spans[0][0], right, s.spans[s.spans.len() - 1][0]]);
            let angles = turns[k].map_or([f64::NAN; 3], |m| euler_deg(&m).map(f64::from));
            out.phi1_deg.push(angles[0]);
            out.phi_deg.push(angles[1]);
            out.phi2_deg.push(angles[2]);
        }
        out
    }

    /// Number of the crack of each pixel, from 1, 0 where there is none: those of the structure map, crushed
    /// contacts left out. Where cracks meet, each goes on along the straightest way. As `networks`, those that
    /// touch, by a corner even, are one.
    pub fn fracture_map(&self, networks: bool) -> Vec<u32> {
        let (cracks, width) = (self.crack_mask(), self.options.width_px);
        if networks {
            connected(&cracks, width, true)
        } else {
            one_by_one(&cracks, width, self.block.set.measure.crack_turn_deg)
        }
    }

    /// Length of each crack along its middle, micrometres, by number in the map of the fractures.
    pub fn fracture_lengths(&self, map: &[u32]) -> Vec<f64> {
        let mut out = lengths(map, self.options.width_px);
        out.iter_mut().for_each(|l| *l *= self.options.pixel_um);
        out
    }

    /// Angles between the crystals of a mineral, degrees: length of contact and angle of each pair of neighbours,
    /// then the angles of all pairs, or of `most` drawn among them. None when no crystal of it is seen.
    pub fn misorientations(&self, mineral: &str, most: usize) -> Option<(Vec<[f64; 2]>, Vec<f64>)> {
        let labels = self.labels(false);
        let turns = self.turns(&labels, false);
        let mine = |k: usize| {
            let key = labels.keys[k];
            let kept = key.0 > 0 && !self.is_matrix(key.0 - 1) && self.mineral_name(key) == mineral;
            turns[k].as_ref().filter(|_| kept)
        };
        let same = self.block.crystal(mineral)?.laue.turns();
        let all: Vec<&Mat3> = (0..turns.len()).filter_map(mine).collect();
        let degrees = |a, b| lattice::least_angle(a, b, &same).to_degrees();
        let near = self
            .contacts(&labels)
            .into_iter()
            .filter_map(|((a, b), crossings)| {
                let (a, b) = (mine(a as usize)?, mine(b as usize)?);
                Some([crofton(crossings, self.options.pixel_um), degrees(a, b)])
            })
            .collect();
        let n = all.len();
        let pairs: Vec<(usize, usize)> = if n * n.saturating_sub(1) / 2 <= most {
            (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).collect()
        } else {
            let mut rng = Rng::new(self.options.seed);
            let mut one = move || ((rng.uniform() * n as f64) as usize).min(n - 1);
            let two = std::iter::repeat_with(|| (one(), one()));
            two.filter(|(i, j)| i != j).take(most).collect()
        };
        (n > 0).then(|| (near, pairs.par_iter().map(|&(i, j)| degrees(all[i], all[j])).collect()))
    }

    /// Summary of the section; with `particles`, each fragment of rock counts as one grain.
    pub fn stats(&self, particles: bool) -> Stats {
        let labels = self.labels(particles);
        let (sums, contacts) = (self.sums(&labels), self.contacts(&labels));
        let turns = self.turns(&labels, particles);
        let table = self.measure(&labels, &sums, &contacts, &turns);
        let total = labels.of.len() as f64;
        let least_aspect = self.block.set.measure.least_aspect;
        let group = |share: f64, inside: &dyn Fn(usize) -> bool, layering: Option<Layering>| {
            let rows: Vec<usize> =
                (0..table.grain.len()).filter(|&k| !table.matrix[k] && inside(k)).collect();
            let whole: Vec<usize> = rows.iter().copied().filter(|&k| !table.cut[k]).collect();
            let long = whole.iter().filter(|&&k| table.aspect[k] >= least_aspect);
            Group {
                share,
                grains: rows.len(),
                whole: whole.len(),
                diameter_um: sizes(
                    &whole.iter().map(|&k| table.diameter_um[k]).collect::<Vec<_>>(),
                ),
                fabric: fabric(&long.map(|&k| table.direction_deg[k]).collect::<Vec<_>>()),
                layering,
                lattice: None,
            }
        };
        let (mut shares, mut pores) = (BTreeMap::new(), 0.0);
        for (key, s) in labels.keys.iter().zip(&sums) {
            let share = s.count as f64 / total;
            *shares.entry(self.mineral_name(*key)).or_insert(0.0) += share;
            if key.0 == 0 {
                pores += share;
            }
        }
        let names: Vec<&str> = shares.keys().copied().collect();
        let kind = |k: &u32| {
            let name = self.mineral_name(labels.keys[*k as usize]);
            names.binary_search(&name).expect("listed") as u32
        };
        let (width, pixel_um) = (self.options.width_px, self.options.pixel_um);
        let kinds: Vec<u32> = labels.of.iter().map(kind).collect();
        let blur_px = self.block.set.measure.edge_blur_px;
        let edges = roses(&kinds, width, blur_px, names.len(), |k| Some(k as usize));
        // Both sides of each contact are seen.
        let contact: Rose = roses(&labels.of, width, blur_px, 1, |_| Some(0))[0].map(|l| 0.5 * l);
        let layers = layering(&contact, total, 1.0, pixel_um);
        let mut minerals: Vec<(String, Group)> = shares
            .into_iter()
            .zip(edges)
            .map(|((name, share), edges)| {
                // Two edges are met for each layer.
                let layers = layering(&edges, total, 2.0, pixel_um);
                let mut group = group(share, &|k| table.mineral[k] == name, layers);
                group.lattice = self.lattice_of(name, &labels, &turns, &contacts);
                (name.to_owned(), group)
            })
            .collect();
        minerals.sort_by(|a, b| b.1.share.total_cmp(&a.1.share));
        let mut lengths: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
        let mut length = 0.0;
        for ((a, b), crossings) in contacts {
            let um = crofton(crossings, self.options.pixel_um);
            let [a, b] = [a, b].map(|k| self.mineral_name(labels.keys[k as usize]));
            length += um;
            *lengths.entry(a.into()).or_default().entry(b.into()).or_insert(0.0) += um;
            if a != b {
                *lengths.entry(b.into()).or_default().entry(a.into()).or_insert(0.0) += um;
            }
        }
        let structure = self.structure_map();
        let share = |code: u8| structure.iter().filter(|&&c| c == code).count() as f64 / total;
        let whole: Vec<f64> = (0..table.grain.len())
            .filter(|&k| !table.matrix[k] && !table.cut[k])
            .map(|k| f64::from(table.neighbors[k]))
            .collect();
        Stats {
            minerals,
            all: group(1.0 - pores, &|_| true, layers),
            pores,
            matrix: share(crate::maps::MATRIX),
            cracks: share(crate::maps::CRACK),
            fractures: fractures(self.crack_mask(), width, pixel_um, blur_px),
            neighbors: (!whole.is_empty()).then(|| whole.iter().sum::<f64>() / whole.len() as f64),
            contacts_mm_per_mm2: 1e3 * length / (total * self.options.pixel_um.powi(2)),
            contacts_um: lengths,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_touch_by_their_sides() {
        let inside = [1, 1, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1].map(|v| v == 1);
        assert_eq!(connected(&inside, 4, false), [1, 1, 0, 2, 0, 0, 3, 0, 4, 0, 0, 5]);
        assert_eq!(connected(&inside, 4, true), [1, 1, 0, 1, 0, 0, 1, 0, 2, 0, 0, 1]);
        let ring = [1, 1, 1, 1, 0, 1, 1, 1, 1].map(|v| v == 1);
        assert_eq!(connected(&ring, 3, false), [1, 1, 1, 1, 0, 1, 1, 1, 1]);
    }

    #[test]
    fn hulls_have_their_exact_area() {
        assert_eq!(hull_area(&[[4, 2, 2]]), 1.0);
        assert_eq!(hull_area(&[[0, 0, 3], [1, 0, 3], [2, 0, 3]]), 12.0);
        // An L of 3 by 3 pixels: the hull cuts the missing corner in a triangle of 2 by 2.
        assert_eq!(hull_area(&[[0, 0, 0], [1, 0, 0], [2, 0, 2]]), 7.0);
        // A C: its hollow belongs to the hull.
        assert_eq!(hull_area(&[[0, 0, 4], [1, 0, 0], [2, 0, 4]]), 15.0);
    }

    #[test]
    fn perimeters_do_not_follow_the_steps_of_the_pixels() {
        // A disc and a tilted square, from their crossings.
        let perimeter = |inside: &dyn Fn(f64, f64) -> bool| {
            let at = |i: i32, j: i32| inside(f64::from(i) + 0.5, f64::from(j) + 0.5);
            let mut crossings = [0, 0];
            for (i, j) in (-60..60).flat_map(|i| (-60..60).map(move |j| (i, j))) {
                for (di, dj) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
                    if at(i, j) && !at(i + di, j + dj) {
                        crossings[usize::from(di * dj != 0)] += 1;
                    }
                }
            }
            crofton(crossings, 2.0)
        };
        let disc = perimeter(&|x, y| x.hypot(y) < 40.0);
        assert!((disc / (4.0 * PI * 40.0) - 1.0).abs() < 0.01, "{disc}");
        let (s, c) = 0.4f64.sin_cos();
        let square = perimeter(&|x, y| (x * c + y * s).abs().max((y * c - x * s).abs()) < 30.0);
        assert!((square / 480.0 - 1.0).abs() < 0.06, "{square}");
    }

    #[test]
    fn known_distributions() {
        let s = sizes(&[100.0; 9]).unwrap();
        assert_eq!((s.mean, s.std, s.d50, s.area_d50, s.sorting), (100.0, 0.0, 100.0, 100.0, 0.0));
        // Log-normal by area with a deviation of one phi: weights 1/d^2 undo those of `sizes`.
        let weighted: Vec<(f64, f64)> = (-400..=400)
            .map(|k| f64::from(k) / 100.0)
            .map(|z| (100.0 * z.exp2(), (-0.5 * z * z).exp()))
            .collect();
        let phi = |a, b| (percentile(&weighted, b) / percentile(&weighted, a)).log2();
        assert!((phi(0.16, 0.84) / 4.0 + phi(0.05, 0.95) / 6.6 - 1.0).abs() < 0.01);
        assert!(fabric(&[10.0, 100.0]).unwrap().strength < 1e-12);
        let f = fabric(&[175.0, 5.0]).unwrap();
        assert!(f.strength > 0.98 && (f.direction_deg < 1e-9 || f.direction_deg > 180.0 - 1e-9));
    }
}
