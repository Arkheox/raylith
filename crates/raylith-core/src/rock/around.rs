//! The rock around the slide: what the saw took away.
//!
//! A block only holds the crystals that its slide may meet. Here the others grow above, below and
//! beside, as crowded as in the slide, without ever touching it: the section stays the same, and each
//! of its grains finds the neighbours that stopped its growth.

use super::*;

/// A crystal, among those of the block and those that grew around.
#[derive(Clone, Copy)]
struct Placed {
    /// Rank in the grains of the block, then in `Around::extra`.
    grain: u32,
    center: Vec3,
    radius: f64,
    /// Phases that grow earlier take the space first; within a phase, the lower rank does.
    group: usize,
    rank: f64,
}

/// Lists of the crystals that may hold a point, over a box. Points outside use the nearest cell.
struct Grid {
    low: Vec3,
    step: Vec3,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    const SIDE: usize = 48;

    fn new(low: Vec3, high: Vec3) -> Self {
        let step = std::array::from_fn(|k| (high[k] - low[k]) / Self::SIDE as f64);
        Self { low, step, cells: vec![Vec::new(); Self::SIDE.pow(3)] }
    }

    fn cell(&self, p: Vec3) -> [usize; 3] {
        std::array::from_fn(|k| {
            (((p[k] - self.low[k]) / self.step[k]).max(0.0) as usize).min(Self::SIDE - 1)
        })
    }

    fn insert(&mut self, id: u32, center: Vec3, radius: f64) {
        let first = self.cell(center.map(|v| v - radius));
        let last = self.cell(center.map(|v| v + radius));
        for k in first[2]..=last[2] {
            for j in first[1]..=last[1] {
                for i in first[0]..=last[0] {
                    self.cells[(k * Self::SIDE + j) * Self::SIDE + i].push(id);
                }
            }
        }
    }

    fn at(&self, p: Vec3) -> &[u32] {
        let [i, j, k] = self.cell(p);
        &self.cells[(k * Self::SIDE + j) * Self::SIDE + i]
    }
}

/// Seeds of the matrix, one per cube, in the frame where flattened grains are round.
struct Cubes {
    first: [i64; 3],
    count: [i64; 3],
    /// Seed, weight, and rank among the cells of the block or `u32::MAX`.
    seeds: Vec<(Vec3, f64, u32)>,
    /// Cubes that can hold the owner of a point, the closest first.
    around: Vec<[i64; 3]>,
}

impl Cubes {
    fn index(&self, c: [i64; 3]) -> Option<usize> {
        let c: [i64; 3] = std::array::from_fn(|k| c[k] - self.first[k]);
        (0..3)
            .all(|k| (0..self.count[k]).contains(&c[k]))
            .then(|| ((c[2] * self.count[1] + c[1]) * self.count[0] + c[0]) as usize)
    }
}

/// What holds a point of the rock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    /// Rank in `block.grains`. The grains that grew around the slide come after them.
    pub grain: u32,
    pub material: usize,
}

/// True size and shape of a grain. Lengths are the axes of the ellipsoid that spreads the same way.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub volume_um3: f64,
    pub length_um: f64,
    pub breadth_um: f64,
    pub thickness_um: f64,
    /// Sides of the box around it, along the axes of the section.
    pub extent_um: Vec3,
}

pub struct Around<'a> {
    block: &'a Block,
    extra: Vec<Grain>,
    /// In the order of growth.
    shapes: Vec<Placed>,
    grid: Grid,
    cubes: Cubes,
    /// Place of each grain of the block in `shapes`, or its cell in the matrix.
    place: Vec<Option<Place>>,
}

#[derive(Clone, Copy)]
enum Place {
    Shape(u32),
    Cell(u32),
}

/// Volume of the boxes that hold the centres of all the balls of a radius that touch a box.
fn reached(low: Vec3, high: Vec3, radius: f64) -> f64 {
    (0..3).map(|k| high[k] - low[k] + 2.0 * radius).product()
}

/// Radius of a ball that holds a box around a grain.
fn ball(place: Place, half: Vec3) -> f64 {
    match place {
        Place::Shape(_) => half[0],
        Place::Cell(_) => dot(half, half).sqrt(),
    }
}

fn within(p: Vec3, low: Vec3, high: Vec3, more: f64) -> bool {
    (0..3).all(|k| p[k] >= low[k] - more && p[k] <= high[k] + more)
}

/// Spreads points evenly in the unit cube, without lines or planes (Roberts, R3 sequence).
fn spread(n: usize) -> Vec3 {
    [0.819_172_513_396_164_4, 0.671_043_606_703_789_3, 0.549_700_477_901_969_6]
        .map(|a| (0.5 + a * (n + 1) as f64).fract())
}

/// Eigenvalues of a symmetric matrix, the largest first (Jacobi).
fn eigenvalues(mut m: Mat3) -> Vec3 {
    for _ in 0..12 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if m[p][q].abs() < 1e-300 {
                continue;
            }
            let angle = 0.5 * (2.0 * m[p][q]).atan2(m[q][q] - m[p][p]);
            let (s, c) = angle.sin_cos();
            let mut r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            (r[p][p], r[q][q], r[p][q], r[q][p]) = (c, c, s, -s);
            let turned: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| r[j][i]));
            m = mul(&turned, &mul(&m, &r));
        }
    }
    let mut out = [m[0][0], m[1][1], m[2][2]];
    out.sort_by(|a, b| b.total_cmp(a));
    out
}

impl<'a> Around<'a> {
    /// `size` is that of the block along x and y. Without `depth_um`, the rock grows as far as it is
    /// needed to know the grains of the slide entirely; otherwise only above and below, to fill a
    /// box of that depth with the slide in its middle.
    pub fn new(block: &'a Block, size: [f64; 2], depth_um: Option<f64>) -> Result<Self, RockError> {
        let materials = &block.materials;
        let slide = ([0.0; 3], [size[0], size[1], block.thickness_um]);
        // Rounded grains share their contacts, so that they grow together.
        let is_round = |m: usize| materials[m].phase.habit == Habit::Rounded;
        let packed = |m: usize| is_round(m) && !materials[m].phase.placement.loose;
        let first_round = (0..materials.len()).find(|&m| packed(m));
        let group_of = |m: usize| if packed(m) { first_round.unwrap_or(m) } else { m };
        let mut known: Vec<Vec<Placed>> = vec![Vec::new(); materials.len()];
        for shape in &block.shapes {
            let m = block.grains[shape.grain as usize].material;
            let group = group_of(m);
            let center = block.grains[shape.grain as usize].center;
            known[m].push(Placed {
                grain: shape.grain,
                center,
                radius: shape.radius,
                group,
                rank: 0.0,
            });
        }
        for list in &mut known {
            let count = list.len() as f64;
            for (i, shape) in list.iter_mut().enumerate() {
                shape.rank = (i as f64 + 0.5) / count;
            }
        }
        // How far each phase can cut the grains of the slide that grew after it.
        let bend = 2.2 * block.suture;
        let mut reach = vec![4.0 * block.cube + bend; materials.len()];
        for m in 0..materials.len() {
            // Veins have no known end, and nobody asks for their size.
            if materials[m].phase.placement.vein {
                continue;
            }
            let largest = known[m].iter().map(|s| 2.0 * s.radius).fold(0.0, f64::max);
            for (k, v) in reach.iter_mut().enumerate() {
                if group_of(k) <= group_of(m) {
                    *v = v.max(largest);
                }
            }
        }
        let region = |more: f64| match depth_um {
            None => (slide.0.map(|v| v - more), slide.1.map(|v| v + more)),
            Some(depth) => {
                let aside = 0.5 * (depth - block.thickness_um).max(0.0);
                let (mut low, mut high) = slide;
                (low[2], high[2]) = (low[2] - aside, high[2] + aside);
                (low, high)
            }
        };
        let widest = region(reach.iter().copied().fold(0.0, f64::max));
        let mut out = Self {
            block,
            extra: Vec::new(),
            shapes: known.iter().flatten().copied().collect(),
            grid: Grid::new(widest.0, widest.1),
            cubes: Self::cubes(block, region(4.0 * block.cube + bend))?,
            place: Vec::new(),
        };
        for id in 0..out.shapes.len() as u32 {
            out.list(id);
        }
        let most = (block.set.solid.crystals as f64).max(block.shapes.len() as f64 * 2.0);
        let mut rng = Rng::new(hash(block.seed ^ 0x3D));
        for m in 0..materials.len() {
            // Loose grains do not cut each other: alone, each is known already. Veins
            // are rare.
            let placement = &materials[m].phase.placement;
            if depth_um.is_none() && (placement.loose || placement.vein) {
                continue;
            }
            let mut region = region(reach[m]);
            // Small crystals are countless around large ones. Far from the slide, a grain keeps the
            // little room that they would take.
            while depth_um.is_none() && out.wanted(&known[m], slide, region) > most {
                let closer = |v: f64, edge: f64| edge + 0.9 * (v - edge);
                region.0 = std::array::from_fn(|k| closer(region.0[k], slide.0[k]));
                region.1 = std::array::from_fn(|k| closer(region.1[k], slide.1[k]));
            }
            out.grow(m, group_of(m), &known[m], slide, region, &mut rng)?;
        }
        let order =
            |a: &Placed, b: &Placed| (a.group.cmp(&b.group)).then(a.rank.total_cmp(&b.rank));
        out.shapes.sort_by(order);
        out.grid = Grid::new(widest.0, widest.1);
        for id in 0..out.shapes.len() as u32 {
            out.list(id);
        }
        out.place = vec![None; block.grains.len()];
        for (id, shape) in out.shapes.iter().enumerate() {
            if let Some(place) = out.place.get_mut(shape.grain as usize) {
                *place = Some(Place::Shape(id as u32));
            }
        }
        for (id, cell) in block.cells.iter().enumerate() {
            out.place[cell.grain as usize] = Some(Place::Cell(id as u32));
        }
        Ok(out)
    }

    fn list(&mut self, id: u32) {
        let shape = self.shapes[id as usize];
        self.grid.insert(id, shape.center, shape.radius);
    }

    /// How many crystals of a phase a box holds, from those that the slide meets. Each stands for the
    /// number that misses it: crystals are thrown on the slide whatever their size, so that the rock
    /// holds more small ones than it shows.
    fn wanted(&self, known: &[Placed], slide: (Vec3, Vec3), region: (Vec3, Vec3)) -> f64 {
        let ratio = |r: f64| reached(region.0, region.1, r) / reached(slide.0, slide.1, r);
        known.iter().map(|s| ratio(s.radius)).sum()
    }

    /// Adds the crystals of one phase that miss the slide. Those that reach it are all known.
    fn grow(
        &mut self,
        m: usize,
        group: usize,
        known: &[Placed],
        slide: (Vec3, Vec3),
        region: (Vec3, Vec3),
        rng: &mut Rng,
    ) -> Result<(), RockError> {
        let block = self.block;
        let material = &block.materials[m];
        let phase = &material.phase;
        let ratio =
            |radius: f64| reached(region.0, region.1, radius) / reached(slide.0, slide.1, radius);
        let wanted = self.wanted(known, slide, region);
        let most_crystals = (block.set.solid.crystals as f64).max(2.0 * block.shapes.len() as f64);
        if wanted > most_crystals {
            return Err(RockError::Recipe(format!(
                "too many crystals of {} in this block: choose a smaller one, or raise \
                 settings.solid.crystals",
                material.name()
            )));
        }
        let size = |t: f64| phase.size_um * (phase.shape.size_spread * t).exp();
        // Same law of sizes as in the slide, each weighed by what the box holds for one crystal met.
        const CLASSES: usize = 256;
        let limit = block.set.shape.size_limit;
        let mut total = 0.0;
        let classes: Vec<(f64, f64)> = (0..CLASSES)
            .map(|c| {
                let t = 2.0 * limit * (c as f64 + 0.5) / CLASSES as f64 - limit;
                total += (-0.5 * t * t).exp() * ratio(material.radius(size(t)));
                (total, t)
            })
            .collect();
        for _ in 0..(wanted + rng.uniform()) as usize {
            let pick = rng.uniform() * total;
            let t = classes[classes.partition_point(|c| c.0 < pick).min(CLASSES - 1)].1;
            let size = size(t + 2.0 * limit * (rng.uniform() - 0.5) / CLASSES as f64);
            let radius = material.radius(size);
            // As in the slide, no crystal starts inside another.
            for _ in 0..50 {
                let center: Vec3 =
                    std::array::from_fn(|k| rng.range(region.0[k] - radius, region.1[k] + radius));
                if within(center, slide.0, slide.1, radius) {
                    break;
                }
                if self
                    .grid
                    .at(center)
                    .iter()
                    .any(|&id| !self.is_vein(id) && self.holds(id, center).is_some())
                {
                    continue;
                }
                let grain = material.grain(m, center, size, rng);
                let covers = known.iter().any(|s| {
                    let d = sub(s.center, center);
                    dot(d, d) < radius * radius && self.margin(&grain, radius, s.center).is_some()
                });
                if covers {
                    continue;
                }
                let id = self.shapes.len() as u32;
                self.shapes.push(Placed {
                    grain: (block.grains.len() + self.extra.len()) as u32,
                    center,
                    radius,
                    group,
                    rank: rng.uniform(),
                });
                self.extra.push(grain);
                self.list(id);
                break;
            }
        }
        Ok(())
    }

    fn cubes(block: &Block, (low, high): (Vec3, Vec3)) -> Result<Cubes, RockError> {
        let (h, flat) = (block.cube, [1.0, block.flattening, 1.0]);
        // The owner of a point is less than two cubes away.
        let first = std::array::from_fn(|k| (low[k] * flat[k] / h).floor() as i64 - 3);
        let last: [i64; 3] = std::array::from_fn(|k| (high[k] * flat[k] / h).ceil() as i64 + 3);
        let count: [i64; 3] = std::array::from_fn(|k| last[k] - first[k]);
        if count.iter().map(|&v| v as f64).product::<f64>() > 5e7 {
            return Err(RockError::Recipe(
                "too many small grains around the slide: choose a smaller block".into(),
            ));
        }
        let mut around: Vec<[i64; 3]> =
            (0..125).map(|n| [n % 5 - 2, n / 5 % 5 - 2, n / 25 - 2]).collect();
        around.sort_by_key(|c| c.iter().map(|v| v * v).sum::<i64>());
        let total = count.iter().product::<i64>();
        let seeds = (0..total)
            .into_par_iter()
            .map(|n| {
                let c = [n % count[0], n / count[0] % count[1], n / count[0] / count[1]];
                let c: [i64; 3] = std::array::from_fn(|k| c[k] + first[k]);
                let mut rng = Rng::new(hash_cell(c, block.seed ^ 0x5EED));
                let seed = c.map(|c| (c as f64 + rng.uniform()) * h);
                (seed, h * h * block.cube_spread * rng.uniform(), u32::MAX)
            })
            .collect();
        let mut cubes = Cubes { first, count, seeds, around };
        for (id, cell) in block.cells.iter().enumerate() {
            if let Some(at) = cubes.index(cell.seed.map(|v| (v / h).floor() as i64)) {
                cubes.seeds[at] = (cell.seed, cell.weight, id as u32);
            }
        }
        Ok(cubes)
    }

    pub fn grain(&self, id: u32) -> &Grain {
        let own = self.block.grains.len();
        self.block.grains.get(id as usize).unwrap_or_else(|| &self.extra[id as usize - own])
    }

    /// Distance to the edge if the crystal reaches the point. In the slide, the outline is the same at
    /// every depth; beyond, it goes on from there.
    fn margin(&self, grain: &Grain, radius: f64, p: Vec3) -> Option<f64> {
        self.block.inside_at(grain, radius, p, self.level(p), &Cell::new(None))
    }

    fn level(&self, p: Vec3) -> f64 {
        let t = self.block.thickness_um;
        0.5 * t + (p[2] - t).max(0.0) + p[2].min(0.0)
    }

    fn holds(&self, id: u32, p: Vec3) -> Option<f64> {
        let shape = &self.shapes[id as usize];
        let d = sub(p, shape.center);
        if dot(d, d) > shape.radius * shape.radius {
            return None;
        }
        self.margin(self.grain(shape.grain), shape.radius, p)
    }

    fn is_vein(&self, id: u32) -> bool {
        let m = self.grain(self.shapes[id as usize].grain).material;
        self.block.materials[m].phase.placement.vein
    }

    fn is_round(&self, id: u32) -> bool {
        let m = self.grain(self.shapes[id as usize].grain).material;
        self.block.materials[m].phase.habit == Habit::Rounded
    }

    /// Same rule as [`Block::crystal_among`]: the first wins, but rounded grains flatten each other.
    fn crystal(&self, p: Vec3) -> Option<u32> {
        let mut found = self.grid.at(p).iter().filter_map(|&id| Some((id, self.holds(id, p)?)));
        let first = found.next()?;
        if !self.is_round(first.0) {
            return Some(first.0);
        }
        let others = found.filter(|o| self.is_round(o.0));
        Some(others.fold(first, |best, o| if o.1 > best.1 { o } else { best }).0)
    }

    /// Rank of the cube whose seed owns a point of the matrix.
    fn cell(&self, p: Vec3) -> Option<usize> {
        let block = self.block;
        let mut q = p;
        if block.suture > 0.0 {
            q = block.bent(p);
        }
        q[1] *= block.flattening;
        let h = block.cube;
        let own = q.map(|v| (v / h).floor() as i64);
        let heaviest = h * h * block.cube_spread;
        let mut best = (f64::MAX, None);
        for step in &self.cubes.around {
            let c: [i64; 3] = std::array::from_fn(|k| own[k] + step[k]);
            // Distance to the cube itself.
            let gap: Vec3 = std::array::from_fn(|k| {
                (c[k] as f64 * h - q[k]).max(q[k] - (c[k] + 1) as f64 * h).max(0.0)
            });
            if dot(gap, gap) - heaviest >= best.0 {
                continue;
            }
            let Some(at) = self.cubes.index(c) else { continue };
            let (seed, weight, _) = &self.cubes.seeds[at];
            let d = sub(q, *seed);
            let power = dot(d, d) - weight;
            if power < best.0 {
                best = (power, Some(at));
            }
        }
        best.1
    }

    /// The resin that holds this point, where the grain of this place came apart from its neighbours.
    fn resin(&self, place: Place, p: Vec3) -> Option<u32> {
        let block = self.block;
        block.gap?;
        let close = |id: u32, limit: f64| {
            let shape = &self.shapes[id as usize];
            let grain = self.grain(shape.grain);
            let level = self.level(p);
            block.is_close(grain, shape.radius, p, level, &Cell::new(None), limit)
        };
        let (resin, open) = match place {
            Place::Shape(id) => {
                let grain = self.grain(self.shapes[id as usize].grain);
                let material = &block.materials[grain.material];
                let (resin, width) = block.opening(grain.size_um, material, p)?;
                (resin, self.holds(id, p).is_some_and(|margin| margin < width))
            }
            Place::Cell(at) => {
                let known = self.cubes.seeds[at as usize].2;
                let known = block.cells.get(known as usize).map(|c| c.grain as usize);
                let material = match known {
                    Some(grain) => &block.materials[block.grains[grain].material],
                    // A cell that misses the slide: any mineral of the matrix will do.
                    None => block
                        .materials
                        .iter()
                        .find(|m| m.phase.habit == Habit::Mosaic && !m.is_void())?,
                };
                let (resin, width) = block.opening(block.cube, material, p)?;
                let open = self.is_near_cell(at as usize, p, width)
                    || self.grid.at(p).iter().any(|&id| close(id, width));
                (resin, open)
            }
        };
        open.then_some(resin)
    }

    /// Same as [`Block::is_near_cell`]. `at` is the rank of a cube.
    fn is_near_cell(&self, at: usize, p: Vec3, limit: f64) -> bool {
        let block = self.block;
        let mut q = if block.suture > 0.0 { block.bent(p) } else { p };
        q[1] *= block.flattening;
        let power = |(seed, weight, _): &(Vec3, f64, u32)| {
            let d = sub(q, *seed);
            dot(d, d) - weight
        };
        let own = &self.cubes.seeds[at];
        let mine = power(own);
        let middle = q.map(|v| (v / block.cube).floor() as i64);
        self.cubes.around.iter().any(|step| {
            let c = std::array::from_fn(|k| middle[k] + step[k]);
            self.cubes.index(c).filter(|&c| c != at).is_some_and(|c| {
                let other = &self.cubes.seeds[c];
                let gap = sub(other.0, own.0);
                (power(other) - mine) / (2.0 * dot(gap, gap).sqrt()) < limit
            })
        })
    }

    /// Grain that holds a point of the rock, in the frame of the block.
    pub fn owner(&self, p: Vec3) -> Option<Owner> {
        let place = match self.crystal(p) {
            Some(id) => Place::Shape(id),
            None => Place::Cell(self.cell(p)? as u32),
        };
        if let Some(grain) = self.resin(place, p) {
            return Some(Owner { grain, material: self.grain(grain).material });
        }
        if let Place::Shape(id) = place {
            let grain = self.shapes[id as usize].grain;
            return Some(Owner { grain, material: self.grain(grain).material });
        }
        let Place::Cell(at) = place else { unreachable!("a shape has a grain") };
        let at = at as usize;
        let known = self.cubes.seeds[at].2;
        if known != u32::MAX {
            let grain = self.block.cells[known as usize].grain;
            return Some(Owner { grain, material: self.grain(grain).material });
        }
        // A cell that misses the slide takes a mineral of the matrix at random.
        let materials = self.block.materials.iter().enumerate();
        let mosaic = materials.filter(|(_, m)| m.phase.habit == Habit::Mosaic);
        let phases: Vec<(usize, f64)> = mosaic.map(|(k, m)| (k, m.phase.fraction)).collect();
        let total: f64 = phases.iter().map(|p| p.1).sum();
        let mut pick = unit(hash_cell([at as i64, 0, 0], self.block.seed ^ 0x3D3D)) * total;
        let chosen = phases.iter().find(|p| {
            pick -= p.1;
            pick < 0.0
        });
        let material = chosen.or(phases.last())?.0;
        Some(Owner { grain: (self.block.grains.len() + self.extra.len() + at) as u32, material })
    }

    /// Crystals that grew before a grain, or into it, close enough to cut it.
    fn rivals(&self, place: Place, center: Vec3, radius: f64) -> Vec<u32> {
        let first = self.grid.cell(center.map(|v| v - radius));
        let last = self.grid.cell(center.map(|v| v + radius));
        let mut out = Vec::new();
        for k in first[2]..=last[2] {
            for j in first[1]..=last[1] {
                for i in first[0]..=last[0] {
                    out.extend_from_slice(&self.grid.cells[(k * Grid::SIDE + j) * Grid::SIDE + i]);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out.retain(|&id| {
            let shape = &self.shapes[id as usize];
            let d = sub(shape.center, center);
            let earlier = match place {
                Place::Shape(own) => {
                    id < own || (id > own && self.is_round(own) && self.is_round(id))
                }
                Place::Cell(_) => true,
            };
            earlier && dot(d, d) < (shape.radius + radius).powi(2)
        });
        out
    }

    /// False only if the crystal surely stays out of a ball.
    fn comes_near(&self, id: u32, center: Vec3, radius: f64) -> bool {
        let grain = self.grain(self.shapes[id as usize].grain);
        let material = &self.block.materials[grain.material];
        if material.crystal.mottling_deg > 0.0 {
            return true;
        }
        let beyond = material.beyond(grain.to_crystal(center), grain);
        beyond < radius + Block::reach(material, grain.size_um).1
    }

    /// Whether a grain of the block reaches a point. Loose grains do not grow against each other.
    fn reaches(&self, place: Place, rivals: &[u32], p: Vec3) -> bool {
        match place {
            Place::Shape(own) => {
                let Some(margin) = self.holds(own, p) else { return false };
                let m = self.grain(self.shapes[own as usize].grain).material;
                if self.block.materials[m].phase.placement.loose {
                    return true;
                }
                let round = self.is_round(own);
                !rivals.iter().any(|&id| {
                    self.holds(id, p).is_some_and(|other| {
                        !(round && self.is_round(id))
                            || other > margin
                            || (other == margin && id < own)
                    })
                })
            }
            Place::Cell(own) => {
                let cell = self.cell(p).map(|at| self.cubes.seeds[at].2);
                cell == Some(own) && !rivals.iter().any(|&id| self.holds(id, p).is_some())
            }
        }
    }

    /// Whether resin took this point from a grain of the block.
    fn gives_way(&self, place: Place, p: Vec3) -> bool {
        let place = match place {
            // Its rank among the cubes rather than among the cells.
            Place::Cell(id) => {
                let seed = self.block.cells[id as usize].seed;
                let at = self.cubes.index(seed.map(|v| (v / self.block.cube).floor() as i64));
                Place::Cell(at.expect("the cubes hold every cell") as u32)
            }
            shape => shape,
        };
        self.resin(place, p).is_some()
    }

    /// Tells whether a grain of the block reaches a point.
    pub fn reach_of(&self, grain: u32) -> Option<impl Fn(Vec3) -> bool + Sync + '_> {
        let (place, center, half, _) = self.frame(grain)?;
        let rivals = self.rivals(place, center, ball(place, half));
        Some(move |p: Vec3| self.reaches(place, &rivals, p) && !self.gives_way(place, p))
    }

    /// Box around a cell of the matrix, wavy edges included.
    fn cell_box(&self, id: u32) -> (Vec3, Vec3) {
        let block = self.block;
        let cell = &block.cells[id as usize];
        let h = block.cube;
        let own = cell.seed.map(|v| (v / h).floor() as i64);
        // Without the waviness, a cell ends at planes: (normal, distance) from its seed.
        let mut planes: Vec<(f64, Vec3)> = Vec::new();
        for c in 0..729 {
            let c = [own[0] + c % 9 - 4, own[1] + c / 9 % 9 - 4, own[2] + c / 81 - 4];
            let Some(at) = self.cubes.index(c).filter(|_| c != own) else { continue };
            let (seed, weight, _) = self.cubes.seeds[at];
            let gap = sub(seed, cell.seed);
            let length = dot(gap, gap).sqrt();
            let distance = (dot(gap, gap) + cell.weight - weight) / (2.0 * length);
            planes.push((distance, gap.map(|v| v / length)));
        }
        planes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for n in 0..12_000 {
            let q = spread(n).map(|v| (4.0 * v - 2.0) * h);
            if planes.iter().all(|(d, n)| dot(*n, q) <= *d) {
                for k in 0..3 {
                    (low[k], high[k]) = (low[k].min(q[k]), high[k].max(q[k]));
                }
            }
        }
        if low[0] > high[0] {
            (low, high) = ([-2.0 * h; 3], [2.0 * h; 3]);
        }
        let more = 0.2 * h + 2.2 * block.suture;
        let flat = [1.0, block.flattening, 1.0];
        let out =
            |v: Vec3, more: f64| std::array::from_fn(|k| (cell.seed[k] + v[k]) / flat[k] + more);
        (out(low, -more), out(high, more))
    }

    /// Centre, half sides of a box that holds a grain, and directions of these sides.
    fn frame(&self, grain: u32) -> Option<(Place, Vec3, Vec3, Mat3)> {
        let place = (*self.place.get(grain as usize)?)?;
        Some(match place {
            Place::Shape(id) => {
                let shape = &self.shapes[id as usize];
                let grain = self.grain(shape.grain);
                (place, grain.center, [shape.radius; 3], grain.rotation)
            }
            Place::Cell(id) => {
                let (low, high) = self.cell_box(id);
                let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
                let half = std::array::from_fn(|k| 0.5 * (high[k] - low[k]));
                (place, std::array::from_fn(|k| 0.5 * (low[k] + high[k])), half, axes)
            }
        })
    }

    /// Real size of a grain of the block. None for a vein, whose end is unknown, and when nothing of it
    /// is found.
    pub fn body(&self, grain: u32) -> Option<Body> {
        let vein = self.block.materials[self.grain(grain).material].phase.placement.vein;
        if vein {
            return None;
        }
        let (place, center, half, axes) = self.frame(grain)?;
        let mut rivals = Vec::new();
        let (mut low, mut high) = (half.map(|v| -v), half);
        let place_of = |q: Vec3| {
            let p = apply(&axes, q);
            std::array::from_fn(|k| p[k] + center[k])
        };
        let probe = |low: Vec3, high: Vec3, rivals: &[u32], count: usize| -> Vec<Vec3> {
            (0..count)
                .map(|n| {
                    let s = spread(n);
                    std::array::from_fn(|k| low[k] + s[k] * (high[k] - low[k]))
                })
                .filter(|&q| {
                    let p = place_of(q);
                    self.reaches(place, rivals, p) && !self.gives_way(place, p)
                })
                .collect()
        };
        // Quick looks close the box around the grain, thin sheets included. The first ones forget its
        // neighbours, to keep only those that touch the box.
        let first = usize::from(matches!(place, Place::Cell(_)));
        for look in first..3 {
            if look == 2 {
                rivals = self.rivals(place, center, ball(place, half));
                let middle = place_of(std::array::from_fn(|k| 0.5 * (low[k] + high[k])));
                let side: Vec3 = std::array::from_fn(|k| 0.5 * (high[k] - low[k]));
                let radius = dot(side, side).sqrt();
                rivals.retain(|&id| {
                    let shape = &self.shapes[id as usize];
                    let q = apply_inverse(&axes, sub(shape.center, center));
                    let gap: Vec3 =
                        std::array::from_fn(|k| (low[k] - q[k]).max(q[k] - high[k]).max(0.0));
                    dot(gap, gap) < shape.radius * shape.radius
                        && self.comes_near(id, middle, radius)
                });
            }
            let mut found = probe(low, high, &rivals, 1200);
            if found.len() < 12 {
                found = probe(low, high, &rivals, 12_000);
            }
            if found.is_empty() {
                return None;
            }
            for k in 0..3 {
                let more = (high[k] - low[k]) / 10.0;
                let (a, b) =
                    found.iter().fold((f64::MAX, f64::MIN), |r, q| (r.0.min(q[k]), r.1.max(q[k])));
                (low[k], high[k]) = (low[k].max(a - more), high[k].min(b + more));
            }
        }
        let count = self.block.set.solid.points;
        let found = probe(low, high, &rivals, count);
        if found.is_empty() {
            return None;
        }
        let n = found.len() as f64;
        let volume = n / count as f64 * (0..3).map(|k| high[k] - low[k]).product::<f64>();
        let mean: Vec3 = std::array::from_fn(|k| found.iter().map(|q| q[k]).sum::<f64>() / n);
        let mut spread = [[0.0; 3]; 3];
        let (mut least, mut most) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in &found {
            let d = sub(*q, mean);
            for i in 0..3 {
                for j in 0..3 {
                    spread[i][j] += d[i] * d[j] / n;
                }
            }
            let p: Vec3 = place_of(*q);
            for k in 0..3 {
                (least[k], most[k]) = (least[k].min(p[k]), most[k].max(p[k]));
            }
        }
        let axes = eigenvalues(spread).map(|v| 2.0 * (5.0 * v.max(0.0)).sqrt());
        Some(Body {
            volume_um3: volume,
            length_um: axes[0],
            breadth_um: axes[1],
            thickness_um: axes[2],
            extent_um: std::array::from_fn(|k| most[k] - least[k]),
        })
    }

    /// Lower and upper corners of a box, along the axes of the block, that holds a grain.
    pub fn bounds(&self, grain: u32) -> Option<(Vec3, Vec3)> {
        let (_, center, half, axes) = self.frame(grain)?;
        let reaches = self.reach_of(grain)?;
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for n in 0..12_000 {
            let s = spread(n);
            let q = apply(&axes, std::array::from_fn(|k| (2.0 * s[k] - 1.0) * half[k]));
            let p = std::array::from_fn(|k| q[k] + center[k]);
            if reaches(p) {
                low = std::array::from_fn(|k| low[k].min(p[k]));
                high = std::array::from_fn(|k| high[k].max(p[k]));
            }
        }
        let more = half.map(|v| v / 8.0);
        let wider = |v: Vec3, s: f64| std::array::from_fn(|k| v[k] + s * more[k]);
        (low[0] <= high[0]).then(|| (wider(low, -1.0), wider(high, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rock grown around leaves every grain of the slide where it was.
    #[test]
    fn the_slide_does_not_change() {
        for name in ["granite", "basalt", "mica_schist", "sand", "sandstone", "gabbro"] {
            let rock = Rock::builtin(name).unwrap();
            let block = Block::new(
                &rock,
                &Catalog::builtin().with(&rock.minerals).unwrap(),
                500.0,
                400.0,
                30.0,
                5,
            )
            .unwrap();
            for depth in [None, Some(200.0)] {
                let around = Around::new(&block, [500.0, 400.0], depth).unwrap();
                let mut rng = Rng::new(3);
                for _ in 0..4000 {
                    let p = [rng.range(0.0, 500.0), rng.range(0.0, 400.0), rng.range(0.0, 30.0)];
                    let owner = around.owner(p).unwrap();
                    assert_eq!(owner.grain, block.locate(p).grain, "{name} {depth:?} {p:?}");
                }
            }
        }
    }

    #[test]
    fn eigenvalues_of_a_turned_ellipsoid() {
        let turn = Rng::new(4).rotation();
        let turned: Mat3 = std::array::from_fn(|i| std::array::from_fn(|j| turn[j][i]));
        let m = mul(&turn, &mul(&[[2.0, 0.0, 0.0], [0.0, 9.0, 0.0], [0.0, 0.0, 5.0]], &turned));
        for (a, b) in eigenvalues(m).iter().zip([9.0, 5.0, 2.0]) {
            assert!((a - b).abs() < 1e-9);
        }
    }
}
