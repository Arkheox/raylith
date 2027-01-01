//! A slide cut across another one, in any direction.
//!
//! The rock stays as the first slide knows it. Each point of the new slide asks which grain is there, in the frame of
//! the rock; the crystals are then turned into the frame of the new slide, where the light goes up.

use super::around::Grid;
use super::*;
use crate::recipe::Fold;
use crate::section::Folding;

/// Where the new slide lies.
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    /// Middle of the slide, in the frame of the first one.
    pub middle: Vec3,
    /// Columns: right and down in the new image, and where its light goes, in the frame of the first one.
    pub frame: Mat3,
    /// Width and height, in micrometres.
    pub size: [f64; 2],
}

impl Plane {
    /// `tilt`: angle between the light of both slides. `toward`: where it leans, from x towards y in the first image.
    /// Radians.
    pub fn new(tilt: f64, toward: f64, middle: Vec3, size: [f64; 2]) -> Self {
        let (s, c) = tilt.sin_cos();
        let (sin, cos) = toward.sin_cos();
        let light = [s * cos, s * sin, c];
        let right = [sin, -cos, 0.0];
        Self { middle, frame: from_columns(right, cross(light, right), light), size }
    }

    /// The largest size of a slide through this point that stays in a block, whose middle is at `middle`.
    pub fn widest(&self, middle: Vec3, sides: Vec3) -> [f64; 2] {
        let room: Vec3 =
            std::array::from_fn(|k| 0.5 * sides[k] - (self.middle[k] - middle[k]).abs());
        if room.iter().any(|&v| v < -1e-6) {
            return [0.0; 2];
        }
        // Rounding must not count as leaning.
        let way =
            |a: usize| self.frame.map(|row| if row[a].abs() < 1e-9 { 0.0 } else { row[a].abs() });
        let long = |way: Vec3| {
            let ends = (0..3).filter(|&k| way[k] > 0.0).map(|k| 2.0 * room[k] / way[k]);
            ends.fold(f64::MAX, f64::min)
        };
        let (right, down) = (way(0), way(1));
        let size = [long(right), long(down)];
        let kept = (0..3).filter_map(|k| {
            let taken = size[0] * right[k] + size[1] * down[k];
            (taken > 0.0).then(|| 2.0 * room[k] / taken)
        });
        let kept = kept.fold(1.0, f64::min).max(0.0);
        size.map(|v| kept * v)
    }
}

/// A small box of rock, and what may be in it, see [`Oblique::lump`].
#[derive(Debug)]
pub(super) struct Lump {
    /// Before the folds and the flow, for all the grains but the hard ones.
    soft: [Vec3; 2],
    /// Before the folds alone.
    hard: [Vec3; 2],
    crystals: Vec<u32>,
    cells: Rc<[u32]>,
}

/// The rock in the frame of the first slide, with everything that grew around it.
pub(crate) struct Whole {
    rock: Block,
    grid: Grid,
    zircons: Grid,
    fold: Option<Fold>,
}

#[derive(Clone)]
pub(crate) struct Oblique {
    whole: Arc<Whole>,
    frame: Mat3,
    /// Place in the rock of the point (0, 0, 0) of the slide.
    origin: Vec3,
}

impl std::fmt::Debug for Oblique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Oblique {{ frame: {:?}, origin: {:?} }}", self.frame, self.origin)
    }
}

fn transposed(m: &Mat3) -> Mat3 {
    std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]))
}

fn box_of(points: &[Vec3], slack: f64) -> [Vec3; 2] {
    let side = |k: usize, sign: f64| points.iter().map(|p| sign * p[k]).fold(f64::MIN, f64::max);
    let low: Vec3 = std::array::from_fn(|k| -side(k, -1.0));
    let high: Vec3 = std::array::from_fn(|k| side(k, 1.0));
    let more: Vec3 = std::array::from_fn(|k| slack * (high[k] - low[k]) + 1e-3);
    [std::array::from_fn(|k| low[k] - more[k]), std::array::from_fn(|k| high[k] + more[k])]
}

fn is_in(p: Vec3, [low, high]: [Vec3; 2]) -> bool {
    (0..3).all(|k| p[k] >= low[k] && p[k] <= high[k])
}

impl Around<'_> {
    /// Everything that slides cut elsewhere in the rock need to know of it. `heights`: those it was grown between.
    pub(crate) fn whole(
        &self,
        planes: &[Plane],
        fold: Option<Fold>,
        heights: [f64; 2],
    ) -> Result<Arc<Whole>, RockError> {
        let first = self.first();
        let folding = Folding::new(fold, first.seed, &first.set);
        let more = (3.0 * first.cube + 4.0 * first.suture) / first.flattening.min(1.0)
            + first.lining_um
            + self.longest_shift()
            + 2.0 * folding.reach();
        let used = |seed: Vec3| {
            let p = [seed[0], seed[1] / first.flattening - folding.reach(), seed[2]];
            planes.iter().any(|plane| {
                let q = apply_inverse(&plane.frame, sub(p, plane.middle));
                let half = [0.5 * plane.size[0], 0.5 * plane.size[1], 0.5 * first.thickness_um];
                (0..3).all(|k| q[k].abs() < half[k] + more)
            })
        };
        let mut rock = self.filled(heights, used)?;
        (rock.shapes_in, rock.cells_in, rock.zircons_in) = Default::default();
        let sides = [first.side, first.buckets.rows as f64 * first.buckets.size];
        let ends = ([0.0, 0.0, heights[0]], [sides[0], sides[1], heights[1]]);
        let (mut grid, mut zircons) = (Grid::new(ends.0, ends.1), Grid::new(ends.0, ends.1));
        for (id, shape) in rock.shapes.iter().enumerate() {
            grid.insert(id as u32, shape.center, shape.radius);
            let material = &rock.materials[rock.grains[shape.grain as usize].material];
            if material.crystal.radioactive {
                let radius = shape.radius + rock.set.halo.radius_um;
                zircons.insert(id as u32, shape.center, radius);
            }
        }
        Ok(Arc::new(Whole { rock, grid, zircons, fold }))
    }
}

impl Whole {
    /// The block of one slide.
    pub(crate) fn cut(self: &Arc<Self>, plane: &Plane) -> Result<Block, RockError> {
        let rock = &self.rock;
        let (thickness, base) = (rock.thickness_um, rock.base_um);
        // The new slide counts its heights from the same base.
        let corner = [0.5 * plane.size[0], 0.5 * plane.size[1], base + 0.5 * thickness];
        let origin = sub(plane.middle, apply(&plane.frame, corner));
        // The same grains, seen by the light of the new slide.
        let mut slide = rock.clone();
        let back = transposed(&plane.frame);
        slide.adopted.clear();
        let grains = rock.grains.par_iter().map(|grain| {
            let center = apply(&back, sub(grain.center, origin));
            // Those that the first slide met in a piece of another rock stay out of this one.
            let own = rock.materials.get(grain.material);
            own.map_or_else(|| grain.clone(), |m| m.turned(grain, &back, center))
        });
        slide.grains = Arc::new(grains.collect());
        let level = [base, base + thickness];
        for m in 0..rock.own {
            if let Some(inside) = &rock.materials[m].inside {
                // The pieces of other rocks are drawn as if they had been picked up lying flat in the new slide.
                let around = Around::new(inside, inside.sides(), Some(level))?;
                let mut inside = around.stack(&[base], level)?;
                inside.lower(base)?;
                slide.materials[m].inside = Some(Box::new(inside));
            }
        }
        slide.number_pieces()?;
        let whole = self.clone();
        slide.oblique = Some(Arc::new(Oblique { whole, frame: plane.frame, origin }));
        Ok(slide)
    }
}

impl Block {
    /// Leaves the numbers that another slide gave to the grains of its fragments: they are not the same grains.
    pub(crate) fn skip(&mut self, other: &Self) {
        let own = self.grains.len();
        Arc::make_mut(&mut self.grains).extend_from_slice(&other.grains[own..]);
    }
}

impl Material {
    /// The same grain, turned and moved.
    fn turned(&self, grain: &Grain, turn: &Mat3, center: Vec3) -> Grain {
        let mut out = grain.clone();
        out.center = center;
        out.rotation = mul(turn, &grain.rotation);
        out.states = OnceLock::new();
        if let (Some(state), Some((_, optics, axes))) = (&mut out.lamella, &self.lamella) {
            *state = State::new(optics, &mul(&out.rotation, axes));
        }
        if let (Some(worm), Some(optics)) = (&mut out.worm, &self.worm) {
            let lattice = mul(turn, &worm.1);
            **worm = (State::new(optics, &lattice), lattice);
        }
        if let Some((_, Some((optics, axes)))) = &self.rim {
            for rim in &mut out.rims {
                let lattice = mul(turn, &rim.1);
                *rim = (State::new(optics, &mul(&lattice, axes)), lattice);
            }
        }
        if let Some((_, Some((optics, axes)))) = &self.guest {
            for guest in &mut out.guests {
                let lattice = mul(turn, &guest.1);
                *guest = (State::new(optics, &mul(&lattice, axes)), lattice);
            }
        }
        out
    }

    /// A grain that folds or flow turned around a point, which stays at the same place of the crystal.
    pub(crate) fn turned_around(&self, grain: &Grain, turn: &Mat3, p: Vec3) -> Grain {
        let way = apply(turn, sub(p, grain.center));
        self.turned(grain, turn, sub(p, way))
    }
}

impl Oblique {
    /// Different for every direction and place.
    pub(crate) fn salt(&self) -> u64 {
        let all = self.frame.iter().flatten().chain(&self.origin);
        all.fold(0x0B11, |h, v| hash(h ^ v.to_bits()))
    }

    /// The same point in the frame of the first slide.
    pub(crate) fn to_rock(&self, p: Vec3) -> Vec3 {
        let q = apply(&self.frame, p);
        std::array::from_fn(|k| q[k] + self.origin[k])
    }

    /// Where a point of the rock was before the folds, and how much they turned it there, in radians.
    pub(crate) fn unfolded(&self, p: Vec3) -> (Vec3, f64) {
        let folding = Folding::new(self.whole.fold, self.whole.rock.seed, &self.whole.rock.set);
        let (y, turned) = folding.undo(p[0], p[1]);
        ([p[0], y, p[2]], turned.to_radians())
    }

    /// Turn of the frame of the new slide that stands for a turn about the upright of the rock.
    pub(crate) fn turn(&self, angle: f64) -> Mat3 {
        let upright = rotation([0.0, 0.0, 1.0], angle);
        mul(&transposed(&self.frame), &mul(&upright, &self.frame))
    }

    /// See [`Around::level`].
    fn level(&self, z: f64) -> f64 {
        let [bottom, top] = self.whole.rock.slide();
        self.whole.rock.level_um + (z - top).max(0.0) + (z - bottom).min(0.0)
    }

    /// The same, before the rock flowed around its hard grains.
    fn before(&self, p: Vec3) -> Vec3 {
        self.whole.rock.wrap.as_ref().map_or(p, |w| {
            let [x, y] = w.undo([p[0], p[1]], self.level(p[2]));
            [x, y, p[2]]
        })
    }

    /// See [`Block::drawn`]. Nothing turns about the light here: [`Self::turned`] gives the turn.
    pub(super) fn drawn(&self, grain: u32, p: Vec3) -> (Vec3, f64) {
        let (mut q, _) = self.unfolded(self.to_rock(p));
        if !self.whole.rock.is_hard(self.whole.rock.grains[grain as usize].material) {
            q = self.before(q);
        }
        (apply_inverse(&self.frame, sub(q, self.origin)), 0.0)
    }

    /// How much folds and flow turned a grain there about the upright of the rock, radians.
    pub(crate) fn turned(&self, grain: u32, p: Vec3) -> f64 {
        let (q, turned) = self.unfolded(self.to_rock(p));
        let hard = self.whole.rock.is_hard(self.whole.rock.grains[grain as usize].material);
        let wrap = self.whole.rock.wrap.as_ref().filter(|_| !hard);
        turned + wrap.map_or(0.0, |w| w.turn([q[0], q[1]], self.level(q[2])))
    }

    /// Crystals that may have a halo at a point of the slide.
    pub(super) fn zircons(&self, p: Vec3) -> &[u32] {
        self.whole.zircons.at(self.to_rock(p))
    }

    /// What the rays of a square may meet through the whole slide.
    pub(super) fn lump(&self, [x, y]: [f64; 2], half: f64) -> Lump {
        let slide = self.whole.rock.slide();
        let corners: Vec<Vec3> = (0..8)
            .map(|k| {
                let side = |bit: usize| if k >> bit & 1 == 1 { half } else { -half };
                [x + side(0), y + side(1), slide[k >> 2]]
            })
            .collect();
        self.lump_of(&corners)
    }

    fn lump_of(&self, points: &[Vec3]) -> Lump {
        let rock = &self.whole.rock;
        let flat: Vec<Vec3> = points.iter().map(|p| self.unfolded(self.to_rock(*p)).0).collect();
        // Straight lines stay straight without folds.
        let bends = self.whole.fold.is_some_and(|f| f.amplitude_um > 0.0);
        let hard = box_of(&flat, if bends { 0.1 } else { 0.0 });
        let before: Vec<Vec3> = flat.iter().map(|p| self.before(*p)).collect();
        let soft = match rock.wrap {
            Some(_) => box_of(&before, 0.2),
            None => hard,
        };
        let near = |[low, high]: [Vec3; 2], own: &dyn Fn(u32) -> bool| -> Vec<u32> {
            let more = rock.lining_um;
            let (low, high) = (low.map(|v| v - more), high.map(|v| v + more));
            let middle: Vec3 = std::array::from_fn(|k| 0.5 * (low[k] + high[k]));
            let half = sub(high, middle);
            let around = dot(half, half).sqrt();
            let mut found = self.whole.grid.within(low, high);
            found.retain(|&id| {
                let shape = &rock.shapes[id as usize];
                let gap: Vec3 = std::array::from_fn(|k| {
                    (low[k] - shape.center[k]).max(shape.center[k] - high[k]).max(0.0)
                });
                if !own(id) || dot(gap, gap) > shape.radius * shape.radius {
                    return false;
                }
                let grain = &rock.grains[shape.grain as usize];
                let material = &rock.materials[grain.material];
                material.crystal.mottling_deg > 0.0
                    || material.beyond(grain.to_crystal(middle), grain)
                        < around + Block::reach(material, grain.size_um).1
            });
            found
        };
        let crystals = if rock.wrap.is_some() {
            let mut out = near(hard, &|id| rock.is_hard_shape(id));
            out.extend(near(soft, &|id| !rock.is_hard_shape(id)));
            out
        } else {
            near(soft, &|_| true)
        };
        let reach = 1.9 * rock.suture + rock.lining_um;
        let own = |v: Vec3, more: f64| [v[0] + more, (v[1] + more) * rock.flattening, v[2] + more];
        let cells = rock.cells_of(own(soft[0], -reach), own(soft[1], reach)).into();
        Lump { soft, hard, crystals, cells }
    }

    /// What holds a point of the slide.
    pub(super) fn locate(&self, lump: Option<&Lump>, p: Vec3) -> Hit {
        let (q, _) = self.unfolded(self.to_rock(p));
        let from = self.before(q);
        let own;
        let lump = match lump.filter(|l| is_in(from, l.soft) && is_in(q, l.hard)) {
            Some(lump) => lump,
            None => {
                own = self.lump_of(&[p]);
                &own
            }
        };
        let level = self.level(q[2]);
        let wraps = self.whole.rock.wrap.is_some();
        let crystals = lump.crystals.iter().filter_map(|&id| {
            let shape = &self.whole.rock.shapes[id as usize];
            let at = if wraps && self.whole.rock.is_hard_shape(id) { q } else { from };
            let d = sub(at, shape.center);
            (dot(d, d) <= shape.radius * shape.radius).then(|| Near {
                shape: id,
                at: [at[0], at[1]],
                outline: Cell::new(None),
                level,
                outer: ANYWHERE,
                inner: NOWHERE,
                aside: false,
                path: None,
                round: None,
            })
        });
        let nearby = Nearby {
            crystals: crystals.collect(),
            cells: Some(lump.cells.clone()),
            from: [from[0], from[1]],
            lump: None,
        };
        self.whole.rock.locate_among(&nearby, q)
    }
}
