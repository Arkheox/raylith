//! Cutting a thin section: what the light meets under each point, from bottom to top.

use std::cell::RefCell;

use rayon::prelude::*;
use serde::Serialize;

use crate::breaks::{dashes, Breaks};
use crate::catalog::Catalog;
use crate::math::*;
use crate::progress::Step;
use crate::recipe::{Fold, Patches, Rock, RockError, Shear};
use crate::rock::{
    Around, Block, Grain, Hit, Material, Nearby, Patch, Plane, State, AIR, GUEST, PORE,
};
use crate::settings::Settings;

/// Depth samples per point. Interfaces between two samples are then located by bisection.
pub(crate) const NOT_A_GRAIN: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct CutOptions {
    pub width_px: usize,
    pub height_px: usize,
    pub pixel_um: f64,
    pub thickness_um: f64,
    /// Samples per pixel along each axis.
    pub supersample: usize,
    pub seed: u64,
}

/// One homogeneous layer crossed by the light.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// `u32::MAX` for secondary minerals too small to be grains of their own.
    pub grain: u32,
    /// Rank of the mineral among the materials of the block. `u16::MAX` for secondary minerals.
    pub material: u16,
    /// See [`Hit::twin`].
    pub twin: u8,
    pub thickness_um: f32,
    /// Slow vibration direction from x, radians.
    pub angle: f32,
    /// Turn of the crystal about the light path that `angle` includes, radians.
    pub bend: f32,
    /// In a slide cut across another one: turn of the crystal about the upright of the rock, by folds and flow, that
    /// `angle` also includes, radians. See [`ThinSection::turn_of`].
    pub flow: f32,
    /// Molar fraction that the recipe gives (An, Fo, En...); NaN when it is fixed.
    pub composition: f32,
    pub n_slow: f32,
    pub n_fast: f32,
    /// Optical densities (natural log, intensity) in the blue, green and red bands.
    pub density_slow: [f32; 3],
    pub density_fast: [f32; 3],
}

/// A cut section, ready to be observed any number of times.
pub struct ThinSection {
    pub options: CutOptions,
    pub block: Block,
    /// Sample grid: pixels times supersampling.
    pub(crate) columns: usize,
    pub(crate) rows: usize,
    pub(crate) step_um: f64,
    first: Vec<u32>,
    layers: Vec<Layer>,
    /// Fraction of light stopped by cracks and cloudiness.
    pub(crate) dirt: Vec<[f32; 3]>,
    /// Part of it that comes from cracks: their optical density.
    pub(crate) cracked: Vec<f32>,
    /// What crushed contacts add to `cracked`; empty without any.
    pub(crate) crushed: Vec<f32>,
    /// Other parts of it.
    pub(crate) inside: Vec<Inside>,
    /// See [`crate::recipe::Mosaic::matrix`].
    pub(crate) matrix: bool,
    fold: Option<Fold>,
    phases: usize,
    /// Uppermost grain of each sample, for reflected light.
    pub(crate) top: Vec<u32>,
    pub(crate) top_material: Vec<u16>,
    /// How far the contacts between grains are opened, and stained, 0..1.
    pub(crate) contacts: [f64; 3],
}

/// Optical densities of what is seen inside the grains, green light, over the whole thickness.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inside {
    pub cleavage: f32,
    /// Bubbles, fine flat inclusions, strings of magnetite.
    pub inclusions: f32,
    /// Clouds in the crystals, and stains.
    pub alteration: f32,
}

/// Side of a tile of rays, in samples. It changes the speed only, never the image.
const TILE: usize = 4;

/// A fragment, the place of the middle of the tile in its parent rock, and the crystals there.
type Inner = (u32, [f64; 2], Patch);

/// Rays close to each other, and the crystals that they may meet.
struct Tile<'a> {
    block: &'a Block,
    middle: [f64; 2],
    radius: f64,
    patch: Patch,
    /// The same inside the fragments of rock met so far.
    inside: RefCell<Vec<Inner>>,
}

impl<'a> Tile<'a> {
    fn new(block: &'a Block, middle: [f64; 2], half: f64) -> Self {
        // Rays pass at the middle of the samples; the few that a fold or a splinter takes away look by themselves.
        let radius = 1.1 * half;
        let patch = block.patch(middle, radius);
        Self { block, middle, radius, patch, inside: RefCell::default() }
    }

    fn holds(&self, middle: [f64; 2], [x, y]: [f64; 2]) -> bool {
        (x - middle[0]).hypot(y - middle[1]) <= self.radius
    }

    fn crystals_near(&self, at: [f64; 2]) -> Nearby {
        if self.holds(self.middle, at) {
            self.block.crystals_among(&self.patch, at[0], at[1])
        } else {
            self.block.crystals_near(at[0], at[1])
        }
    }

    /// Inside a fragment, where the ray at `p` passes at `q`.
    fn crystals_inside(&self, fragment: u32, inside: &Block, p: Vec3, q: Vec3) -> Nearby {
        let mut known = self.inside.borrow_mut();
        let at = known.iter().position(|k| k.0 == fragment).or_else(|| {
            let (_, _, m) = self.block.enter(fragment, [self.middle[0], self.middle[1], p[2]])?;
            let middle = [m[0], m[1]];
            known.push((fragment, middle, inside.patch(middle, self.radius)));
            Some(known.len() - 1)
        });
        match at.map(|at| &known[at]) {
            Some((_, middle, patch)) if self.holds(*middle, [q[0], q[1]]) => {
                inside.crystals_among(patch, q[0], q[1])
            }
            // The other side of a parent rock that repeats.
            _ => inside.crystals_near(q[0], q[1]),
        }
    }
}

struct Column {
    layers: Vec<Layer>,
    dirt: [f32; 3],
    cracked: f32,
    inside: Inside,
    top: u32,
    top_material: u16,
}

impl ThinSection {
    pub fn cut(rock: &Rock, catalog: &Catalog, options: CutOptions) -> Result<Self, RockError> {
        let changed;
        let catalog = if rock.minerals.is_empty() {
            catalog
        } else {
            changed = catalog.with(&rock.minerals)?;
            &changed
        };
        let fail = |m: &str| Err(RockError::Recipe(m.into()));
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if options.width_px == 0 || options.height_px == 0 || options.supersample == 0 {
            return fail("image size and supersample must be at least 1");
        }
        if !positive(options.pixel_um) || !positive(options.thickness_um) {
            return fail("pixel_um and thickness_um must be positive");
        }
        let ss = options.supersample;
        let (columns, rows) = (options.width_px * ss, options.height_px * ss);
        if columns.saturating_mul(rows) > 400_000_000 {
            return fail("image too large: cut several smaller sections");
        }
        let step_um = options.pixel_um / ss as f64;
        let folding = Folding::new(rock.foliation.fold, options.seed, &rock.settings);
        let block = Block::new(
            rock,
            catalog,
            columns as f64 * step_um,
            rows as f64 * step_um + 2.0 * folding.reach,
            options.thickness_um,
            options.seed,
        )?;
        Self::through(rock, block, options)
    }

    /// More slides cut below this one in the same block of rock, `gap_um` lost between two of them, as in serial
    /// sections. A grain keeps its number from one to the next.
    pub fn series(&self, rock: &Rock, more: usize, gap_um: f64) -> Result<Vec<Self>, RockError> {
        if !gap_um.is_finite() || gap_um < 0.0 {
            return Err(RockError::Recipe("gap_um must be 0 or more".into()));
        }
        let step = self.options.thickness_um + gap_um;
        let bottoms: Vec<f64> = (1..=more).map(|k| self.block.base_um - k as f64 * step).collect();
        let Some(&lowest) = bottoms.last() else { return Ok(Vec::new()) };
        let size = [self.columns, self.rows].map(|v| v as f64 * self.step_um);
        let size = [size[0], size[1] + 2.0 * self.folding().reach()];
        let heights = [lowest, self.block.base_um + self.options.thickness_um];
        let mut stack = Around::new(&self.block, size, Some(heights))?.stack(&bottoms, heights)?;
        let mut out: Vec<Self> = Vec::with_capacity(more);
        for bottom in bottoms {
            if let Some(before) = out.last() {
                stack.learn(&before.block);
            }
            stack.lower(bottom)?;
            out.push(Self::through(rock, stack.clone(), self.options)?);
        }
        Ok(out)
    }

    /// Slides cut across this one in the same block of rock, which keeps its grains and their numbers. The block is as
    /// wide and high as this slide, and `depth_um` deep, half above it and half below. `planes` count from the
    /// corner of the image, and from the middle of this slide.
    pub fn across(
        &self,
        rock: &Rock,
        planes: &[Plane],
        depth_um: f64,
        pixel_um: f64,
        supersample: usize,
    ) -> Result<Vec<Self>, RockError> {
        let fail = |m: String| Err(RockError::Recipe(m));
        let sides = [self.columns, self.rows].map(|v| v as f64 * self.step_um);
        let half = [0.5 * sides[0], 0.5 * sides[1], 0.5 * depth_um];
        let slack = pixel_um + 0.5 * self.options.thickness_um;
        for plane in planes {
            for k in 0..4 {
                let u = if k & 1 == 0 { -0.5 } else { 0.5 } * plane.size[0];
                let v = if k & 2 == 0 { -0.5 } else { 0.5 } * plane.size[1];
                let corner = apply(&plane.frame, [u, v, 0.0]);
                let middle = [half[0], half[1], 0.0];
                if (0..3).any(|k| (corner[k] + plane.middle[k] - middle[k]).abs() > half[k] + slack)
                {
                    return fail(format!(
                        "this slide leaves the block of rock, {:.0} x {:.0} um and {depth_um:.0} um deep: make it \
                         smaller, move it, or raise depth_um",
                        sides[0], sides[1]
                    ));
                }
            }
        }
        let middle = self.block.base_um + 0.5 * self.options.thickness_um;
        let least = 0.5 * self.options.thickness_um;
        let deep = (0.5 * depth_um).max(least);
        let heights = [middle - deep, middle + deep];
        let size = [sides[0], sides[1] + 2.0 * self.folding().reach()];
        let step = Step::new("block", 0);
        let around = Around::new(&self.block, size, Some(heights))?;
        let planes: Vec<Plane> = planes
            .iter()
            .map(|p| Plane { middle: [p.middle[0], p.middle[1], p.middle[2] + middle], ..*p })
            .collect();
        let whole = around.whole(&planes, rock.foliation.fold, heights)?;
        drop(step);
        let mut out: Vec<Self> = Vec::with_capacity(planes.len());
        for plane in &planes {
            let [width_px, height_px] =
                plane.size.map(|v| (v / pixel_um).round().max(1.0) as usize);
            let options = CutOptions { width_px, height_px, pixel_um, supersample, ..self.options };
            let mut block = whole.cut(plane)?;
            if let Some(before) = out.last() {
                block.skip(&before.block);
            }
            out.push(Self::through(rock, block, options)?);
        }
        Ok(out)
    }

    /// A slide of this size cut in another direction than the usual one, see [`Plane::new`], in a block just large enough.
    pub fn cut_along(
        rock: &Rock,
        catalog: &Catalog,
        options: CutOptions,
        [tilt, toward]: [f64; 2],
    ) -> Result<Self, RockError> {
        let size = [options.width_px, options.height_px].map(|n| n as f64 * options.pixel_um);
        let plane = Plane::new(tilt, toward, [0.0; 3], size);
        let reach = |row: Vec3| size[0] * row[0].abs() + size[1] * row[1].abs();
        let side = plane.frame.into_iter().map(reach).fold(options.thickness_um, f64::max);
        if !side.is_finite() || options.width_px == 0 || options.height_px == 0 {
            return Self::cut(rock, catalog, options);
        }
        // The face of the block, which nobody looks at.
        const ROUGH: usize = 64;
        let face = CutOptions {
            width_px: ROUGH,
            height_px: ROUGH,
            pixel_um: side / ROUGH as f64,
            supersample: 1,
            ..options
        };
        let first = Self::cut(rock, catalog, face)?;
        let plane = Plane { middle: [0.5 * side, 0.5 * side, 0.0], ..plane };
        let mut found =
            first.across(rock, &[plane], side, options.pixel_um, options.supersample)?;
        Ok(found.remove(0))
    }

    /// Turn of the crystal of a layer: it bends about the light, and folds turned it about the upright of the rock.
    pub(crate) fn turn_of(&self, l: &Layer) -> Mat3 {
        self.turn_by(f64::from(l.bend), f64::from(l.flow))
    }

    pub(crate) fn turn_by(&self, bend: f64, flow: f64) -> Mat3 {
        let bend = rotation([0.0, 0.0, 1.0], bend);
        match &self.block.oblique {
            Some(oblique) if flow != 0.0 => mul(&bend, &oblique.turn(flow)),
            _ => bend,
        }
    }

    /// Sends the light through the slide of a block.
    fn through(rock: &Rock, block: Block, options: CutOptions) -> Result<Self, RockError> {
        let ss = options.supersample;
        let (columns, rows) = (options.width_px * ss, options.height_px * ss);
        let step_um = options.pixel_um / ss as f64;
        // The rock of a slide cut across another one undoes the folds itself.
        let fold = rock.foliation.fold.filter(|_| block.oblique.is_none());
        let folding = Folding::new(fold, options.seed, &rock.settings);
        let zones = rock.damage.patches.map(|patches| {
            let size = [columns, rows].map(|v| v as f64 * step_um);
            Zones::new(rock, &block, patches, size, options.seed)
        });
        let zones = zones.as_ref();
        // Rays go by small tiles, which share the list of the crystals they may meet.
        let step = Step::new("slide", rows.div_ceil(TILE) as u64);
        let traced: Vec<Vec<Column>> = (0..rows.div_ceil(TILE))
            .into_par_iter()
            .flat_map_iter(|tile_row| {
                let first = tile_row * TILE;
                let mut lines: Vec<Vec<Column>> =
                    (first..rows.min(first + TILE)).map(|_| Vec::with_capacity(columns)).collect();
                for left in (0..columns).step_by(TILE) {
                    step.tick(0); // stops here if it was cancelled
                    let half = 0.5 * TILE as f64;
                    let middle = [left, first].map(|v| (v as f64 + half) * step_um);
                    let (y, _) = folding.undo(middle[0], middle[1]);
                    let tile = Tile::new(&block, [middle[0], y], half * step_um);
                    for (j, line) in (first..).zip(&mut lines) {
                        line.extend((left..columns.min(left + TILE)).map(|i| {
                            let (x, y) = ((i as f64 + 0.5) * step_um, (j as f64 + 0.5) * step_um);
                            trace(
                                &block,
                                &tile,
                                &folding,
                                rock,
                                zones,
                                [x, y],
                                step_um,
                                options.seed,
                            )
                        }));
                    }
                }
                step.tick(1);
                lines
            })
            .collect();
        let count = columns * rows;
        let mut section = Self {
            options,
            block,
            columns,
            rows,
            step_um,
            first: Vec::with_capacity(count + 1),
            layers: Vec::new(),
            dirt: Vec::with_capacity(count),
            cracked: Vec::with_capacity(count),
            crushed: Vec::new(),
            inside: Vec::with_capacity(count),
            matrix: rock.mosaic.matrix,
            fold,
            phases: rock.phases.len(),
            top: Vec::with_capacity(count),
            top_material: Vec::with_capacity(count),
            contacts: [rock.damage.cracks, rock.damage.breaks, rock.damage.weathering],
        };
        section.first.push(0);
        let own = section.block.grains.len() as u32;
        for column in traced.into_iter().flatten() {
            section.layers.extend_from_slice(&column.layers);
            section.first.push(section.layers.len() as u32);
            section.dirt.push(column.dirt);
            section.cracked.push(column.cracked);
            section.inside.push(column.inside);
            section.top.push(column.top);
            section.top_material.push(column.top_material);
        }
        section.adopt_fragments(own);
        if rock.damage.crushed_contacts > 0.0 {
            section
                .crush_contacts(rock.damage.crushed_contacts, rock.damage.open_contacts_um > 0.0);
        }
        Ok(section)
    }

    /// Crushed seams: along some contacts, a braid of short dark cracks instead of one clean line.
    fn crush_contacts(&mut self, amount: f64, came_apart: bool) {
        let distance = self.contact_distance(came_apart);
        let resin = self.resin();
        let set = &*self.block.set;
        let (columns, step_um) = (self.columns, self.step_um);
        let salt = self.block.oblique.as_ref().map_or(0, |o| o.salt());
        let (seed, base) = (self.options.seed ^ 0xC405 ^ salt, self.block.base_um);
        self.crushed = vec![0.0; distance.len()];
        let cracks = self.cracked.par_iter_mut().zip(&mut self.crushed);
        let samples = self.dirt.par_iter_mut().zip(cracks).zip(&distance);
        let tops = &self.top_material;
        let held = |at: usize| resin.get(tops[at] as usize).copied().unwrap_or(false);
        samples.enumerate().with_min_len(1024).for_each(
            |(at, ((dirt, (cracked, crushed)), &distance))| {
                // Powder stays on the grains when their contact came apart.
                if came_apart && held(at) {
                    return;
                }
                let x = ((at % columns) as f64 + 0.5) * step_um;
                let y = ((at / columns) as f64 + 0.5) * step_um;
                let z = 0.5 + base / set.seam.swell_um;
                let dark = seam(set, [x, y, z], f64::from(distance), amount, step_um, seed);
                for (d, v) in dirt.iter_mut().zip(dark) {
                    *d += v as f32;
                }
                *cracked += dark[1] as f32;
                *crushed = dark[1] as f32;
            },
        );
    }

    /// Which materials are resin or air.
    fn resin(&self) -> Vec<bool> {
        let materials = self.block.materials.iter();
        materials.map(|m| [PORE, AIR].contains(&m.phase.mineral.as_str())).collect()
    }

    /// Distance (um) from every sample to the nearest contact between two grains that are not
    /// resin, in two sweeps. Where contacts `came_apart`, the sides that face resin count too.
    fn contact_distance(&self, came_apart: bool) -> Vec<f32> {
        let n = self.columns;
        let (side, slant) = (self.step_um as f32, 1.4 * self.step_um as f32);
        let open = self.resin();
        let solid = |at: usize| !open.get(self.top_material[at] as usize).copied().unwrap_or(false);
        let mut out = vec![f32::MAX; self.top.len()];
        for at in 0..out.len() {
            for next in [((at + 1) % n != 0).then_some(at + 1), Some(at + n)] {
                let Some(next) = next.filter(|&k| k < self.top.len()) else { continue };
                if self.top[at] != self.top[next]
                    && ((solid(at) && solid(next)) || (came_apart && (solid(at) || solid(next))))
                {
                    (out[at], out[next]) = (0.0, 0.0);
                }
            }
        }
        for at in 0..out.len() {
            let i = at % n;
            if i > 0 {
                out[at] = out[at].min(out[at - 1] + side);
            }
            if at >= n {
                out[at] = out[at].min(out[at - n] + side);
                if i > 0 {
                    out[at] = out[at].min(out[at - n - 1] + slant);
                }
                if i + 1 < n {
                    out[at] = out[at].min(out[at - n + 1] + slant);
                }
            }
        }
        for at in (0..out.len()).rev() {
            let i = at % n;
            if i + 1 < n {
                out[at] = out[at].min(out[at + 1] + side);
            }
            if at + n < out.len() {
                out[at] = out[at].min(out[at + n] + side);
                if i + 1 < n {
                    out[at] = out[at].min(out[at + n + 1] + slant);
                }
                if i > 0 {
                    out[at] = out[at].min(out[at + n - 1] + slant);
                }
            }
        }
        out
    }

    /// Grains met inside fragments of rock join the grains of the section.
    fn adopt_fragments(&mut self, own: u32) {
        let inner = |g: u32| g >= own && g != NOT_A_GRAIN;
        let met = self.layers.iter().map(|l| l.grain).chain(self.top.iter().copied());
        let mut ids: Vec<u32> = met.filter(|&g| inner(g)).collect();
        ids.par_sort_unstable();
        ids.dedup();
        let new = self.block.adopt(&ids);
        let rename = |g: &mut u32, m: &mut u16| {
            if inner(*g) {
                let (grain, shift) = new[ids.binary_search(g).expect("listed")];
                (*g, *m) = (grain, *m + shift);
            }
        };
        self.layers.par_iter_mut().for_each(|l| rename(&mut l.grain, &mut l.material));
        let materials = self.top_material.par_iter_mut();
        self.top.par_iter_mut().zip(materials).for_each(|(g, m)| rename(g, m));
    }

    pub(crate) fn folding(&self) -> Folding<'_> {
        Folding::new(self.fold, self.options.seed, &self.block.set)
    }

    /// Number of materials that the recipe names, before those of the fragments.
    pub(crate) fn recipe_phases(&self) -> usize {
        self.phases
    }

    pub(crate) fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub(crate) fn layers_at(&self, sample: usize) -> &[Layer] {
        &self.layers[self.first[sample] as usize..self.first[sample + 1] as usize]
    }

    /// Sample at the centre of a pixel.
    pub(crate) fn centre_sample(&self, pixel: usize) -> usize {
        let (width, ss) = (self.options.width_px, self.options.supersample);
        let (i, j) = (pixel % width, pixel / width);
        (j * ss + ss / 2) * self.columns + i * ss + ss / 2
    }

    /// Thickest layer of the grain that fills most of the thickness.
    pub(crate) fn main_layer(layers: &[Layer]) -> Option<&Layer> {
        let amount = |g: u32| -> f32 {
            layers.iter().filter(|l| l.grain == g).map(|l| l.thickness_um).sum()
        };
        layers.iter().filter(|l| l.grain != NOT_A_GRAIN).max_by(|a, b| {
            let whole = amount(a.grain).total_cmp(&amount(b.grain));
            whole.then(a.thickness_um.total_cmp(&b.thickness_um))
        })
    }

    /// Grain and material at the centre of each pixel.
    fn centres(&self) -> impl Iterator<Item = (u32, u16)> + '_ {
        (0..self.options.width_px * self.options.height_px).map(|pixel| {
            Self::main_layer(self.layers_at(self.centre_sample(pixel)))
                .map_or((NOT_A_GRAIN, u16::MAX), |l| (l.grain, l.material))
        })
    }

    /// Exact grain of each pixel, the one that fills most of the thickness at its centre: rank in
    /// `block.grains` plus one, 0 in pores and bubbles.
    pub fn grain_map(&self) -> Vec<u32> {
        self.numbers(false)
    }

    /// Same as [`Self::grain_map`], with each fragment of rock counted as a single particle.
    pub fn particle_map(&self) -> Vec<u32> {
        self.numbers(true)
    }

    fn numbers(&self, particles: bool) -> Vec<u32> {
        self.per_pixel(|main, _| main.map_or(0, |l| self.number(l, particles)))
    }

    /// Number of the grain of a layer in the maps.
    pub(crate) fn number(&self, l: &Layer, particles: bool) -> u32 {
        if self.block.materials[usize::from(l.material)].is_void() {
            // A pore inside a fragment belongs to the particle.
            return match self.block.grains[l.grain as usize].parent {
                Some(whole) if particles => whole + 1,
                _ => 0,
            };
        }
        let whole = self.block.grains[l.grain as usize].parent.filter(|_| particles);
        whole.unwrap_or(l.grain) + 1
    }

    /// Rank among the materials of the block (first those of the recipe) of each pixel.
    pub fn mineral_map(&self) -> Vec<u8> {
        self.centres().map(|c| c.1 as u8).collect()
    }
}

/// Faults that a sound section never has, and grains too small to be of use.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Faults {
    /// Samples where the light crosses less matter than the thickness of the slide.
    pub holes: usize,
    /// Samples where it crosses more.
    pub overlaps: usize,
    /// Layers without thickness, or whose optical values are not numbers.
    pub broken_layers: usize,
    /// Grains seen on a single pixel: real, but no use to learn from.
    pub single_pixel_grains: usize,
}

impl ThinSection {
    /// Checks that the grains fill the slide exactly, along every ray.
    pub fn check(&self) -> Faults {
        let salt = self.block.oblique.as_ref().map_or(0, |o| o.salt());
        let set = &*self.block.set;
        let folding = Folding::new(self.fold, self.options.seed, set);
        let (thickness, seed) = (self.options.thickness_um, self.options.seed);
        let found = (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let place = |k: usize| (k as f64 + 0.5) * self.step_um;
                let (x, y) = (place(at % self.columns), place(at / self.columns));
                let y = folding.undo(x, y).0;
                let expected =
                    local_thickness(set, thickness, [x, y], self.block.base_um, seed ^ salt);
                let layers = self.layers_at(at);
                let crossed: f64 = layers.iter().map(|l| f64::from(l.thickness_um)).sum();
                let sound = |l: &&Layer| {
                    l.thickness_um > 0.0
                        && [l.n_slow, l.n_fast, l.angle].iter().all(|v| v.is_finite())
                };
                [
                    usize::from(crossed < 0.999 * expected),
                    usize::from(crossed > 1.001 * expected),
                    layers.len() - layers.iter().filter(sound).count(),
                ]
            })
            .reduce(|| [0; 3], |a, b| std::array::from_fn(|k| a[k] + b[k]));
        Faults {
            holes: found[0],
            overlaps: found[1],
            broken_layers: found[2],
            single_pixel_grains: self.grains(false).area_px.iter().filter(|&&n| n == 1).count(),
        }
    }
}

/// The real thickness varies slightly from place to place.
fn local_thickness(set: &Settings, nominal: f64, [x, y]: [f64; 2], base: f64, seed: u64) -> f64 {
    // Each slide of one block is ground on its own.
    let depth = 0.5 + base / nominal;
    // Uneven grinding, and a slide that is thicker at one end.
    let wedge = set.slide.wedge
        * noise([x / set.slide.wedge_scale_um, y / set.slide.wedge_scale_um, depth], seed ^ 0x7419);
    nominal
        * (1.0
            + wedge
            + set.slide.uneven
                * noise(
                    [x / set.slide.uneven_scale_um, y / set.slide.uneven_scale_um, depth],
                    seed ^ 0x7417,
                ))
}

/// Shear folds: columns of rock slide up and down, and crystals turn with the layers.
pub(crate) struct Folding<'a> {
    fold: Fold,
    /// Largest displacement.
    reach: f64,
    seed: u64,
    set: &'a Settings,
}

impl<'a> Folding<'a> {
    pub(crate) fn new(fold: Option<Fold>, seed: u64, set: &'a Settings) -> Self {
        let fold = fold.unwrap_or(Fold { wavelength_um: 1.0, amplitude_um: 0.0 });
        Self {
            fold,
            reach: (1.3 + set.fold.drift_height) * fold.amplitude_um,
            seed: seed ^ 0xF01D,
            set,
        }
    }

    pub(crate) fn reach(&self) -> f64 {
        self.reach
    }

    fn shift(&self, x: f64, y: f64) -> f64 {
        let set = self.set;
        let l = self.fold.wavelength_um;
        let drift = noise([x / (set.fold.drift_length * l), y / (2.0 * l), 0.5], self.seed);
        let wave = (std::f64::consts::TAU * (x / l + set.fold.drift * drift)).sin();
        let small =
            set.fold.small_share * noise([set.fold.small_rate * x / l, y / l, 0.5], self.seed ^ 1);
        self.fold.amplitude_um * (wave * (1.0 + set.fold.drift_height * drift) + small)
    }

    /// Position before folding, and rotation of the crystals in degrees.
    pub(crate) fn undo(&self, x: f64, y: f64) -> (f64, f64) {
        if self.fold.amplitude_um <= 0.0 {
            return (y, 0.0);
        }
        let slope = (self.shift(x + 1.0, y) - self.shift(x - 1.0, y)) / 2.0;
        (y + self.shift(x, y) + self.reach, -slope.atan().to_degrees())
    }
}

/// What a point of the section belongs to.
#[derive(Clone, Copy)]
struct Spot {
    hit: Hit,
    /// Fragment of rock around it; `hit` then belongs to the parent rock.
    fragment: Option<u32>,
}

#[allow(clippy::too_many_arguments)]
fn trace(
    block: &Block,
    tile: &Tile,
    folding: &Folding,
    rock: &Rock,
    zones: Option<&Zones>,
    [x, y]: [f64; 2],
    step_um: f64,
    seed: u64,
) -> Column {
    let set = &*block.set;
    let (y, turned) = folding.undo(x, y);
    let nominal = block.thickness_um;
    // In crushed bands the rock is broken into turned splinters.
    let (mut turned, mut place) = (turned, [x, y]);
    let mut powder = 0.0;
    // What belongs to the whole rock lies in its own frame, wherever it is cut.
    let oblique = block.oblique.as_deref();
    let in_rock = |p: Vec3| oblique.map_or(p, |o| o.to_rock(p));
    let half_way = block.base_um + 0.5 * nominal;
    let level = rock.damage.shear.map(|s| {
        let [x, y, _] = in_rock([x, y, half_way]);
        band(set, s, x, y, seed)
    });
    let band = level.map(|v| smoothstep(set.shear.limits[0], set.shear.limits[1], v));
    if let (Some(shear), Some(level)) = (rock.damage.shear, level) {
        let [most, least] = set.shear.crushed_limits;
        if shear.crushing > 0.0 && level > least + (most - least) * shear.crushing {
            let (at, turn, edge) = splinter(set, shear.crushing, x, y, seed);
            place = at;
            turned += turn;
            powder = set.shear.powder * edge;
        }
    }
    let [u, v] = place;
    let base = block.base_um;
    let thickness =
        local_thickness(set, nominal, [x, y], base, seed ^ oblique.map_or(0, |o| o.salt()));
    let scale = nominal / thickness;
    let nearby = tile.crystals_near([u, v]);
    // Crystals along the ray inside each fragment met so far.
    let within: RefCell<Vec<(u32, Nearby)>> = RefCell::new(Vec::new());
    let at = |z: f64| {
        let p = [u, v, base + z * scale];
        let hit = block.locate_among(&nearby, p);
        let p = block.drawn(hit.grain, p).0;
        let Some((inside, _, q)) = block.enter(hit.grain, p) else {
            return Spot { hit, fragment: None };
        };
        let mut within = within.borrow_mut();
        let known = within.iter().position(|w| w.0 == hit.grain).unwrap_or_else(|| {
            within.push((hit.grain, tile.crystals_inside(hit.grain, inside, p, q)));
            within.len() - 1
        });
        Spot { hit: inside.locate_among(&within[known].1, q), fragment: Some(hit.grain) }
    };
    // Resin holds neither cracks nor stains.
    let mut solid = 0.0;
    let one_grain = |a: &Spot, b: &Spot| a.hit.grain == b.hit.grain && a.fragment == b.fragment;
    let same = |a: &Spot, b: &Spot| one_grain(a, b) && a.hit.twin == b.hit.twin;
    let number = |spot: &Spot| {
        let piece = spot.fragment.and_then(|f| block.grains[f as usize].piece);
        piece.map_or(spot.hit.grain, |p| p.first + spot.hit.grain)
    };
    let mut layers: Vec<Layer> = Vec::with_capacity(2);
    let mut dirt = [0.0f64; 3];
    let mut cracked = 0.0;
    let (mut cleavage, mut inclusions, mut alteration) = (0.0, 0.0, 0.0);

    // `run` holds the consecutive layers of one grain: its twins share cracks and strain.
    let mut finish = |run: &[(Spot, f64, f64)]| {
        let (spot, bottom, _) = run[0];
        let top = run[run.len() - 1].2;
        let seen = [u, v, base + 0.5 * (bottom + top)];
        // The rock may have flowed around harder grains.
        let (whole, flowed) = block.drawn(spot.fragment.unwrap_or(spot.hit.grain), seen);
        let turned = turned + flowed.to_degrees();
        // Inside a fragment, textures follow the frame of the parent rock.
        let (home, middle, turned) = match spot.fragment.and_then(|f| block.enter(f, whole)) {
            Some((inside, piece, q)) => (inside, q, turned + piece.turn.to_degrees()),
            None => (block, whole, turned),
        };
        let grain = &home.grains[spot.hit.grain as usize];
        let material = &home.materials[grain.material];
        // In a slide cut across a folded rock, the turn is not about the light.
        let flow = match oblique {
            Some(o) if spot.fragment.is_none() => o.turned(spot.hit.grain, seen),
            _ => 0.0,
        };
        let bent;
        let grain = match oblique {
            Some(o) if flow != 0.0 => {
                bent = material.turned_around(grain, &o.turn(flow), middle);
                &bent
            }
            _ => grain,
        };
        if let Some(f) = spot.fragment {
            let fragment = &block.grains[f as usize];
            let cloud = weathered(set, &block.materials[fragment.material], fragment, whole)
                * (top - bottom)
                / thickness;
            for (d, tint) in dirt.iter_mut().zip(set.tint.fragments) {
                *d += cloud * tint;
            }
            alteration += cloud * set.tint.fragments[1];
        }
        // A parent rock may have settings of its own.
        let set = &*home.set;
        let (mut taken, mut disturbed, mut eaten) = (0.0, 0.0, 0.0);
        if ![PORE, AIR].contains(&material.phase.mineral.as_str()) {
            solid += (top - bottom) / thickness;
        }
        if material.optics.is_some() && ![PORE, AIR].contains(&material.phase.mineral.as_str()) {
            // The cracks and clouds of the grain stay out of the small crystals that it holds.
            let held: f64 = run.iter().filter(|r| r.0.hit.twin >= GUEST).map(|r| r.2 - r.1).sum();
            let share = (top - bottom - held) / thickness;
            let widest = run.iter().max_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)));
            let widest = widest.map_or(0, |part| part.0.hit.twin);
            let lines = cracks(set, grain, material, widest, middle, top - bottom, step_um);
            let cracks = lines.density * share;
            cracked += lines.open * share;
            cleavage += lines.cleavage * share;
            inclusions += lines.inclusions * share;
            let cloud = cloudiness(set, material, grain, middle) * share;
            // Feldspar clouds are brown, the haze of pyroxene is nearly grey.
            let streaks = material.crystal.streaked_dust;
            let tints = if streaks { set.tint.streaks } else { set.tint.clouds };
            for (d, tint) in dirt.iter_mut().zip(tints) {
                *d += cracks + cloud * tint;
            }
            alteration += cloud * tints[1];
            if let Some(zones) = zones {
                // The zones belong to the whole rock, the fibres to each crystal.
                let [brown, green, products] =
                    zone(set, zones, material, grain, [in_rock(seen), whole], seed);
                let [warm, cold] = set.tint.patches;
                let tinted = |k: usize| (brown * warm[k] + green * cold[k]) * share;
                for (k, d) in dirt.iter_mut().enumerate() {
                    *d += tinted(k);
                }
                alteration += tinted(1);
                eaten = set.patch.eaten * products;
                disturbed = set.patch.turn_deg * products;
            }
            if let Some(flake) = secondary_mica(set, material, grain, middle, top - bottom) {
                taken = f64::from(flake.thickness_um) / (top - bottom);
                layers.push(flake);
            }
        }
        let bend = turned + disturbed + strain(set, grain, material, middle);
        let tints = color_drift(set, material, grain, middle);
        let halo = if material.crystal.halos { home.halo(middle) } else { 0.0 };
        for (spot, z0, z1) in run {
            let mut layer = layer(set, grain, material, spot.hit, bend, (z1 - z0) * (1.0 - taken));
            if usize::from(layer.material) == grain.material {
                for (k, tint) in tints.into_iter().enumerate() {
                    layer.density_slow[k] *= tint;
                    layer.density_fast[k] *= tint;
                }
            }
            // Products too fine to act on polarized light: the crystal keeps its thickness, not its birefringence.
            let dimmed = |[slow, fast]: [f32; 2]| {
                let part = 0.5 * eaten as f32 * (slow - fast);
                [slow - part, fast + part]
            };
            [layer.n_slow, layer.n_fast] = dimmed([layer.n_slow, layer.n_fast]);
            layer.grain = number(spot);
            layer.flow = flow as f32;
            let rank = usize::from(layer.material);
            let composition = if rank == grain.material {
                material.composition(grain, &spot.hit)
            } else {
                home.materials[rank].composition.map(|c| c.0)
            };
            layer.composition = composition.map_or(f32::NAN, |c| c as f32);
            if halo > 0.0 {
                let darker = 1.0 + (set.halo.darkening as f32) * halo as f32;
                layer.density_slow = layer.density_slow.map(|d| d * darker);
                layer.density_fast = layer.density_fast.map(|d| d * darker);
            }
            if material.is_aggregate() && spot.hit.twin < crate::rock::LAMELLA {
                let place = [middle[0], middle[1]];
                let turn = turned.to_radians() as f32;
                let heights = [base + z0, base + z1];
                let mut lay = |state: State, thickness: f64| {
                    let thickness = (thickness * (1.0 - taken)) as f32;
                    let density = |mu: [f32; 3]| mu.map(|m| m * thickness * 1e-3);
                    let [n_slow, n_fast] = dimmed([state.n_slow, state.n_fast]);
                    layers.push(Layer {
                        thickness_um: thickness,
                        angle: state.angle + turn,
                        n_slow,
                        n_fast,
                        density_slow: density(state.absorption_slow),
                        density_fast: density(state.absorption_fast),
                        ..layer
                    });
                };
                if material.is_grown() {
                    let built = material.built(grain, place, heights);
                    built.into_iter().for_each(|(state, thickness)| lay(state, thickness));
                } else {
                    material
                        .crumbs(place, heights, grain.seed)
                        .for_each(|(state, thickness)| lay(state, thickness));
                }
                continue;
            }
            layers.push(layer);
        }
    };

    let dz = thickness / set.precision.depths as f64;
    let mut hit = at(0.5 * dz);
    let mut start = 0.0;
    let mut run = Vec::with_capacity(4);
    for k in 1..set.precision.depths {
        let z = (k as f64 + 0.5) * dz;
        let next = at(z);
        if same(&hit, &next) {
            continue;
        }
        let (mut low, mut high) = (z - dz, z);
        for _ in 0..set.precision.bisections {
            let mid = 0.5 * (low + high);
            if same(&hit, &at(mid)) {
                low = mid;
            } else {
                high = mid;
            }
        }
        run.push((hit, start, high));
        if !one_grain(&next, &hit) {
            finish(&run);
            run.clear();
        }
        (hit, start) = (next, high);
    }
    run.push((hit, start, thickness));
    finish(&run);
    if solid < 1.0 {
        // Dust and grinding powder float in the resin.
        let p = in_rock([x, y, base + 0.5 * thickness]);
        let speck = noise(p.map(|v| v / set.resin.dust_size_um), seed ^ 0xD057);
        let crowd = fractal(p.map(|v| v / set.resin.dust_patch_um), 2, seed ^ 0xD059);
        let dust = set.resin.dust
            * (1.0 - solid)
            * smoothstep(
                set.resin.dust_limits[0],
                set.resin.dust_limits[1],
                speck + set.resin.dust_crowding * crowd,
            );
        for d in &mut dirt {
            *d += dust;
        }
    }
    // Resin alone, from top to bottom: no need to look for them.
    let matter = solid > 0.0;
    if matter && rock.damage.weathering > 0.0 {
        let stain = solid
            * rock.damage.weathering
            * staining(
                set,
                in_rock([x, y, base + 0.5 * thickness]),
                [x, y],
                step_um,
                rock.damage.weathering,
                seed,
            );
        for (d, tint) in dirt.iter_mut().zip(set.tint.stains) {
            *d += stain * tint;
        }
        alteration += stain * set.tint.stains[1];
    }
    if let Some(breaks) = block.breaks.as_ref().filter(|_| matter) {
        let [u, v, _] = oblique.map_or([u, v, 0.0], |o| o.unfolded(in_rock([u, v, half_way])).0);
        let (dark, open) = breaks.darkness(u, v, step_um);
        let dark = solid * dark;
        cracked += solid * open;
        for (d, tint) in dirt.iter_mut().zip(set.tint.breaks) {
            *d += dark * tint;
        }
    }
    if matter && rock.damage.cracks > 0.0 {
        let crowd = band.map(|b| set.shear.cracks[0] + set.shear.cracks[1] * b);
        let (cracks, open) =
            rock_cracks(set, in_rock([x, y, base + 0.5 * thickness]), step_um, crowd, seed);
        let dark = solid * (rock.damage.cracks * cracks + powder);
        cracked += solid * rock.damage.cracks * open;
        for (d, tint) in dirt.iter_mut().zip(set.tint.cracks) {
            *d += dark * tint;
        }
    }
    let top_material = {
        let home = hit.fragment.and_then(|f| block.enter(f, [x, y, base])).map_or(block, |e| e.0);
        let grain = &home.grains[hit.hit.grain as usize];
        home.materials[grain.material].rank(grain, hit.hit.twin) as u16
    };
    Column {
        layers,
        dirt: [dirt[2], dirt[1], dirt[0]].map(|v| v as f32),
        cracked: cracked as f32,
        inside: Inside {
            cleavage: cleavage as f32,
            inclusions: inclusions as f32,
            alteration: alteration as f32,
        },
        top: number(&hit),
        top_material,
    }
}

/// Bend of the crystal lattice about the light path, in degrees.
fn strain(set: &Settings, grain: &Grain, material: &Material, p: Vec3) -> f64 {
    let mut bend = 0.0;
    let undulose = material.crystal.undulose_deg;
    if undulose > 0.0 {
        // Slow waves of misorientation, sharper in one direction (subgrains).
        let q = grain.to_crystal(p);
        let size = grain.size_um * set.strain.wave_size;
        let u = [q[0] / size, q[1] / size, q[2] / (size * set.strain.wave_length)];
        let wave = fractal(u, 2, grain.seed ^ 0xBE);
        let amount = set.strain.amount[0] + set.strain.amount[1] * unit(hash(grain.seed ^ 0xAA));
        bend +=
            undulose * amount * (wave + set.strain.ripple * (wave * set.strain.ripple_rate).sin());
    }
    if material.crystal.mottling_deg > 0.0 {
        bend += grain.curvature(p).to_degrees();
        bend += material.crystal.mottling_deg
            * fractal(p.map(|v| v / set.strain.mottling_um), 2, grain.seed ^ 0xB1);
    }
    bend
}

fn layer(
    set: &Settings,
    grain: &Grain,
    material: &Material,
    hit: Hit,
    bend: f64,
    thickness: f64,
) -> Layer {
    let rank = material.rank(grain, hit.twin) as u16;
    let Some(state) = material.state(grain, hit.zone, hit.twin) else {
        // Metallic minerals stop light within a fraction of a micrometre.
        let density = [(thickness * set.reflected.absorption_per_um) as f32; 3];
        return Layer {
            grain: hit.grain,
            material: rank,
            thickness_um: thickness as f32,
            twin: hit.twin,
            angle: 0.0,
            bend: bend.to_radians() as f32,
            flow: 0.0,
            composition: f32::NAN,
            n_slow: set.mount.index as f32,
            n_fast: set.mount.index as f32,
            density_slow: density,
            density_fast: density,
        };
    };
    let density = |mu: [f32; 3]| mu.map(|m| m * thickness as f32 * 1e-3);
    Layer {
        grain: hit.grain,
        material: rank,
        thickness_um: thickness as f32,
        twin: hit.twin,
        angle: state.angle + bend.to_radians() as f32,
        bend: bend.to_radians() as f32,
        flow: 0.0,
        composition: f32::NAN,
        n_slow: state.n_slow,
        n_fast: state.n_fast,
        density_slow: density(state.absorption_slow),
        density_fast: density(state.absorption_fast),
    }
}

/// Share of the layer depth occupied by a slanted gap: `s` is the distance to its plane at mid
/// depth, `slope` how fast that distance changes with depth.
fn gap_overlap(s: f64, slope: f64, depth: f64, width: f64) -> f64 {
    let half = 0.5 * slope.abs() * depth;
    if half < 1e-6 {
        return (1.0 - (s.abs() - 0.5 * width).max(0.0) / (0.5 * width)).clamp(0.0, 1.0);
    }
    let low = (s - half).max(-0.5 * width);
    let high = (s + half).min(0.5 * width);
    ((high - low) / (2.0 * half)).clamp(0.0, 1.0)
}

/// Optical densities of the lines and dots that cross a crystal.
#[derive(Default)]
struct Lines {
    /// All together.
    density: f64,
    /// Fractures.
    open: f64,
    cleavage: f64,
    inclusions: f64,
}

/// Light lost in cleavages, fractures and trails of fluid inclusions, as an optical density.
fn cracks(
    set: &Settings,
    grain: &Grain,
    material: &Material,
    twin: u8,
    p: Vec3,
    depth: f64,
    step_um: f64,
) -> Lines {
    let crystal = &material.crystal;
    let q = grain.to_crystal(p);
    let optics = material.optics.expect("transparent");
    let relief = (optics.principal_indices(589.3)[1] - set.mount.index).abs();
    // A crack is only visible through the contrast between the crystal and what fills it.
    let contrast = set.line.contrast[0] + set.line.contrast[1] * relief;
    let real_width = set.line.width_um;
    let width = f64::max(real_width, step_um);
    let gain = contrast * (real_width / width).sqrt();
    let (mut density, mut open) = (0.0, 0.0);
    let broken = crystal.patchy_cleavage;

    // In a cross, each crystal has its own cleavages.
    let (rotation, own) = grain
        .turn_of(twin)
        .map_or((grain.rotation, q), |turn| (mul(&grain.rotation, &turn), apply(&turn, q)));
    for (c, cleavage) in crystal.cleavages.iter().enumerate() {
        let normal = apply(&rotation, cleavage.normal);
        let seed = grain.seed ^ (0x51 + c as u64);
        let s = dot(own, cleavage.normal)
            + set.cleavage.waver_um
                * noise(
                    own.map(|v| v / (set.cleavage.waver_length * cleavage.spacing_um)),
                    seed ^ 2,
                )
            + set.cleavage.jagged
                * cleavage.width_um
                * fractal(own.map(|v| v / set.cleavage.jagged_scale_um), 3, seed ^ 4);
        let wide = cleavage.width_um > real_width;
        // Each family of cracks is strong in some parts of the grain and absent in others.
        let part = noise(own.map(|v| v / (set.cleavage.patch_size * grain.size_um)), seed ^ 6);
        let calm = if broken {
            set.cleavage.patchy
                * (1.0
                    - smoothstep(
                        set.cleavage.patchy_limits[0],
                        set.cleavage.patchy_limits[1],
                        part,
                    ))
        } else {
            0.0
        };
        // Breaks that lie flat in the section stay closed, or they would draw loops.
        let calm = calm
            + if wide {
                smoothstep(
                    set.cleavage.flat_limits[0],
                    set.cleavage.flat_limits[1],
                    normal[2].abs(),
                )
            } else {
                0.0
            };
        let s = if wide {
            s + set.cleavage.bend
                * grain.size_um
                * noise(own.map(|v| v / (set.cleavage.bend_length * grain.size_um)), seed ^ 8)
                + set.cleavage.wide_waver_um
                    * noise(own.map(|v| v / set.cleavage.wide_waver_scale_um), seed ^ 10)
        } else {
            s
        };
        let width = width.max(cleavage.width_um);
        // A crack thinner than a sample darkens it in proportion.
        let gain = if wide {
            set.cleavage.wide_strength * cleavage.width_um * contrast * cleavage.width_um / width
        } else {
            gain
        };
        let half = 0.5 * normal[2].abs() * depth + 0.5 * width;
        let spacing = cleavage.spacing_um;
        // Lines closer than the samples can tell apart blend into an even shade.
        let resolved = smoothstep(
            set.cleavage.blend_limits[0],
            set.cleavage.blend_limits[1],
            spacing / step_um,
        );
        if wide && resolved < 1.0 {
            let shade = set.cleavage.wide_chance
                * smoothstep(set.cleavage.calm_limits[1], set.cleavage.calm_limits[0], calm)
                * width
                / spacing;
            density += (1.0 - resolved) * set.cleavage.blend * gain * shade;
        }
        let first = ((s - half) / spacing).floor() as i64 - 1;
        let last = ((s + half) / spacing).floor() as i64;
        for k in first..=last {
            let h = hash_cell([k, 7, 7], seed);
            if wide && unit(hash(h ^ 5)) > set.cleavage.wide_chance {
                continue;
            }
            let plane = (k as f64 + unit(h)) * spacing;
            // Wide cracks are pulled open upright by grinding.
            let slope = if wide { set.cleavage.wide_slope * normal[2] } else { normal[2] };
            let overlap = gap_overlap(s - plane, slope, depth, width);
            if overlap <= 0.0 {
                continue;
            }
            // Cracks stop and start along their own plane.
            let along = noise(
                own.map(|v| {
                    v / (set.cleavage.dash_length * spacing.max(set.cleavage.dash_min_um))
                        + (k % 97) as f64 * 1.7
                }),
                h,
            );
            let part_open = smoothstep(
                set.cleavage.open_limits[0],
                set.cleavage.open_limits[1],
                along + cleavage.quality - set.cleavage.open_level - calm,
            );
            density += resolved
                * gain
                * overlap
                * part_open
                * (set.cleavage.strength[0] + set.cleavage.strength[1] * unit(hash(h)));
        }
    }

    let cleavage = density;
    let mut inclusions = 0.0;
    if crystal.fractures > 0.0 {
        let (distance, normal, name) = material.fracture(grain, q);
        let slope = normal[2];
        if unit(name) < crystal.fractures {
            // Those lying flat in the section stay closed and invisible.
            let upright = smoothstep(
                set.fracture.upright_limits[0],
                set.fracture.upright_limits[1],
                (1.0 - slope * slope).max(0.0).sqrt(),
            );
            let overlap = upright
                * gap_overlap(
                    distance,
                    set.fracture.slope * slope,
                    depth,
                    set.fracture.width * width.max(crystal.fracture_width_um),
                );
            let uneven = set.fracture.uneven[0]
                + set.fracture.uneven[1]
                    * noise(q.map(|v| v / set.fracture.uneven_um), grain.seed ^ 0xF3);
            let strength = set.fracture.strength[0] + set.fracture.strength[1] * unit(hash(name));
            open += strength * gain * overlap * uneven.max(0.0);
            density += strength * gain * overlap * uneven.max(0.0);
        }
    }
    if let Some(r) = material
        .phase
        .alteration
        .replaced
        .as_ref()
        .filter(|r| crystal.sheds_magnetite && r.cracks_um > 0.0)
    {
        // Serpentine leaves strings of tiny magnetites in the middle of its veins.
        let distance = material.fracture(grain, q).0;
        let grit = noise(p.map(|v| v / set.flaw.magnetite_um), grain.seed ^ 0xD8);
        let strings = set.flaw.magnetite
            * smoothstep(
                set.flaw.magnetite_reach * r.cracks_um,
                set.flaw.magnetite_core_um,
                distance,
            )
            * smoothstep(set.flaw.magnetite_limits[0], set.flaw.magnetite_limits[1], grit);
        density += strings;
        inclusions += strings;
    }
    if let Some(plane) = crystal.dashes {
        // Fine flat inclusions and openings lie along one plane.
        let pole = apply(&grain.rotation, plane);
        let flat = pole[0].hypot(pole[1]);
        if flat > set.flaw.dash_tilt {
            let trace = [-pole[1] / flat, pole[0] / flat];
            let flat = dashes(set, p[0], p[1], trace, step_um, grain.seed ^ 0xDA);
            density += flat;
            inclusions += flat;
        }
    }
    if let Some(cross) = material.phase.inside.cross.filter(|c| *c > 0.0) {
        // Dust pushed ahead by the growing faces gathers where two of them meet, and in the core.
        let size = material.phase.shape.stretch.map(|s| s * grain.size_um);
        let (mut near, mut next) = (0.0f64, 0.0f64);
        for (normal, distance) in crystal.faces.iter().filter(|f| f.0[2].abs() < 0.5) {
            let reach = (0..3).map(|k| normal[k] * q[k] / size[k]).sum::<f64>() / distance;
            if reach > near {
                (near, next) = (reach, near);
            } else {
                next = next.max(reach);
            }
        }
        let dust = fractal(q.map(|v| v / set.flaw.cross_um), 2, grain.seed ^ 0xDC);
        let wide = cross * (1.0 + set.flaw.cross_widening * near);
        let arm = set.flaw.cross
            * (1.0 - smoothstep(0.5 * wide, wide, near - next))
            * smoothstep(set.flaw.cross_limits[0], set.flaw.cross_limits[1], dust);
        density += arm;
        inclusions += arm;
    }
    if crystal.long_breaks {
        // A few long breaks cross the whole crystal, over the fine net.
        let scale = (set.flaw.break_size * grain.size_um).max(set.flaw.break_min_um);
        let (distance, normal, name) =
            material.network(grain, q, scale, set.flaw.break_bend, grain.seed ^ 0xF5);
        if unit(name) < set.flaw.break_chance * crystal.fractures {
            let wide = f64::max(set.flaw.break_width_um, step_um)
                * (set.flaw.break_width_range[0]
                    + set.flaw.break_width_range[1] * unit(hash(name)));
            let long = set.flaw.break_strength
                * contrast
                * gap_overlap(distance, set.flaw.break_slope * normal[2], depth, wide);
            open += long;
            density += long;
        }
    }
    if crystal.fluid_inclusions > 0.0 {
        // Healed fractures: planes dotted with bubbles a micrometre or two across.
        let scale = (grain.size_um * 0.5).clamp(set.fluid.plane_um[0], set.fluid.plane_um[1]);
        let (distance, normal, name) =
            material.network(grain, q, scale, set.fluid.bend, grain.seed ^ 0xF7);
        let slope = normal[2];
        if unit(name) < crystal.fluid_inclusions {
            let near = gap_overlap(distance, slope, depth, set.fluid.width_um);
            if near > 0.0 {
                let dots = noise(q.map(|v| v / set.fluid.bubble_um), grain.seed ^ 0xD0);
                let bubbles = set.fluid.strength
                    * near.sqrt()
                    * smoothstep(set.fluid.limits[0], set.fluid.limits[1], dots);
                density += bubbles;
                inclusions += bubbles;
            }
        }
    }
    Lines { density, open, cleavage, inclusions }
}

/// Rises from the outside of the sheared bands to their middle.
fn band(set: &Settings, shear: Shear, x: f64, y: f64, seed: u64) -> f64 {
    let (s, c) = shear.angle_deg.to_radians().sin_cos();
    let l = shear.spacing_um;
    let (along, across) = ((c * x + s * y) / l, (c * y - s * x) / l);
    // Undulating bands, wide here, pinched out there.
    let bend = fractal(
        [along / set.shear.bend_length[0], across / set.shear.bend_length[1], 0.5],
        3,
        seed ^ 0x5EA1,
    );
    let ridge = (std::f64::consts::TAU * (across + set.shear.bend * bend)).cos();
    let swell = fractal(
        [along / set.shear.swell_length[0], across / set.shear.swell_length[1], 0.5],
        2,
        seed ^ 0x5EA3,
    );
    let ragged = set.shear.ragged
        * fractal([x / set.shear.ragged_um, y / set.shear.ragged_um, 0.5], 3, seed ^ 0x5EA5);
    ridge + set.shear.swell * swell + ragged
}

/// Where a point of a crushed band comes from, how much its splinter turned (degrees), and how
/// close it is to the edge of the splinter.
fn splinter(set: &Settings, crushing: f64, x: f64, y: f64, seed: u64) -> ([f64; 2], f64, f64) {
    // Large splinters, some of them broken into small ones.
    let [middle, vary] = set.shear.splinter_um;
    let cell = |size: f64, seed: u64| {
        let (distance, _, _, own) = nearest_cell([x / size, y / size, 0.5], seed);
        (distance * size, own)
    };
    let (mut distance, mut own) = cell(middle + vary, seed ^ 0x5EB3);
    if unit(hash(own ^ 2)) < crushing {
        let (nearer, small) = cell((middle - vary).max(0.1 * middle), seed ^ 0x5EB1);
        (distance, own) = (distance.min(nearer), hash(own ^ small));
    }
    let away = |h: u64| set.shear.splinter_shift_um * (unit(h) - 0.5);
    let at = [(x + away(own)).abs(), (y + away(hash(own))).abs()];
    (
        at,
        set.shear.splinter_turn_deg * (unit(hash(own ^ 1)) - 0.5),
        (1.0 - distance / set.shear.splinter_edge_um).max(0.0),
    )
}

/// Open cracks of a strained rock: several sizes, bundled in some places and absent in others.
fn rock_cracks(set: &Settings, p: Vec3, step_um: f64, crowd: Option<f64>, seed: u64) -> (f64, f64) {
    let bundle = crowd.unwrap_or_else(|| crack_bundle(set, p, seed));
    let mut density = set.cracks.powder
        * bundle
        * smoothstep(
            set.cracks.powder_limits[0],
            set.cracks.powder_limits[1],
            noise(p.map(|v| v / set.cracks.powder_um), seed ^ 0xC2A1),
        );
    let mut open = 0.0;
    for k in 0..set.cracks.levels.len() {
        if let Some((distance, name)) = crack_near(set, p, k, bundle, seed) {
            let width = set.cracks.width_um
                * (set.cracks.width_range[0] + set.cracks.width_range[1] * unit(hash(name)));
            // A crack thinner than a sample darkens it in proportion.
            let seen = width.max(step_um);
            let line = (1.0 - 2.0 * distance / seen).max(0.0) * (width / seen);
            let dark = set.cracks.strength
                * line
                * smoothstep(
                    set.cracks.open_limits[0],
                    set.cracks.open_limits[1],
                    noise(p.map(|v| v / set.cracks.open_um), name),
                );
            open += dark;
            density += dark;
        }
    }
    (density, open)
}

/// Optical densities (red, green, blue) of a crushed seam, at some distance from the contact.
fn seam(
    set: &Settings,
    p: Vec3,
    distance_um: f64,
    amount: f64,
    step_um: f64,
    seed: u64,
) -> [f64; 3] {
    // Wide here, closed there.
    let swell = fractal([p[0] / set.seam.swell_um, p[1] / set.seam.swell_um, p[2]], 3, seed ^ 1);
    let reach = set.seam.reach_um
        * amount
        * smoothstep(set.seam.swell_limits[0], set.seam.swell_limits[1], swell)
        + set.seam.min_reach_um;
    if distance_um > reach {
        return [0.0; 3];
    }
    let inside = smoothstep(reach, set.seam.core * reach, distance_um);
    let mut density = 0.0;
    let mut warm = 0.0;
    for (k, [scale, chance]) in set.seam.levels.into_iter().enumerate() {
        let seed = seed ^ (k as u64 + 2);
        let bent: Vec3 = std::array::from_fn(|i| {
            let q = [p[0] / scale, p[1] / scale, p[2]];
            q[i] + set.seam.bend
                * fractal(q.map(|v| set.seam.bend_rate * v), 2, seed ^ (i as u64 + 5))
        });
        let (gap, _, name) = nearest_edge(bent, seed);
        if unit(name) > chance {
            continue;
        }
        let width = set.seam.width_um[0] + set.seam.width_um[1] * unit(hash(name));
        let seen = width.max(1.4 * step_um);
        let core = (1.5 - 2.0 * gap * scale / seen).clamp(0.0, 1.0) * width / seen;
        // Cracks swell into dark knots.
        let knot = noise([p[0] / set.seam.knot_um, p[1] / set.seam.knot_um, p[2]], name);
        let line = core * (set.seam.knot[0] + set.seam.knot[1] * knot).max(set.seam.least_knot);
        let spot = set.seam.spot
            * smoothstep(set.seam.spot_limits[0], set.seam.spot_limits[1], knot)
            * (1.0 - gap * scale / set.seam.spot_um).max(0.0);
        density += line + spot;
        warm += (line + spot) * (unit(hash(name ^ 7)) - set.seam.warm_level);
    }
    // Rock powder between the cracks.
    let powder = noise([p[0] / set.seam.powder_um, p[1] / set.seam.powder_um, p[2]], seed ^ 9);
    density += set.seam.powder
        * smoothstep(set.seam.powder_limits[0], set.seam.powder_limits[1], powder)
        + set.seam.veil;
    let k = inside * (set.seam.strength[0] + set.seam.strength[1] * amount);
    [(density - 0.5 * warm) * k, density * k, (density + warm) * k]
}

/// Hairline cracks that ignore grain boundaries, lined with iron oxides, and scattered specks.
/// `p` is in the rock, `x` and `y` in the slide.
fn staining(
    set: &Settings,
    p: Vec3,
    [x, y]: [f64; 2],
    step_um: f64,
    amount: f64,
    seed: u64,
) -> f64 {
    let mut density = 0.0;
    for (k, [scale, chance]) in set.stain.levels.into_iter().enumerate() {
        let seed = seed ^ (0x57A1 + k as u64);
        let bent: Vec3 = std::array::from_fn(|k| {
            p[k] / scale
                + set.stain.bend
                    * fractal(p.map(|v| set.stain.bend_rate * v / scale), 3, seed ^ (k as u64 + 1))
        });
        let (distance, _, name) = nearest_edge(bent, seed);
        // A fresh rock has fewer of them, not only paler ones.
        if unit(name) < chance * (set.stain.min_share + amount).min(1.0) {
            let width = f64::max(set.stain.width_um, step_um);
            let core =
                (1.0 - distance * scale / width).max(0.0) * (set.stain.width_um / width).sqrt();
            let broken = smoothstep(
                set.stain.open_limits[0],
                set.stain.open_limits[1],
                noise(p.map(|v| v / set.stain.open_um), name),
            );
            // Iron spreads a little on both sides.
            let spread = set.stain.halo * (-(distance * scale) / set.stain.halo_um).exp();
            density += broken * (set.stain.strength * core + spread);
        }
    }
    let dirty = smoothstep(
        set.stain.patch_limits[0],
        set.stain.patch_limits[1],
        fractal(p.map(|v| v / set.stain.patch_um), 2, seed ^ 0x57A5),
    );
    let speck = noise([x / set.stain.speck_um, y / set.stain.speck_um, 0.5], seed ^ 0x57A7);
    density
        + set.stain.speck
            * dirty
            * smoothstep(set.stain.speck_limits[0], set.stain.speck_limits[1], speck)
}

/// Zones where the rock is more altered, `damage.patches` of the recipe.
struct Zones {
    patches: Patches,
    /// Noise level passed by the share asked for.
    level: f64,
    /// The large cracks that the zones follow: those that wander, and the long straight breaks.
    cracks: bool,
    breaks: Option<Breaks>,
}

impl Zones {
    fn new(rock: &Rock, block: &Block, patches: Patches, size: [f64; 2], seed: u64) -> Self {
        let set = &*block.set;
        let share = patches.share.clamp(1e-6, 0.999);
        let level = 0.55 * set.patch.spread * ((1.0 - share) / share).ln();
        let (cracks, breaks) = (rock.damage.cracks > 0.0, block.breaks.clone());
        let mut out = Self { patches, level, cracks, breaks };
        if patches.along_cracks > 0.0 {
            // Cracks change the law of the noise: its level is read on the rock itself, over a wide square.
            let side = size[0].max(size[1]).max(20.0 * patches.size_um);
            let mut rng = Rng::new(hash(seed ^ 0x2A04));
            let middle = block.base_um + 0.5 * block.thickness_um;
            let points: Vec<Vec3> =
                (0..20_000).map(|_| [rng.range(0.0, side), rng.range(0.0, side), middle]).collect();
            let mut levels: Vec<f64> =
                points.par_iter().map(|p| out.noise(set, *p, seed)).collect();
            levels.sort_by(f64::total_cmp);
            out.level = levels[((1.0 - share) * levels.len() as f64) as usize % levels.len()];
        }
        out
    }

    /// High where the rock is altered.
    fn noise(&self, set: &Settings, p: Vec3, seed: u64) -> f64 {
        let zones = fractal(p.map(|v| v / self.patches.size_um), 5, seed ^ 0x2A01);
        let along = self.patches.along_cracks;
        if along <= 0.0 {
            return zones;
        }
        let mut distance = f64::MAX;
        if self.cracks {
            let bundle = crack_bundle(set, p, seed);
            distance = (0..set.cracks.levels.len())
                .filter_map(|k| crack_near(set, p, k, bundle, seed))
                .fold(distance, |least, (d, _)| least.min(d));
        }
        if let Some(breaks) = &self.breaks {
            distance = distance.min(breaks.distance(p[0], p[1]));
        }
        // Water spreads from the cracks, more or less far.
        let reach = set.patch.crack_reach * self.patches.size_um * (1.0 + zones).max(0.2);
        (1.0 - along) * zones + along * ((-distance / reach).exp() + 0.25 * zones)
    }
}

/// How crowded the cracks of the rock are around a point, 0..1.
fn crack_bundle(set: &Settings, p: Vec3, seed: u64) -> f64 {
    let place = fractal(p.map(|v| v / set.cracks.patch_um), 3, seed ^ 0xC2A0);
    smoothstep(set.cracks.patch_limits[0], set.cracks.patch_limits[1], place)
}

/// Distance (um) to the nearest open crack of the rock of one size, and its name.
fn crack_near(set: &Settings, p: Vec3, level: usize, bundle: f64, seed: u64) -> Option<(f64, u64)> {
    let [scale, chance] = set.cracks.levels[level];
    let seed = seed ^ (0xC2B0 + level as u64);
    let bent: Vec3 = std::array::from_fn(|k| {
        p[k] / scale
            + set.cracks.bend
                * fractal(p.map(|v| set.cracks.bend_rate * v / scale), 3, seed ^ (k as u64 + 1))
    });
    let (distance, _, name) = nearest_edge(bent, seed);
    (unit(name) < chance * bundle).then_some((distance * scale, name))
}

/// Zones where the rock is more altered: density of the brown and of the green products, and how far they replace
/// the crystal, 0 to 1.
fn zone(
    set: &Settings,
    zones: &Zones,
    material: &Material,
    grain: &Grain,
    [p, drawn]: [Vec3; 2],
    seed: u64,
) -> [f64; 3] {
    let patches = zones.patches;
    let a = material.phase.alteration.clouding;
    if a <= 0.0 || patches.share <= 0.0 {
        return [0.0; 3];
    }
    let place = p.map(|v| v / patches.size_um);
    let level = zones.level;
    let there =
        smoothstep(level - set.patch.soft, level + set.patch.soft, zones.noise(set, p, seed));
    if there <= 0.0 {
        return [0.0; 3];
    }
    let kind = fractal(place.map(|v| v / set.patch.kind_size), 3, seed ^ 0x2A02);
    let green = smoothstep(set.patch.kind_limits[0], set.patch.kind_limits[1], kind);
    let [wide, long] = set.patch.fibre_um;
    let q = grain.to_crystal(drawn);
    let threads = fractal([q[0] / wide, q[1] / wide, q[2] / long], 3, grain.seed ^ 0x2A03);
    let fibres = 0.5 + set.patch.contrast * threads;
    let suffers = set.patch.least + (1.0 - set.patch.least) * a;
    let products = there * suffers * fibres.clamp(0.0, 1.0) * patches.strength;
    let density = there
        * suffers
        * patches.strength
        * set.patch.strength
        * (set.patch.dust[0] + set.patch.dust[1] * (fibres - 0.5)).max(0.0);
    [density * (1.0 - green), density * green, products]
}

/// How much more or less each colour is absorbed at this place of a crystal: blue, green, red.
fn color_drift(set: &Settings, material: &Material, grain: &Grain, p: Vec3) -> [f32; 3] {
    let crystal = &material.crystal;
    let amount = material.phase.inside.color_drift.max(crystal.color_drift);
    if amount <= 0.0 && crystal.color_zones <= 0.0 {
        return [1.0; 3];
    }
    let q = grain.to_crystal(p);
    let mut tint = [0.0; 3];
    if amount > 0.0 {
        let scale = set.drift.size * grain.size_um;
        let shade = fractal(q.map(|v| v / scale), 2, grain.seed ^ 0xD21F);
        tint = set.drift.tint.map(|weight| amount * weight * shade);
    }
    if crystal.color_zones > 0.0 {
        // Bands parallel to the faces, each a little darker or paler, browner or bluer than the next.
        let place = material.depth_in(grain.to_outline(q), grain).clamp(0.0, 1.0);
        let band = (place * set.drift.bands + unit(hash(grain.seed ^ 0xBA4D))).floor() as i64;
        let draw = |k| 2.0 * unit(hash_cell([band, k, 3], grain.seed ^ 0xBA4D)) - 1.0;
        let (hue, dark) = (draw(0), 0.5 * draw(1));
        for (k, side) in [hue, 0.0, -hue].into_iter().enumerate() {
            let blue = crystal.zone_hue;
            let weight = blue + 2.0 * (1.0 - blue) * set.drift.tint[k];
            tint[k] += crystal.color_zones * (side * blue + dark * weight);
        }
    }
    tint.map(|v| v.exp() as f32)
}

/// Brownish dust that clouds altered feldspars, as an optical density.
fn cloudiness(set: &Settings, material: &Material, grain: &Grain, p: Vec3) -> f64 {
    let a = material.phase.alteration.clouding;
    if a <= 0.0 {
        return 0.0;
    }
    let q = grain.to_crystal(p);
    // Clouds in feldspar, long streaks along c in pyroxene.
    let streaked = material.crystal.streaked_dust;
    let patch = if streaked {
        set.cloud.streak_patch
            * fractal(p.map(|v| v / set.cloud.streak_patch_um), 2, grain.seed ^ 0xC1)
            + set.cloud.streak
                * fractal(
                    [
                        q[0] / set.cloud.streak_um[0],
                        q[1] / set.cloud.streak_um[1],
                        q[2] / set.cloud.streak_um[2],
                    ],
                    3,
                    0xC3,
                )
    } else {
        // Longer along the crystal, with frayed edges: products creep along cleavages and lamellae.
        let s = set.cloud.patch_um;
        let fray = set.cloud.patch_fray * noise(p.map(|v| v / (0.3 * s)), grain.seed ^ 0xCA);
        let at = [q[0] / s + fray, q[1] / s - fray, q[2] / (set.cloud.patch_stretch * s)];
        fractal(at, 5, grain.seed ^ 0xC1)
    };
    // Some crystals are far more altered than their neighbours.
    let a = if streaked {
        a
    } else {
        a * (set.cloud.grain[0] + set.cloud.grain[1] * unit(hash(grain.seed ^ 0xC6)).powi(2))
    };
    // Specks of several sizes, crowded here and rare there: an even stipple looks printed.
    let dust = if streaked {
        fractal(p.map(|v| v / set.cloud.streak_dust_um), 2, grain.seed ^ 0xC2)
    } else {
        let crowd = fractal(p.map(|v| v / set.cloud.crowd_um), 2, grain.seed ^ 0xC8);
        let fine = noise(p.map(|v| v / set.cloud.fine_um), grain.seed ^ 0xC2);
        let coarse = noise(p.map(|v| v / set.cloud.coarse_um), grain.seed ^ 0xC9);
        let level = set.cloud.level - set.cloud.crowding * crowd;
        set.cloud.fine * smoothstep(level, level + set.cloud.fine_step, fine)
            + set.cloud.coarse
                * smoothstep(
                    level + set.cloud.coarse_steps[0],
                    level + set.cloud.coarse_steps[1],
                    coarse,
                )
            - set.cloud.offset
    };
    // Dust gathers along the many cracks of pyroxenes.
    let a =
        if material.optics.is_some_and(|o| o.principal_indices(589.3)[1] > set.cloud.dense_index) {
            set.cloud.dense_gain * a
        } else {
            a
        };
    a * set.cloud.strength
        * smoothstep(set.cloud.patch_limits[0], set.cloud.patch_limits[1], patch)
        * (set.cloud.dust[0] + set.cloud.dust[1] * dust).max(0.0)
}

/// Fine brown products that darken a fragment of rock: a little in most, a lot in some.
fn weathered(set: &Settings, material: &Material, fragment: &Grain, p: Vec3) -> f64 {
    let amount = unit(hash(fragment.seed ^ 0x3A)).powi(2);
    let patch = fractal(p.map(|v| v / set.fragment.patch_um), 3, fragment.seed ^ 0x3B);
    let dust = fractal(p.map(|v| v / set.fragment.dust_um), 2, fragment.seed ^ 0x3C);
    material.phase.alteration.clouding
        * set.fragment.strength
        * amount
        * (set.fragment.haze + set.fragment.patch * patch + set.fragment.dust * dust).max(0.0)
}

/// Tiny flakes of white mica grown inside altered feldspar. Takes its thickness from the host.
fn secondary_mica(
    set: &Settings,
    material: &Material,
    grain: &Grain,
    p: Vec3,
    depth: f64,
) -> Option<Layer> {
    let a = material.phase.alteration.sericite.unwrap_or(material.phase.alteration.clouding);
    if a <= 0.0 || !material.crystal.sericite {
        return None;
    }
    let patch = fractal(p.map(|v| v / set.sericite.patch_um), 3, grain.seed ^ 0xC1);
    let h = {
        let warped: Vec3 =
            // Flakes follow the cleavages: long along one direction here, another there.
            {
                let q = grain.to_crystal(p);
                let first = noise(p.map(|v| v / set.sericite.turn_um), grain.seed ^ 0xC7) > 0.0;
                let size = if first { set.sericite.flake_um } else { set.sericite.cross_um };
                std::array::from_fn(|k| {
                    q[k] / size[k] + set.sericite.bend * noise(p.map(|v| v / set.sericite.bend_um), k as u64)
                })
            };
        hash_cell(warped.map(|v| v.floor() as i64), grain.seed ^ 0x5E)
    };
    if unit(h) > a * set.sericite.density * smoothstep(0.0, set.sericite.patch_limit, patch) {
        return None;
    }
    let thickness = (depth * set.sericite.max_share)
        .min(set.sericite.thickness_um[0] + set.sericite.thickness_um[1] * unit(hash(h)));
    Some(Layer {
        grain: NOT_A_GRAIN,
        material: u16::MAX,
        twin: 0,
        bend: 0.0,
        flow: 0.0,
        composition: f32::NAN,
        thickness_um: thickness as f32,
        angle: (unit(hash(h ^ 1)) * std::f64::consts::PI) as f32,
        n_slow: set.sericite.index as f32,
        n_fast: (set.sericite.index - set.sericite.birefringence * unit(hash(h ^ 2)).sqrt()) as f32,
        density_slow: [0.0; 3],
        density_fast: [0.0; 3],
    })
}
