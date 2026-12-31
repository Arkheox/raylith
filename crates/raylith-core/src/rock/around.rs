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
#[derive(Clone)]
pub(super) struct Grid {
    low: Vec3,
    step: Vec3,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    const SIDE: usize = 48;

    pub(super) fn new(low: Vec3, high: Vec3) -> Self {
        let step = std::array::from_fn(|k| (high[k] - low[k]) / Self::SIDE as f64);
        Self { low, step, cells: vec![Vec::new(); Self::SIDE.pow(3)] }
    }

    fn cell(&self, p: Vec3) -> [usize; 3] {
        std::array::from_fn(|k| {
            (((p[k] - self.low[k]) / self.step[k]).max(0.0) as usize).min(Self::SIDE - 1)
        })
    }

    pub(super) fn insert(&mut self, id: u32, center: Vec3, radius: f64) {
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

    /// Lists of the crystals that a box may hold, once each, first grown first.
    pub(super) fn within(&self, low: Vec3, high: Vec3) -> Vec<u32> {
        let (first, last) = (self.cell(low), self.cell(high));
        let mut out = Vec::new();
        for k in first[2]..=last[2] {
            for j in first[1]..=last[1] {
                for i in first[0]..=last[0] {
                    out.extend_from_slice(&self.cells[(k * Self::SIDE + j) * Self::SIDE + i]);
                }
            }
        }
        if first != last {
            out.sort_unstable();
            out.dedup();
        }
        out
    }

    pub(super) fn at(&self, p: Vec3) -> &[u32] {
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
    /// The same as in the block, with the hard grains that grew around the slide.
    wrap: Option<Wrap>,
    /// Place of each grain of the block in `shapes`, or its cell in the matrix.
    place: Vec<Option<Place>>,
}

#[derive(Clone, Copy)]
enum Place {
    Shape(u32),
    Cell(u32),
}

/// Points thrown in the rock around the slide: they measure the volume that each phase takes, height by height, so
/// that the rock keeps its shares away from the slide.
struct Probes {
    grid: Grid,
    free: Vec<Vec<Vec3>>,
    low: f64,
    high: f64,
    layers: Vec<f64>,
}

impl Probes {
    const COUNT: usize = 160_000;
    const LAYERS: usize = 24;

    /// `region` without the heights already known.
    fn new(region: (Vec3, Vec3), known: [f64; 2], rng: &mut Rng) -> Self {
        let (low, high) = region;
        let mut out = Self {
            grid: Grid { low, step: [1.0; 3], cells: Vec::new() },
            free: vec![Vec::new(); Grid::SIDE.pow(3)],
            low: low[2],
            high: high[2],
            layers: vec![0.0; Self::LAYERS],
        };
        out.grid.step = std::array::from_fn(|k| (high[k] - low[k]).max(1e-9) / Grid::SIDE as f64);
        for _ in 0..Self::COUNT {
            let p: Vec3 = std::array::from_fn(|k| rng.range(low[k], high[k]));
            if p[2] < known[0] || p[2] > known[1] {
                let layer = out.layer(p[2]);
                out.layers[layer] += 1.0;
                let [i, j, k] = out.grid.cell(p);
                out.free[(k * Grid::SIDE + j) * Grid::SIDE + i].push(p);
            }
        }
        out
    }

    fn layer(&self, z: f64) -> usize {
        let at = (z - self.low) / (self.high - self.low).max(1e-9) * Self::LAYERS as f64;
        (at.max(0.0) as usize).min(Self::LAYERS - 1)
    }

    /// Free points that a shape holds: in each layer, and their places.
    fn held(
        &self,
        center: Vec3,
        radius: f64,
        holds: impl Fn(Vec3) -> bool,
    ) -> (Vec<f64>, Vec<(usize, usize)>) {
        let (mut layers, mut found) = (vec![0.0; Self::LAYERS], Vec::new());
        let first = self.grid.cell(center.map(|v| v - radius));
        let last = self.grid.cell(center.map(|v| v + radius));
        for k in first[2]..=last[2] {
            for j in first[1]..=last[1] {
                for i in first[0]..=last[0] {
                    let cell = (k * Grid::SIDE + j) * Grid::SIDE + i;
                    for (n, &p) in self.free[cell].iter().enumerate() {
                        if holds(p) {
                            layers[self.layer(p[2])] += 1.0;
                            found.push((cell, n));
                        }
                    }
                }
            }
        }
        (layers, found)
    }

    /// Moves the points with the rock, see [`Around::before`].
    fn flow(&mut self, around: &Around) {
        let points: Vec<Vec3> = self.free.iter_mut().flat_map(std::mem::take).collect();
        for p in points {
            let p = around.before(p);
            let [i, j, k] = self.grid.cell(p);
            self.free[(k * Grid::SIDE + j) * Grid::SIDE + i].push(p);
        }
    }

    /// Takes the points given by [`Self::held`].
    fn take(&mut self, found: &[(usize, usize)]) {
        for &(cell, n) in found.iter().rev() {
            self.free[cell].swap_remove(n);
        }
    }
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
    /// `size` is that of the block along x and y. Without `heights`, the rock grows as far as it is
    /// needed to know the grains of the slide entirely; otherwise only above and below, to fill a
    /// box between two heights.
    pub fn new(
        block: &'a Block,
        size: [f64; 2],
        heights: Option<[f64; 2]>,
    ) -> Result<Self, RockError> {
        if block.oblique.is_some() {
            return Err(RockError::Recipe(
                "this slide was cut across another one: ask that one for the rock around".into(),
            ));
        }
        let materials = &block.materials;
        let slide = ([0.0, 0.0, block.known[0]], [size[0], size[1], block.known[1]]);
        // Rounded grains share their contacts, so that they grow together.
        let is_round = |m: usize| materials[m].phase.habit == Habit::Rounded;
        let packed = |m: usize| {
            let placement = &materials[m].phase.placement;
            is_round(m) && !placement.loose && !placement.wrapped
        };
        let first_round = (0..materials.len()).find(|&m| packed(m));
        let own_group = |m: usize| if packed(m) { first_round.unwrap_or(m) } else { m };
        // The hard grains come before all others.
        let group_of = |m: usize| if block.is_hard(m) { 0 } else { 1 + own_group(m) };
        let mut known: Vec<Vec<Placed>> = vec![Vec::new(); materials.len()];
        for shape in block.shapes.iter() {
            let m = block.grains[shape.grain as usize].material;
            let group = group_of(m);
            let center = block.grains[shape.grain as usize].center;
            if heights.is_some() && materials[m].phase.placement.loose {
                // Loose grains keep clear of each other in the slide only: those that stay above or below it were
                // thrown one through the other. The rock grows others.
                let grain = &block.grains[shape.grain as usize];
                let mut own = Rng::new(hash(grain.seed ^ 0x100));
                let seen = (0..2000).any(|_| {
                    let (s, c) = own.range(0.0, std::f64::consts::TAU).sin_cos();
                    let r = shape.radius * own.uniform().sqrt();
                    let z = own.range(slide.0[2], slide.1[2]);
                    let p = [center[0] + r * c, center[1] + r * s, z];
                    block.inside(grain, shape.radius, p, &Cell::new(None)).is_some()
                });
                // One that only grazes the slide shows on a face of it.
                let grazes = || {
                    const STEP: f64 = 2.0;
                    let steps = |k: usize| {
                        let low = (center[k] - shape.radius).max(slide.0[k]);
                        let high = (center[k] + shape.radius).min(slide.1[k]);
                        (low, ((high - low) / STEP).ceil().max(0.0) as usize)
                    };
                    let ((x, columns), (y, rows)) = (steps(0), steps(1));
                    (0..rows * columns).into_par_iter().any(|at| {
                        let p = [
                            x + STEP * ((at % columns) as f64 + 0.5),
                            y + STEP * ((at / columns) as f64 + 0.5),
                        ];
                        let far = (p[0] - center[0]).hypot(p[1] - center[1]) > shape.radius;
                        !far && [slide.0[2], slide.1[2]].into_iter().any(|z| {
                            let own = Cell::new(None);
                            block.inside(grain, shape.radius, [p[0], p[1], z], &own).is_some()
                        })
                    })
                };
                if !seen && !grazes() {
                    continue;
                }
            }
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
        let region = |more: f64| match heights {
            None => (slide.0.map(|v| v - more), slide.1.map(|v| v + more)),
            Some([bottom, top]) => {
                let (mut low, mut high) = slide;
                (low[2], high[2]) = (low[2].min(bottom), high[2].max(top));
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
            wrap: block.wrap.clone(),
            place: Vec::new(),
        };
        for id in 0..out.shapes.len() as u32 {
            out.list(id);
        }
        let most = (block.set.solid.crystals as f64).max(block.shapes.len() as f64 * 2.0);
        let mut rng = Rng::new(hash(block.seed ^ 0x3D));
        let mut probes = heights
            .map(|_| Probes::new(region(0.0), block.known, &mut Rng::new(hash(block.seed ^ 0x3E))));
        let mut order: Vec<usize> = (0..block.own).collect();
        order.sort_by_key(|&m| !block.is_hard(m));
        let mut flowed = block.wrap.is_none();
        for m in order {
            if !flowed && !block.is_hard(m) {
                flowed = true;
                out.flow();
                if let Some(probes) = &mut probes {
                    probes.flow(&out);
                }
            }
            // Loose grains do not cut each other: alone, each is known already. Veins
            // are rare.
            let placement = &materials[m].phase.placement;
            if materials[m].phase.habit == Habit::Mosaic {
                continue;
            }
            if heights.is_none() && (placement.loose || placement.vein) {
                continue;
            }
            let mut region = region(reach[m]);
            // Small crystals are countless around large ones. Far from the slide, a grain keeps the
            // little room that they would take.
            while heights.is_none() && out.wanted(&known[m], slide, region) > most {
                let closer = |v: f64, edge: f64| edge + 0.9 * (v - edge);
                region.0 = std::array::from_fn(|k| closer(region.0[k], slide.0[k]));
                region.1 = std::array::from_fn(|k| closer(region.1[k], slide.1[k]));
            }
            out.grow(m, group_of(m), &known[m], slide, region, probes.as_mut(), &mut rng)?;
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

    /// The hard grains that grew around the slide bend the rock too, but change nothing in the slide.
    fn flow(&mut self) {
        let Some(mut wrap) = self.wrap.take() else { return };
        for grain in &self.extra {
            let axes = self.block.half_axes(grain);
            wrap.add(grain.center, &grain.outline_rotation(), axes, Some(self.block.known));
        }
        self.wrap = Some(wrap);
    }

    /// Where a point of the rock was before it flowed around its hard grains.
    fn before(&self, p: Vec3) -> Vec3 {
        self.wrap.as_ref().map_or(p, |w| {
            let [x, y] = w.undo([p[0], p[1]], self.level(p));
            [x, y, p[2]]
        })
    }

    fn is_hard(&self, id: u32) -> bool {
        self.wrap.is_some()
            && self.block.is_hard(self.grain(self.shapes[id as usize].grain).material)
    }

    /// The point where a grain of the block is drawn, for a point of the rock: None in a hard grain, when it is
    /// not one.
    pub(crate) fn drawn(&self, grain: &Grain, p: Vec3) -> Option<Vec3> {
        if self.wrap.is_none() || self.block.is_hard(grain.material) {
            return Some(p);
        }
        let hard =
            self.grid.at(p).iter().any(|&id| self.is_hard(id) && self.holds(id, p).is_some());
        (!hard).then(|| self.before(p))
    }

    /// Largest distance between a point of the rock and where it was before it flowed.
    pub(crate) fn longest_shift(&self) -> f64 {
        let hard = (0..self.shapes.len() as u32).filter(|&id| self.is_hard(id));
        hard.map(|id| self.shapes[id as usize].radius).fold(0.0, f64::max)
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
    #[allow(clippy::too_many_arguments)]
    fn grow(
        &mut self,
        m: usize,
        group: usize,
        known: &[Placed],
        slide: (Vec3, Vec3),
        region: (Vec3, Vec3),
        probes: Option<&mut Probes>,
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
        // Crystals that gather do so around the slide as in it. Those that would reach the slide are drawn again:
        // the others would thin out around it.
        let gathers = |id: usize| {
            let m = self.grain(self.shapes[id].grain).material;
            block.materials[m].phase.placement.clustering > 0.0
        };
        let clustering = phase.placement.clustering;
        let mut hosts: Vec<usize> = match clustering > 0.0 {
            true => (0..self.shapes.len()).filter(|&id| gathers(id)).collect(),
            false => Vec::new(),
        };
        // What the phase still has to take in each layer of the rock.
        let mut lacks: Vec<f64> = Vec::new();
        let mut probes = probes.filter(|_| !phase.placement.vein);
        if let Some(probes) = &mut probes {
            lacks = probes.layers.iter().map(|n| phase.fraction * n).collect();
            for s in known {
                let grain = &block.grains[s.grain as usize];
                let (held, found) = probes.held(s.center, s.radius, |p| {
                    let d = sub(p, s.center);
                    dot(d, d) <= s.radius * s.radius && self.margin(grain, s.radius, p).is_some()
                });
                probes.take(&found);
                lacks.iter_mut().zip(held).for_each(|(l, h)| *l -= h);
            }
        }
        // Rare phases hold too few points to be measured: their crystals are counted.
        let measured = lacks.iter().map(|l| l.max(0.0)).sum::<f64>() > 200.0;
        let most = if measured { 4.0 * wanted + 1000.0 } else { wanted + rng.uniform() };
        let mut misses = 0;
        for _ in 0..most as usize {
            if measured && (misses > 40 || lacks.iter().sum::<f64>() <= 0.0) {
                break;
            }
            misses += 1;
            let pick = rng.uniform() * total;
            let t = classes[classes.partition_point(|c| c.0 < pick).min(CLASSES - 1)].1;
            let size = size(t + 2.0 * limit * (rng.uniform() - 0.5) / CLASSES as f64);
            let radius = material.radius(size);
            // As in the slide, no crystal starts inside another.
            for _ in 0..50 {
                let mut center: Vec3 =
                    std::array::from_fn(|k| rng.range(region.0[k] - radius, region.1[k] + radius));
                if !hosts.is_empty() && rng.uniform() < clustering {
                    let host = &self.shapes[hosts[rng.next_u64() as usize % hosts.len()]];
                    let [near, far] = block.set.cluster.gap;
                    let gap = rng.range(near, far) * (host.radius + radius);
                    let way = rng.rotation()[0];
                    center = std::array::from_fn(|k| host.center[k] + gap * way[k]);
                    if !within(center, region.0, region.1, radius) {
                        continue;
                    }
                }
                if within(center, slide.0, slide.1, radius) {
                    if measured {
                        continue;
                    }
                    break;
                }
                if self.grid.at(center).iter().any(|&id| {
                    !self.is_vein(id)
                        && self.is_hard(id) == block.is_hard(m)
                        && self.holds(id, center).is_some()
                }) {
                    continue;
                }
                if block.is_unwelcome(m, center, rng) {
                    continue;
                }
                let mut grain = material.grain(m, center, size, rng);
                if phase.placement.loose && self.touches(&grain, radius, rng) {
                    continue;
                }
                let covers = known.iter().any(|s| {
                    let d = sub(s.center, center);
                    dot(d, d) < radius * radius && self.margin(&grain, radius, s.center).is_some()
                });
                if covers {
                    continue;
                }
                if let Some(probes) = &mut probes {
                    let (held, found) = probes.held(center, radius, |p| {
                        let d = sub(p, center);
                        dot(d, d) <= radius * radius && self.margin(&grain, radius, p).is_some()
                    });
                    // Welcome where the phase is short, not where it has its share.
                    let gain: f64 = lacks.iter().zip(&held).map(|(l, h)| l * h).sum();
                    if measured
                        && (gain < 0.0 || lacks[probes.layer(center[2])] < 0.0 && gain == 0.0)
                    {
                        continue;
                    }
                    probes.take(&found);
                    lacks.iter_mut().zip(held).for_each(|(l, h)| *l -= h);
                }
                if let Some(inside) = &material.inside {
                    let mut own = Rng::new(hash(grain.seed ^ 0xF7A6));
                    let middle = [center[0], center[1]];
                    grain.piece = Some(Piece::draw(inside.side, center, middle, radius, &mut own));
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
                if clustering > 0.0 {
                    hosts.push(id as usize);
                }
                self.list(id);
                misses = 0;
                break;
            }
        }
        Ok(())
    }

    /// Same as [`Block::touches`], all around the grain.
    fn touches(&self, grain: &Grain, radius: f64, rng: &mut Rng) -> bool {
        let clearance = self.block.set.shape.clearance;
        (0..240).any(|_| {
            let way = rng.rotation()[0];
            let r = radius * rng.uniform().cbrt();
            let at = |r: f64| std::array::from_fn(|k| grain.center[k] + r * way[k]);
            let held = |p: Vec3| self.grid.at(p).iter().any(|&id| self.holds(id, p).is_some());
            self.margin(grain, radius, at(r)).is_some()
                && (held(at(r)) || held(at(r * (1.0 + clearance))))
        })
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

    /// The same rock, ready to be cut at these heights: every slide holds the same grains, under the same numbers.
    /// Slides are then chosen by [`Block::lower`].
    pub fn stack(&self, bottoms: &[f64], heights: [f64; 2]) -> Result<Block, RockError> {
        let block = self.block;
        // The owner of a point is less than two cubes away: the others need no crystal.
        let far = 3.0 * block.cube + 4.0 * block.suture + block.lining_um;
        let mut out = self.filled(heights, |seed| {
            let used = |z: &f64| seed[2] > z - far && seed[2] < z + block.thickness_um + far;
            bottoms.iter().any(used)
        })?;
        for m in 0..block.own {
            if let Some(inside) = &block.materials[m].inside {
                let around = Around::new(inside, [inside.side; 2], Some(heights))?;
                out.materials[m].inside = Some(Box::new(around.stack(bottoms, heights)?));
            }
        }
        Ok(out)
    }

    /// The block with all that grew around it. `used`: which seeds of the matrix need a crystal, by their place in
    /// the frame where flattened grains are round.
    pub(super) fn filled(
        &self,
        heights: [f64; 2],
        used: impl Fn(Vec3) -> bool,
    ) -> Result<Block, RockError> {
        let block = self.block;
        let mut out = block.clone();
        out.wrap.clone_from(&self.wrap);
        out.known = heights;
        out.materials.truncate(block.own);
        let grains = Arc::make_mut(&mut out.grains);
        grains.extend(self.extra.iter().cloned());
        let shapes = self.shapes.iter().map(|s| Shape {
            grain: s.grain,
            radius: s.radius,
            center: s.center,
        });
        out.shapes = Arc::new(shapes.collect());
        out.along =
            std::array::from_fn(|k| self.cubes.first[k]..self.cubes.first[k] + self.cubes.count[k]);
        let first = block.grains.len() + self.extra.len();
        let mut spare = first as u32;
        let mut cells = Vec::with_capacity(self.cubes.seeds.len());
        for (at, &(seed, weight, known)) in self.cubes.seeds.iter().enumerate() {
            let grain = if let Some(cell) = block.cells.get(known as usize) {
                cell.grain
            } else if used(seed) {
                let m = self.filling(at).ok_or_else(|| RockError::Recipe("no matrix".into()))?;
                let mut center = seed;
                center[1] /= block.flattening;
                let mut rng = Rng::new(hash_cell([at as i64, 1, 0], block.seed ^ 0x3D3D));
                grains.push(block.materials[m].grain(m, center, block.cube, &mut rng));
                spare += 1;
                spare - 1
            } else {
                u32::MAX
            };
            cells.push(Seed { seed, weight, grain });
        }
        out.cells = Arc::new(cells);
        Ok(out)
    }

    /// The block of the slide that this rock grew around.
    pub(super) fn first(&self) -> &Block {
        self.block
    }

    /// Grain that holds a point, None in a cell that misses the slide.
    pub(crate) fn grain_of(&self, owner: Owner) -> Option<&Grain> {
        let own = self.block.grains.len();
        let id = owner.grain as usize;
        self.block.grains.get(id).or_else(|| self.extra.get(id - own))
    }

    /// Numbers of the grains stay below this one.
    pub(crate) fn count(&self) -> u32 {
        (self.block.grains.len() + self.extra.len() + self.cubes.seeds.len()) as u32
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
        let [bottom, top] = self.block.slide();
        self.block.level_um + (p[2] - top).max(0.0) + (p[2] - bottom).min(0.0)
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
        self.block.materials[m].phase.habit == Habit::Rounded && !self.is_hard(id)
    }

    /// Same rule as [`Block::crystal_among`]: the first wins, but rounded grains flatten each other.
    /// `from`: see [`Self::before`].
    fn crystal(&self, p: Vec3, from: Vec3) -> Option<u32> {
        if self.wrap.is_some() {
            let hard = |id: &&u32| self.is_hard(**id) && self.holds(**id, p).is_some();
            if let Some(&id) = self.grid.at(p).iter().find(hard) {
                return Some(id);
            }
        }
        let p = from;
        let found = self.grid.at(p).iter().filter(|&&id| !self.is_hard(id));
        let mut found = found.filter_map(|&id| Some((id, self.holds(id, p)?)));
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
        let from = self.before(p);
        let crystal = self.crystal(p, from);
        let p = if crystal.is_some_and(|id| self.is_hard(id)) { p } else { from };
        let place = match crystal {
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
        let material = self.filling(at)?;
        Some(Owner { grain: (self.block.grains.len() + self.extra.len() + at) as u32, material })
    }

    /// A cell that misses the slide takes a mineral of the matrix at random.
    fn filling(&self, at: usize) -> Option<usize> {
        let mut place = self.cubes.seeds[at].0;
        place[1] /= self.block.flattening;
        let materials = self.block.materials.iter().take(self.block.own).enumerate();
        let mosaic = materials.filter(|(_, m)| m.phase.habit == Habit::Mosaic);
        let phases: Vec<(usize, f64)> =
            mosaic.map(|(k, m)| (k, m.phase.fraction * self.block.at_home(k, place))).collect();
        let total: f64 = phases.iter().map(|p| p.1).sum();
        let mut pick = unit(hash_cell([at as i64, 0, 0], self.block.seed ^ 0x3D3D)) * total;
        let chosen = phases.iter().find(|p| {
            pick -= p.1;
            pick < 0.0
        });
        Some(chosen.or(phases.last())?.0)
    }

    /// Crystals that grew before a grain, or into it, close enough to cut it.
    fn rivals(&self, place: Place, center: Vec3, radius: f64) -> Vec<u32> {
        let mut out = self.grid.within(center.map(|v| v - radius), center.map(|v| v + radius));
        out.retain(|&id| {
            let shape = &self.shapes[id as usize];
            let d = sub(shape.center, center);
            let earlier = match place {
                Place::Shape(own) => {
                    id < own || (id > own && self.is_round(own) && self.is_round(id))
                }
                Place::Cell(_) => true,
            };
            let own_hard = matches!(place, Place::Shape(own) if self.is_hard(own));
            earlier && own_hard == self.is_hard(id) && dot(d, d) < (shape.radius + radius).powi(2)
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
    /// is found. `kept` gives the place of a point in the section, None where something cut the rock there.
    pub fn body(&self, grain: u32, kept: impl Fn(Vec3) -> Option<Vec3>) -> Option<Body> {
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
                    self.reaches(place, rivals, p) && !self.gives_way(place, p) && kept(p).is_some()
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
            let p = kept(place_of(*q)).expect("found there");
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

    /// Lower and upper corners of a box, along the axes of the section, that holds a grain. `kept` as in
    /// [`Self::body`].
    pub fn bounds(&self, grain: u32, kept: impl Fn(Vec3) -> Option<Vec3>) -> Option<(Vec3, Vec3)> {
        let (_, center, half, axes) = self.frame(grain)?;
        let reaches = self.reach_of(grain)?;
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for n in 0..12_000 {
            let s = spread(n);
            let q = apply(&axes, std::array::from_fn(|k| (2.0 * s[k] - 1.0) * half[k]));
            let p = std::array::from_fn(|k| q[k] + center[k]);
            if let Some(p) = Some(p).filter(|&p| reaches(p)).and_then(&kept) {
                low = std::array::from_fn(|k| low[k].min(p[k]));
                high = std::array::from_fn(|k| high[k].max(p[k]));
            }
        }
        let more = half.map(|v| v / 8.0);
        let wider = |v: Vec3, s: f64| std::array::from_fn(|k| v[k] + s * more[k]);
        (low[0] <= high[0]).then(|| (wider(low, -1.0), wider(high, 1.0)))
    }
}

impl Block {
    /// Moves the slide of a [`Around::stack`] to another height.
    pub fn lower(&mut self, bottom_um: f64) -> Result<(), RockError> {
        let half = 0.5 * self.thickness_um;
        // Outlines go on from those of the first slide, see [`Around::level`].
        self.level_um = match bottom_um {
            z if z > 0.0 => z,
            z if z < 0.0 => z + self.thickness_um,
            _ => half,
        };
        self.base_um = bottom_um;
        let [bottom, top] = self.slide();
        let count = self.buckets.columns * self.buckets.rows;
        let mut shapes_in = vec![Vec::new(); count];
        self.zircons_in = vec![Vec::new(); count];
        for (id, shape) in self.shapes.iter().enumerate() {
            let grain = &self.grains[shape.grain as usize];
            let c = grain.center;
            if c[2] + shape.radius < bottom || c[2] - shape.radius > top {
                continue;
            }
            let zircon = self.materials[grain.material].crystal.radioactive;
            let halo = if zircon { self.set.halo.radius_um } else { 0.0 };
            for b in self.buckets.covering(c[0], c[1], shape.radius + halo) {
                shapes_in[b].push(id as u32);
                if zircon {
                    self.zircons_in[b].push(id as u32);
                }
            }
        }
        shapes_in.par_iter_mut().enumerate().for_each(|(b, ids)| {
            ids.retain(|&id| {
                let grain = self.shapes[id as usize].grain;
                !self.misses(&self.grains[grain as usize], b)
            });
        });
        self.shapes_in = shapes_in;
        self.list_cells(self.gap.is_some());
        for material in &mut self.materials[..self.own] {
            if let Some(inside) = &mut material.inside {
                inside.lower(bottom_um)?;
            }
        }
        self.number_pieces()
    }

    /// Keeps what another slide of the same rock found, so that its grains have the same numbers.
    pub fn learn(&mut self, other: &Self) {
        self.grains.clone_from(&other.grains);
        self.adopted.clone_from(&other.adopted);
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
            for depth in [None, Some([-85.0, 115.0])] {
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

    /// Some loose grains only graze the slide: they are in it all the same.
    #[test]
    fn grains_that_graze_the_slide_are_kept() {
        let rock = Rock::builtin("sand").unwrap();
        let catalog = Catalog::builtin().with(&rock.minerals).unwrap();
        for seed in 0..12 {
            let block = Block::new(&rock, &catalog, 500.0, 400.0, 30.0, seed).unwrap();
            let around = Around::new(&block, [500.0, 400.0], Some([-85.0, 115.0])).unwrap();
            let mut rng = Rng::new(3);
            for _ in 0..4000 {
                let p = [rng.range(0.0, 500.0), rng.range(0.0, 400.0), rng.range(0.0, 30.0)];
                assert_eq!(around.owner(p).unwrap().grain, block.locate(p).grain, "{seed} {p:?}");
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
