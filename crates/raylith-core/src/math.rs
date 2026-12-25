//! Vectors, rotations, deterministic random numbers and noise.

pub type Vec3 = [f64; 3];
/// Row-major 3x3 matrix.
pub type Mat3 = [[f64; 3]; 3];

pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn normalize(a: Vec3) -> Vec3 {
    let n = dot(a, a).sqrt();
    a.map(|v| v / n)
}

pub fn mul(a: &Mat3, b: &Mat3) -> Mat3 {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j])
    })
}

pub fn apply(m: &Mat3, v: Vec3) -> Vec3 {
    m.map(|row| dot(row, v))
}

/// `transpose(m) * v`: from the microscope frame back to the crystal frame.
pub fn apply_inverse(m: &Mat3, v: Vec3) -> Vec3 {
    std::array::from_fn(|j| m[0][j] * v[0] + m[1][j] * v[1] + m[2][j] * v[2])
}

pub fn from_columns(x: Vec3, y: Vec3, z: Vec3) -> Mat3 {
    std::array::from_fn(|i| [x[i], y[i], z[i]])
}

/// Rotation by `angle` radians about a unit axis.
pub fn rotation(axis: Vec3, angle: f64) -> Mat3 {
    let (s, c) = angle.sin_cos();
    let [x, y, z] = axis;
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

pub fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// SplitMix64 finalizer.
pub fn hash(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

pub fn hash_cell(cell: [i64; 3], seed: u64) -> u64 {
    let x = (cell[0] as u64).wrapping_mul(0x8DA6_B343_0000_0001)
        ^ (cell[1] as u64).wrapping_mul(0xD816_3841_0000_0003).rotate_left(21)
        ^ (cell[2] as u64).wrapping_mul(0xCB1A_B31F_0000_0005).rotate_left(42);
    hash(x ^ seed)
}

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(hash(seed))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        hash(self.0)
    }
    pub fn uniform(&mut self) -> f64 {
        unit(self.next_u64())
    }
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.uniform()
    }
    pub fn normal(&mut self) -> f64 {
        let r = (-2.0 * (1.0 - self.uniform()).ln()).sqrt();
        r * (std::f64::consts::TAU * self.uniform()).cos()
    }
    pub fn direction(&mut self) -> Vec3 {
        let z = self.range(-1.0, 1.0);
        let (s, c) = self.range(0.0, std::f64::consts::TAU).sin_cos();
        let r = (1.0 - z * z).sqrt();
        [r * c, r * s, z]
    }
    /// Uniform random rotation (Shoemake).
    pub fn rotation(&mut self) -> Mat3 {
        let u = self.uniform();
        let (s1, c1) = self.range(0.0, std::f64::consts::TAU).sin_cos();
        let (s2, c2) = self.range(0.0, std::f64::consts::TAU).sin_cos();
        let (a, b) = ((1.0 - u).sqrt(), u.sqrt());
        let (x, y, z, w) = (a * s1, a * c1, b * s2, b * c2);
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
        ]
    }
}

/// Integer part, rounded down. Much faster than `floor` on processors assumed to be old.
fn whole(v: f64) -> i64 {
    let i = v as i64;
    i - i64::from(v < i as f64)
}

/// Gradient noise, about -1..1, one feature per unit length.
pub fn noise(p: Vec3, seed: u64) -> f64 {
    let floor = p.map(whole);
    let f = std::array::from_fn::<f64, 3, _>(|k| p[k] - floor[k] as f64);
    let cell = floor.map(|v| v as u64);
    let fade = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    // The part of the hash that depends on each axis is shared by the eight corners.
    let kx = [cell[0], cell[0].wrapping_add(1)].map(|v| v.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let ky = [cell[1], cell[1].wrapping_add(1)].map(|v| v.wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    let kz = [cell[2], cell[2].wrapping_add(1)].map(|v| v.wrapping_mul(0x1656_67B1_9E37_79F9));
    let seed = seed.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    let corner = |i: usize, j: usize, k: usize| {
        let mut h = kx[i] ^ ky[j].rotate_left(23) ^ kz[k].rotate_left(47) ^ seed;
        h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        h ^= h >> 32;
        // One of the diagonal directions of a cube: smooth and quick to evaluate.
        let sign = |v: f64, bit: u64| f64::from_bits(v.to_bits() ^ ((h >> bit & 1) << 63));
        sign(f[0] - i as f64, 0) + sign(f[1] - j as f64, 1) + sign(f[2] - k as f64, 2)
    };
    let lerp = |a: f64, b: f64, t: f64| a + t * (b - a);
    let plane = |k| {
        lerp(
            lerp(corner(0, 0, k), corner(1, 0, k), fade[0]),
            lerp(corner(0, 1, k), corner(1, 1, k), fade[0]),
            fade[1],
        )
    };
    0.82 * lerp(plane(0), plane(1), fade[2])
}

/// Several [`noise`]s of the same point, each with its seed: they share all but the signs of the corners.
pub fn noises<const N: usize>(p: Vec3, seeds: [u64; N]) -> [f64; N] {
    let floor = p.map(whole);
    let f = std::array::from_fn::<f64, 3, _>(|k| p[k] - floor[k] as f64);
    let cell = floor.map(|v| v as u64);
    let fade = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let kx = [cell[0], cell[0].wrapping_add(1)].map(|v| v.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let ky = [cell[1], cell[1].wrapping_add(1)].map(|v| v.wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    let kz = [cell[2], cell[2].wrapping_add(1)].map(|v| v.wrapping_mul(0x1656_67B1_9E37_79F9));
    let seeds = seeds.map(|s| s.wrapping_mul(0xD6E8_FEB8_6659_FD93));
    let corner = |i: usize, j: usize, k: usize| -> [f64; N] {
        let shared = kx[i] ^ ky[j].rotate_left(23) ^ kz[k].rotate_left(47);
        let side = [f[0] - i as f64, f[1] - j as f64, f[2] - k as f64].map(f64::to_bits);
        seeds.map(|seed| {
            let h = shared ^ seed;
            let h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
            let h = h ^ (h >> 32);
            f64::from_bits(side[0] ^ (h << 63))
                + f64::from_bits(side[1] ^ (h >> 1 << 63))
                + f64::from_bits(side[2] ^ (h >> 2 << 63))
        })
    };
    let lerp = |a: [f64; N], b: [f64; N], t: f64| -> [f64; N] {
        std::array::from_fn(|c| a[c] + t * (b[c] - a[c]))
    };
    let plane = |k| {
        lerp(
            lerp(corner(0, 0, k), corner(1, 0, k), fade[0]),
            lerp(corner(0, 1, k), corner(1, 1, k), fade[0]),
            fade[1],
        )
    };
    lerp(plane(0), plane(1), fade[2]).map(|v| 0.82 * v)
}

/// Three [`fractal`]s of the same point, each with its seed.
pub fn three_fractals(p: Vec3, octaves: u32, seeds: [u64; 3]) -> Vec3 {
    let (mut sum, mut amplitude, mut scale) = ([0.0; 3], 1.0, 1.0);
    for o in 0..octaves {
        let more = noises(p.map(|v| v * scale), seeds.map(|s| s.wrapping_add(u64::from(o))));
        for (s, m) in sum.iter_mut().zip(more) {
            *s += amplitude * m;
        }
        amplitude *= 0.5;
        scale *= 2.0;
    }
    sum
}

/// Sum of `octaves` noises, each twice as fine and half as strong.
pub fn fractal(p: Vec3, octaves: u32, seed: u64) -> f64 {
    let (mut sum, mut amplitude, mut scale) = (0.0, 1.0, 1.0);
    for o in 0..octaves {
        sum += amplitude * noise(p.map(|v| v * scale), seed.wrapping_add(u64::from(o)));
        amplitude *= 0.5;
        scale *= 2.0;
    }
    sum
}

/// Edges of a random cell network: (signed distance to the nearest edge, unit normal of that edge,
/// hash naming the edge). One cell per unit cube.
pub fn nearest_edge(p: Vec3, seed: u64) -> (f64, Vec3, u64) {
    let (distance, normal, edge, _) = nearest_cell(p, seed);
    (distance, normal, edge)
}

/// Same as [`nearest_edge`], followed by a hash naming the cell.
pub fn nearest_cell(p: Vec3, seed: u64) -> (f64, Vec3, u64, u64) {
    let cell = p.map(whole);
    let mut near = [(f64::MAX, [0.0; 3], 0u64); 2];
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let c = [cell[0] + i, cell[1] + j, cell[2] + k];
                let h = hash_cell(c, seed);
                // 21 bits of the hash place the point along each axis.
                let place = |shift: u32| (h >> shift & 0x1F_FFFF) as f64 / 2_097_152.0;
                let q = [c[0] as f64 + place(0), c[1] as f64 + place(21), c[2] as f64 + place(42)];
                let d = sub(p, q);
                let d2 = dot(d, d);
                if d2 < near[0].0 {
                    near[1] = near[0];
                    near[0] = (d2, q, h);
                } else if d2 < near[1].0 {
                    near[1] = (d2, q, h);
                }
            }
        }
    }
    let gap = sub(near[0].1, near[1].1);
    let length = dot(gap, gap).sqrt().max(1e-9);
    // Distance to the plane halfway between the two nearest points.
    let distance = (near[1].0 - near[0].0) / (2.0 * length);
    (distance, gap.map(|v| v / length), hash(near[0].2 ^ near[1].2), hash(near[0].2))
}
