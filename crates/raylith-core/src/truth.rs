//! What no microscope can tell: the real size of the grains that the slide cuts, and the rock around.

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

use rayon::prelude::*;
use serde::Serialize;

use crate::math::Vec3;
use crate::mesh::{surface, Surface};
use crate::progress::Step;
use crate::recipe::RockError;
use crate::rock::{Around, Block, Grain, Owner, FRAGMENT};
use crate::section::{ThinSection, NOT_A_GRAIN};

/// One row per grain of the section, in the order of the numbers of the grain map. Values are NaN for
/// the grains of the matrix, and for veins, whose end is unknown. A grain of a fragment of rock ends where the
/// fragment was broken.
#[derive(Clone, Debug, Default)]
pub struct TrueGrains {
    pub grain: Vec<u32>,
    /// Before any alteration.
    pub mineral: Vec<String>,
    pub matrix: Vec<bool>,
    pub volume_um3: Vec<f64>,
    /// Of the ball of the same volume.
    pub diameter_um: Vec<f64>,
    /// Axes of the ellipsoid that spreads the same way.
    pub length_um: Vec<f64>,
    pub breadth_um: Vec<f64>,
    pub thickness_um: Vec<f64>,
    /// Of the disc of the same area as its cut.
    pub seen_diameter_um: Vec<f64>,
    /// Share of its volume that the slide holds.
    pub in_slide: Vec<f64>,
    /// Such grains in each cubic millimetre of rock, told by this one: large ones are met more often, so each
    /// stands for fewer.
    pub per_mm3: Vec<f64>,
    cut: Vec<bool>,
}

/// A cube that no grain holds.
pub const NO_MATTER: u8 = u8::MAX;

/// The rock around the slide, cut in small cubes.
#[derive(Clone, Debug)]
pub struct Volume {
    /// Along x, y, and downwards.
    pub size: [usize; 3],
    /// Height of the top above the bottom of the slide.
    pub top_um: f64,
    /// Rank of the material of each cube, before alteration, or [`NO_MATTER`].
    pub material: Vec<u8>,
    /// Number in the grain map, 0 for a hole.
    pub grain: Vec<u32>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Shares {
    /// Part of the area of the section.
    pub seen: f64,
    /// Part of the volume of the slide.
    pub slide: f64,
    /// Asked by the recipe, before alteration, what the fragments of rock hold included. None for the minerals that only
    /// alteration brings.
    pub recipe: Option<f64>,
}

/// Mean diameters, every grain counting the same.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Diameters {
    /// Of the cuts, for the grains that the edge of the image does not cut.
    pub seen: Option<f64>,
    /// Real one of the same grains.
    pub met: Option<f64>,
    /// Real one of all the grains of the rock: a slide meets the large ones more often. Drawn from
    /// every grain met, each counting for those that the slide misses.
    pub rock: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct TrueGroup {
    pub share: Shares,
    /// Outside the matrix, with a known volume.
    pub grains: usize,
    pub diameter_um: Option<Diameters>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TrueStats {
    /// From the most abundant.
    pub minerals: Vec<(String, TrueGroup)>,
    pub all_diameter_um: Option<Diameters>,
}

/// Surfaces of a piece of rock, in the frame of the section: x and y as in the image, z upwards with
/// the slide between 0 and its thickness.
#[derive(Clone, Debug)]
pub struct Solid {
    pub surface: Surface,
    /// Number of the grain of each label from 1. Those of the grain map come first; the numbers beyond
    /// `known` are grains that the slide misses.
    pub grains: Vec<u32>,
    pub minerals: Vec<String>,
    pub known: u32,
    /// Label of small cubes that fill the block, if they were asked for: x first, then y, then from the bottom to the top.
    pub cubes: Vec<u32>,
    /// Number of cubes along each axis.
    pub cubes_size: [usize; 3],
}

/// Counts from the image alone.
struct Seen {
    pixels: u64,
    /// One of its pixels.
    pixel: usize,
    cut: bool,
}

/// Pores of a box of rock. Shares are parts of their volume.
#[derive(Clone, Debug, PartialEq)]
pub struct PoreNetwork {
    /// Of the rock.
    pub share: f64,
    pub pores: usize,
    pub largest: f64,
    /// In the pores that join two opposite sides, along x, y and z.
    pub crossing: [f64; 3],
    /// Pores of the plane in the middle of the slide, and those that meet another of them elsewhere in the rock.
    pub seen: usize,
    pub seen_joined: usize,
    /// Side of the voxels.
    pub step_um: Vec3,
}

/// Number of the group of each void voxel, x first; voxels meet by their faces. The number is that of its first voxel.
fn groups(void: &[bool], [nx, ny, _]: [usize; 3]) -> Vec<u32> {
    let mut up: Vec<u32> = (0..void.len() as u32).collect();
    fn root(up: &mut [u32], mut k: u32) -> u32 {
        while up[k as usize] != k {
            up[k as usize] = up[up[k as usize] as usize];
            k = up[k as usize];
        }
        k
    }
    for at in (0..void.len()).filter(|&at| void[at]) {
        let before = [(at % nx > 0, 1), (at / nx % ny > 0, nx), (at >= nx * ny, nx * ny)];
        for (_, back) in before.into_iter().filter(|&(inside, back)| inside && void[at - back]) {
            let (a, b) = (root(&mut up, at as u32), root(&mut up, (at - back) as u32));
            up[a.max(b) as usize] = a.min(b);
        }
    }
    (0..up.len() as u32).map(|k| root(&mut up, k)).collect()
}

fn network(void: &[bool], size: [usize; 3], step_um: Vec3) -> PoreNetwork {
    let [nx, ny, nz] = size;
    let group = groups(void, size);
    let mut volume = vec![0usize; void.len()];
    // Sides that each group touches, two bits for each direction.
    let mut sides = vec![0u8; void.len()];
    for at in (0..void.len()).filter(|&at| void[at]) {
        let g = group[at] as usize;
        volume[g] += 1;
        for (k, (c, n)) in
            [(at % nx, nx), (at / nx % ny, ny), (at / nx / ny, nz)].into_iter().enumerate()
        {
            sides[g] |= u8::from(c == 0) << (2 * k) | u8::from(c + 1 == n) << (2 * k + 1);
        }
    }
    let total: usize = volume.iter().sum();
    let part = |n: usize| if total > 0 { n as f64 / total as f64 } else { 0.0 };
    let crossing = std::array::from_fn(|k| {
        let both = |g: &usize| sides[*g] >> (2 * k) & 3 == 3;
        part((0..volume.len()).filter(both).map(|g| volume[g]).sum())
    });
    let layer = nz / 2 * nx * ny..(nz / 2 + 1) * nx * ny;
    let seen = groups(&void[layer.clone()], [nx, ny, 1]);
    let mut pairs: Vec<(u32, u32)> = (0..nx * ny)
        .filter(|&at| void[layer.start + at])
        .map(|at| (group[layer.start + at], seen[at]))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    PoreNetwork {
        share: total as f64 / void.len() as f64,
        pores: volume.iter().filter(|&&v| v > 0).count(),
        largest: part(volume.iter().copied().max().unwrap_or(0)),
        crossing,
        seen: pairs.len(),
        seen_joined: pairs
            .chunk_by(|a, b| a.0 == b.0)
            .filter(|c| c.len() > 1)
            .map(<[_]>::len)
            .sum(),
        step_um,
    }
}

/// The rocks that fragments are pieces of, grown around the slide.
struct Parents<'a> {
    block: &'a Block,
    around: &'a Around<'a>,
    /// Rank of the fragments among the materials, and of the first material of their rock.
    inside: Vec<(usize, usize, Around<'a>)>,
}

impl<'a> Parents<'a> {
    /// Grain of the parent rock at a point of a fragment, and its rank among the materials of the block.
    fn owner(&self, grain: &Grain, p: Vec3) -> Option<(Owner, usize)> {
        let (_, shift, inside) = self.inside.iter().find(|i| i.0 == grain.material)?;
        let (_, _, q) = self.block.enter_grain(grain, self.around.drawn(grain, p)?)?;
        let owner = inside.owner(q)?;
        Some((owner, shift + owner.material))
    }

    /// Rock of a fragment, and the place in the section of what the fragment holds of it, around a point.
    fn of(
        &self,
        fragment: u32,
        near: Vec3,
    ) -> Option<(&Around<'a>, impl Fn(Vec3) -> Option<Vec3> + Sync + '_)> {
        let material = self.block.grains[fragment as usize].material;
        let inside = &self.inside.iter().find(|i| i.0 == material)?.2;
        let leave = self.block.leave(fragment, near)?;
        let holds = self.around.reach_of(fragment)?;
        Some((inside, move |q| leave(q).filter(|&p| holds(p))))
    }
}

impl ThinSection {
    fn block_size(&self) -> [f64; 2] {
        let reach = self.folding().reach();
        [self.columns as f64 * self.step_um, self.rows as f64 * self.step_um + 2.0 * reach]
    }

    fn seen(&self, particles: bool) -> BTreeMap<u32, Seen> {
        let (width, height) = (self.options.width_px, self.options.height_px);
        let map = if particles { self.particle_map() } else { self.grain_map() };
        let mut out = BTreeMap::new();
        for (at, &number) in map.iter().enumerate().filter(|(_, n)| **n > 0) {
            let (i, j) = (at % width, at / width);
            let s = out.entry(number).or_insert(Seen { pixels: 0, pixel: at, cut: false });
            s.pixels += 1;
            s.cut |= i == 0 || j == 0 || i + 1 == width || j + 1 == height;
        }
        out
    }

    /// Real size of every grain visible in the section. With `particles`, a fragment of rock counts as
    /// one grain.
    pub fn true_grains(&self, particles: bool) -> Result<TrueGrains, RockError> {
        let size = self.block_size();
        let around = Around::new(&self.block, size, None)?;
        let seen = self.seen(particles);
        // Volumes in the slide, from the layers that the light crosses.
        let mut held = vec![0.0f64; self.block.grains.len()];
        for l in self.layers().iter().filter(|l| l.grain != NOT_A_GRAIN) {
            let whole = self.block.grains[l.grain as usize].parent.filter(|_| particles);
            held[whole.unwrap_or(l.grain) as usize] += f64::from(l.thickness_um);
        }
        let within = self.parents_around(&around, None)?;
        let from = self.block.adopted_from();
        let numbers: Vec<(u32, usize)> = seen.iter().map(|(&n, s)| (n, s.pixel)).collect();
        let bodies: Vec<_> = numbers
            .par_iter()
            .with_max_len(8)
            .map(|&(n, pixel)| {
                if let Some(&(fragment, inner)) = from.get(&(n - 1)) {
                    let (parent, broken) = within.of(fragment, self.place_of(pixel))?;
                    parent.body(inner, broken)
                } else if self.is_matrix(n - 1) {
                    None
                } else {
                    around.body(n - 1, Some)
                }
            })
            .collect();
        let mut out = TrueGrains::default();
        let pixel = self.options.pixel_um;
        for ((number, seen), body) in seen.iter().zip(bodies) {
            let rank = *number as usize - 1;
            let grain = &self.block.grains[rank];
            let get = |f: fn(&crate::rock::Body) -> f64| body.as_ref().map_or(f64::NAN, f);
            let volume = get(|b| b.volume_um3);
            out.grain.push(*number);
            out.mineral.push(self.block.materials[grain.material].name().to_owned());
            out.matrix.push(self.is_matrix(*number - 1));
            out.volume_um3.push(volume);
            out.diameter_um.push((6.0 * volume / PI).cbrt());
            out.length_um.push(get(|b| b.length_um));
            out.breadth_um.push(get(|b| b.breadth_um));
            out.thickness_um.push(get(|b| b.thickness_um));
            out.seen_diameter_um.push((4.0 * seen.pixels as f64 / PI).sqrt() * pixel);
            let share = held[rank] * self.step_um * self.step_um / volume;
            out.in_slide.push(if share.is_nan() { share } else { share.min(1.0) });
            out.per_mm3.push(body.map_or(f64::NAN, |b| {
                // A map shows a grain where it fills most of the thickness: as many as a plane would cut,
                // whatever the thickness of the slide.
                let [x, y, z] = b.extent_um;
                1e9 / ((size[0] + x) * (size[1] + y) * z)
            }));
            out.cut.push(seen.cut);
        }
        Ok(out)
    }

    /// Real sizes and shares beside those that the section shows.
    pub fn true_stats(&self, particles: bool) -> Result<TrueStats, RockError> {
        let table = self.true_grains(particles)?;
        let diameters = |inside: &dyn Fn(usize) -> bool| {
            let rows: Vec<usize> = (0..table.grain.len())
                .filter(|&k| !table.matrix[k] && table.per_mm3[k].is_finite() && inside(k))
                .collect();
            let mean = |values: &[f64], weight: &dyn Fn(usize) -> f64| {
                let total: f64 = rows.iter().map(|&k| weight(k)).sum();
                let sum: f64 = rows.iter().map(|&k| weight(k) * values[k]).sum();
                (total > 0.0).then(|| sum / total)
            };
            let whole = |k: usize| f64::from(u8::from(!table.cut[k]));
            let rock = mean(&table.diameter_um, &|k| table.per_mm3[k]);
            let found = rock.map(|rock| Diameters {
                seen: mean(&table.seen_diameter_um, &whole),
                met: mean(&table.diameter_um, &whole),
                rock,
            });
            (rows.len(), found)
        };
        let materials = &self.block.materials;
        // Fragments of rock are described by the minerals they hold, or count as such.
        let kind = |grain: u32, material: u16| -> usize {
            match self.block.grains[grain as usize].parent.filter(|_| particles) {
                Some(whole) => self.block.grains[whole as usize].material,
                None => usize::from(material),
            }
        };
        let mut slide = vec![0.0f64; materials.len()];
        for l in self.layers().iter().filter(|l| l.grain != NOT_A_GRAIN) {
            slide[kind(l.grain, l.material)] += f64::from(l.thickness_um);
        }
        let mut seen = vec![0.0f64; materials.len()];
        let mains = self.per_pixel(|main, _| main.map(|l| kind(l.grain, l.material)));
        for m in mains.iter().flatten() {
            seen[*m] += 1.0 / mains.len() as f64;
        }
        let total: f64 = slide.iter().sum();
        // Phases of the recipe come first; those of the parent rocks of fragments follow.
        let own = self.recipe_phases();
        let mut asked: Vec<f64> = materials.iter().map(|m| m.phase.fraction).collect();
        asked[own..].fill(0.0);
        if !particles {
            // A fragment brings the minerals of its parent rock.
            for (fragment, first, inside) in self.block.parents() {
                let part = materials[fragment].phase.fraction;
                for (k, material) in inside.materials.iter().enumerate() {
                    asked[first + k] = part * material.phase.fraction;
                }
            }
        }
        let mut minerals: Vec<(String, TrueGroup)> = Vec::new();
        for (m, material) in materials.iter().enumerate() {
            if material.phase.mineral == FRAGMENT && !particles {
                continue;
            }
            let name = material.name();
            let recipe = (asked[m] > 0.0).then_some(asked[m]);
            let at = minerals.iter().position(|o| o.0 == name).unwrap_or_else(|| {
                let (grains, diameter_um) = if material.is_void() {
                    (0, None)
                } else {
                    diameters(&|k| table.mineral[k] == name)
                };
                let share = Shares { seen: 0.0, slide: 0.0, recipe: None };
                minerals.push((name.to_owned(), TrueGroup { share, grains, diameter_um }));
                minerals.len() - 1
            });
            let share = &mut minerals[at].1.share;
            share.seen += seen[m];
            share.slide += slide[m] / total;
            if let Some(v) = recipe {
                share.recipe = Some(share.recipe.unwrap_or(0.0) + v);
            }
        }
        minerals.retain(|(_, g)| g.share.slide > 0.0 || g.share.recipe.is_some());
        minerals.sort_by(|a, b| b.1.share.slide.total_cmp(&a.1.share.slide));
        Ok(TrueStats { minerals, all_diameter_um: diameters(&|_| true).1 })
    }

    /// Middle of the slide under a pixel, before folding.
    fn place_of(&self, pixel: usize) -> Vec3 {
        let width = self.options.width_px;
        let [x, y] =
            [pixel % width, pixel / width].map(|v| (v as f64 + 0.5) * self.options.pixel_um);
        let z = self.block.base_um + 0.5 * self.options.thickness_um;
        [x, self.folding().undo(x, y).0, z]
    }

    /// The parent rocks of the fragments, grown as [`Around::new`] says.
    fn parents_around<'a>(
        &'a self,
        around: &'a Around<'a>,
        heights: Option<[f64; 2]>,
    ) -> Result<Parents<'a>, RockError> {
        let parents = self.block.parents().map(|(m, shift, inside)| {
            Ok((m, shift, Around::new(inside, inside.sides(), heights)?))
        });
        Ok(Parents {
            block: &self.block,
            around,
            inside: parents.collect::<Result<_, RockError>>()?,
        })
    }

    /// A block of the rock as deep as asked, with the slide in its middle. `points` are counted along
    /// its longest side. With `particles`, a fragment of rock is one grain. `cubes`: how many small cubes to give
    /// along the longest side, 0 for none.
    pub fn solid_block(
        &self,
        depth_um: f64,
        points: usize,
        particles: bool,
        cubes: usize,
    ) -> Result<Solid, RockError> {
        let depth = depth_um.max(self.options.thickness_um);
        let bottom = self.block.base_um + 0.5 * (self.options.thickness_um - depth);
        let around = Around::new(&self.block, self.block_size(), Some([bottom, bottom + depth]))?;
        let [width, height] = [self.columns, self.rows].map(|v| v as f64 * self.step_um);
        let low = [0.0, 0.0, bottom];
        let within = match particles {
            true => None,
            false => Some(self.parents_around(&around, Some([bottom, bottom + depth]))?),
        };
        // Grain of the rock, then number from 1 of the one of the parent rock if it is a fragment.
        type Key = (u32, u32, usize);
        let ask = |p: Vec3| -> Option<Key> {
            let owner = around.owner(p)?;
            let inner = within.as_ref().and_then(|w| w.owner(around.grain_of(owner)?, p));
            let key = inner.map_or((owner.grain, 0, owner.material), |(o, material)| {
                (owner.grain, o.grain + 1, material)
            });
            (!self.block.materials[key.2].is_void()).then_some(key)
        };
        let (owners, size, step) = self.sampled(low, [width, height, depth], points, ask);
        let sides = [width, height, depth];
        let longest = sides.into_iter().fold(0.0, f64::max);
        let cubes_size = sides.map(|v| match cubes {
            0 => 0,
            _ => ((v / longest * cubes as f64).round() as usize).max(1),
        });
        let folding = self.folding();
        let area = cubes_size[0] * cubes_size[1];
        let inside = Step::new("inside", (area * cubes_size[2]) as u64);
        let held: Vec<Option<Key>> = (0..area * cubes_size[2])
            .into_par_iter()
            .with_min_len(256)
            .map(|n| {
                inside.tick_at(n);
                let cell = [n % cubes_size[0], n % area / cubes_size[0], n / area];
                let p: Vec3 = std::array::from_fn(|k| {
                    low[k] + (cell[k] as f64 + 0.5) * sides[k] / cubes_size[k] as f64
                });
                ask([p[0], folding.undo(p[0], p[1]).0, p[2]])
            })
            .collect();
        drop(inside);
        let mut keys: Vec<Key> = owners.iter().chain(&held).flatten().copied().collect();
        keys.par_sort_unstable();
        keys.dedup();
        let label = |o: &Option<Key>| o.map_or(0, |o| keys.partition_point(|k| *k < o) as u32 + 1);
        let labels: Vec<u32> = owners.par_iter().map(label).collect();
        let cubes = held.par_iter().map(label).collect();
        // Grains of parent rocks that no slide met have no number yet.
        let mut spare = keys.iter().map(|k| k.0 + 1).max().unwrap_or(0).max(around.count());
        let grains = keys
            .iter()
            .map(|&(grain, inner, _)| match inner {
                0 => grain + 1,
                _ => self.block.adopted_as(grain, inner - 1).map_or_else(
                    || {
                        spare += 1;
                        spare
                    },
                    |rank| rank + 1,
                ),
            })
            .collect();
        Ok(Solid {
            surface: surface(
                &labels,
                size,
                self.over_slide(low),
                step,
                self.block.set.solid.smoothing,
            ),
            grains,
            minerals: keys.iter().map(|k| self.solid_name(k.2)).collect(),
            known: self.block.grains.len() as u32,
            cubes,
            cubes_size,
        })
    }

    /// The rock in small cubes of side `step_um`, with the slide in the middle, layer by layer from the top. A layer
    /// is written row by row, as an image. Cubes that would stick out of the box are left out.
    pub fn volume(
        &self,
        depth_um: f64,
        step_um: f64,
        particles: bool,
        most_cubes: usize,
    ) -> Result<Volume, RockError> {
        let depth = depth_um.max(step_um);
        let [width, height] = [self.columns, self.rows].map(|v| v as f64 * self.step_um);
        let count = [width, height, depth].map(|v| (v / step_um + 1e-6).floor() as usize);
        let cubes = count.iter().map(|&n| n as f64).product::<f64>();
        if cubes < 1.0 {
            return Err(RockError::Recipe(format!("step_um is wider than the section: {step_um}")));
        }
        if cubes > most_cubes as f64 {
            return Err(RockError::Recipe(format!(
                "this volume holds {} x {} x {} cubes, more than most_cubes ({most_cubes}): make step_um larger",
                count[0], count[1], count[2]
            )));
        }
        let middle = self.block.base_um + 0.5 * self.options.thickness_um;
        let bottom = middle - 0.5 * count[2] as f64 * step_um;
        let top = bottom + count[2] as f64 * step_um;
        let slide = [self.block.base_um, self.block.base_um + self.options.thickness_um];
        let heights = [bottom.min(slide[0]), top.max(slide[1])];
        let around = Around::new(&self.block, self.block_size(), Some(heights))?;
        let within = self.parents_around(&around, Some(heights))?;
        let folding = self.folding();
        let area = count[0] * count[1];
        let mut out = Volume {
            size: count,
            top_um: top - self.block.base_um,
            material: Vec::with_capacity(area * count[2]),
            grain: Vec::with_capacity(area * count[2]),
        };
        // Grains of parent rocks that no slide met have no number yet.
        let mut spare: HashMap<(u32, u32), u32> = HashMap::new();
        let first_spare = around.count() + 1;
        let step = Step::new("cubes", count[2] as u64);
        for layer in 0..count[2] {
            step.tick(1);
            let z = top - (layer as f64 + 0.5) * step_um;
            // Material, number if it is known, and otherwise the fragment and the grain in its parent rock.
            type Found = (u8, Result<u32, (u32, u32)>);
            let found: Vec<Found> = (0..area)
                .into_par_iter()
                .with_min_len(256)
                .map(|n| {
                    let [x, y] = [n % count[0], n / count[0]].map(|v| (v as f64 + 0.5) * step_um);
                    let p = [x, folding.undo(x, y).0, z];
                    let Some(owner) = around.owner(p) else { return (NO_MATTER, Ok(0)) };
                    let inner = around.grain_of(owner).and_then(|g| within.owner(g, p));
                    let material = inner.map_or(owner.material, |(_, m)| m);
                    let number = match inner {
                        Some(_) if particles => Ok(owner.grain + 1),
                        _ if self.block.materials[material].is_void() => Ok(0),
                        None => Ok(owner.grain + 1),
                        Some((o, _)) => match self.block.adopted_as(owner.grain, o.grain) {
                            Some(rank) => Ok(rank + 1),
                            None => Err((owner.grain, o.grain)),
                        },
                    };
                    (material as u8, number)
                })
                .collect();
            for (material, number) in found {
                out.material.push(material);
                out.grain.push(number.unwrap_or_else(|key| {
                    let next = first_spare + spare.len() as u32;
                    *spare.entry(key).or_insert(next)
                }));
            }
        }
        Ok(out)
    }

    /// How the pores meet in the rock, over the area of the section and a depth centred on the slide.
    pub fn pore_network(&self, depth_um: f64, points: usize) -> Result<PoreNetwork, RockError> {
        let depth = depth_um.max(self.options.thickness_um);
        let bottom = self.block.base_um + 0.5 * (self.options.thickness_um - depth);
        let around = Around::new(&self.block, self.block_size(), Some([bottom, bottom + depth]))?;
        let [width, height] = [self.columns, self.rows].map(|v| v as f64 * self.step_um);
        let low = [0.0, 0.0, bottom];
        let (void, size, step) = self.sampled(low, [width, height, depth], points, |p| {
            around.owner(p).is_some_and(|o| self.block.materials[o.material].is_void())
        });
        Ok(network(&void, size, step))
    }

    /// One whole grain, by its number in the grain map or in the particle map.
    pub fn solid_grain(&self, number: u32, points: usize) -> Result<Solid, RockError> {
        let fail = |m: String| Err(RockError::Recipe(m));
        let rank = number.wrapping_sub(1);
        let Some(grain) = self.block.grains.get(rank as usize) else {
            return fail(format!("no grain {number} in this section"));
        };
        let around = Around::new(&self.block, self.block_size(), None)?;
        let within = self.parents_around(&around, None)?;
        type Reaches<'a> = Box<dyn Fn(Vec3) -> bool + Sync + 'a>;
        let found: Option<((Vec3, Vec3), Reaches)> = if let Some(&(fragment, inner)) =
            self.block.adopted_from().get(&rank)
        {
            let map = self.grain_map();
            let Some(pixel) = map.iter().position(|&n| n == number) else {
                return fail(format!("no grain {number} in this section"));
            };
            let place = self.place_of(pixel);
            within.of(fragment, place).and_then(|(parent, broken)| {
                let bounds = parent.bounds(inner, &broken)?;
                let reaches = parent.reach_of(inner)?;
                let holds: Reaches = Box::new(move |p| {
                    self.block.enter(fragment, p).is_some_and(|(_, _, q)| {
                        // The same grain comes back where the parent rock repeats.
                        reaches(q)
                            && broken(q).is_some_and(|b| (0..2).all(|k| (b[k] - p[k]).abs() < 1e-3))
                    })
                });
                Some((bounds, holds))
            })
        } else {
            let bounds = around.bounds(rank, Some).map(|(low, high)| {
                // Where the rock flowed, the grain lies a little farther than where it was drawn.
                let more = around.longest_shift();
                let wider = |v: Vec3, by: f64| [v[0] + by, v[1] + by, v[2]];
                (wider(low, -more), wider(high, more))
            });
            let reaches = around.reach_of(rank).map(|reaches| {
                let around = &around;
                Box::new(move |p| around.drawn(grain, p).is_some_and(&reaches)) as Reaches
            });
            bounds.zip(reaches)
        };
        let Some(((mut low, high), reaches)) = found else {
            return fail(format!("nothing is left of grain {number}"));
        };
        // Folding slides columns of rock along y.
        let reach = self.folding().reach();
        low[1] -= 2.0 * reach;
        let size = std::array::from_fn(|k| high[k] - low[k]);
        let (owners, size, step) = self.sampled(low, size, points, |p| reaches(p).then_some(()));
        let labels: Vec<u32> = owners.iter().map(|o| u32::from(o.is_some())).collect();
        Ok(Solid {
            surface: surface(
                &labels,
                size,
                self.over_slide(low),
                step,
                self.block.set.solid.smoothing,
            ),
            grains: vec![number],
            minerals: vec![self.solid_name(grain.material)],
            known: self.block.grains.len() as u32,
            cubes: Vec::new(),
            cubes_size: [0; 3],
        })
    }

    /// Heights count from the bottom of the slide.
    fn over_slide(&self, low: Vec3) -> Vec3 {
        [low[0], low[1], low[2] - self.block.base_um]
    }

    fn solid_name(&self, material: usize) -> String {
        self.block.materials[material].name().to_owned()
    }

    /// Asks a question at the centres of the voxels of a box of the section.
    fn sampled<T: Send>(
        &self,
        low: Vec3,
        size: Vec3,
        points: usize,
        ask: impl Fn(Vec3) -> T + Sync,
    ) -> (Vec<T>, [usize; 3], Vec3) {
        let side = size.iter().copied().fold(0.0, f64::max) / points.max(2) as f64;
        let count = size.map(|v| (v / side).round().max(1.0) as usize);
        let step: Vec3 = std::array::from_fn(|k| size[k] / count[k] as f64);
        let folding = self.folding();
        let told = Step::new("cubes", count.iter().product::<usize>() as u64);
        let values = (0..count.iter().product())
            .into_par_iter()
            .with_min_len(256)
            .map(|n: usize| {
                told.tick_at(n);
                let c = [n % count[0], n / count[0] % count[1], n / count[0] / count[1]];
                let p: Vec3 = std::array::from_fn(|k| low[k] + (c[k] as f64 + 0.5) * step[k]);
                ask([p[0], folding.undo(p[0], p[1]).0, p[2]])
            })
            .collect();
        (values, count, step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_holes_that_meet_under_the_slide() {
        // A tunnel in the shape of a U crosses the middle twice; another hole stays alone.
        let size = [9, 5, 5];
        let mut void = vec![false; 9 * 5 * 5];
        let at = |x: usize, y: usize, z: usize| (z * 5 + y) * 9 + x;
        for z in 0..4 {
            (void[at(1, 2, z)], void[at(5, 2, z)]) = (true, true);
        }
        (1..=5).for_each(|x| void[at(x, 2, 0)] = true);
        void[at(8, 4, 2)] = true;
        let found = network(&void, size, [1.0; 3]);
        assert_eq!((found.pores, found.seen, found.seen_joined), (2, 3, 2));
        assert_eq!(found.crossing, [0.0; 3]);
        assert!((found.largest - 11.0 / 12.0).abs() < 1e-12);
        (0..9).for_each(|x| void[at(x, 2, 0)] = true);
        assert!((network(&void, size, [1.0; 3]).crossing[0] - 15.0 / 16.0).abs() < 1e-12);
    }
}
