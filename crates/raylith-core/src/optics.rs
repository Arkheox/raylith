//! Refractive indices of a crystal and their section by the wave plane.

/// Values in the blue, green and red bands.
pub type Bands = [f64; 3];

/// Interpolates between band centres at 455, 545 and 610 nm.
pub fn band_mix(bands: Bands, wavelength_nm: f64) -> f64 {
    let [b, g, r] = bands;
    if wavelength_nm < 545.0 {
        b + (g - b) * ((wavelength_nm - 455.0) / 90.0).max(0.0)
    } else {
        g + (r - g) * ((wavelength_nm - 545.0) / 65.0).min(1.0)
    }
}

/// Principal indices over wavelength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dispersion {
    /// Same index at every wavelength (only the 589 nm value is known).
    Constant(f64),
    /// `n^2 = 1 + A + B L^2/(L^2 - C) + D L^2/(L^2 - E)`, with L in micrometres.
    Ghosh([f64; 5]),
    /// Index at 589.3 nm, and `B` of `n = n_589 + B (1/L^2 - 1/0.5893^2)`, with L in micrometres (Cauchy).
    Cauchy(f64, f64),
}

impl Dispersion {
    pub fn index(&self, wavelength_nm: f64) -> f64 {
        match *self {
            Self::Constant(n) => n,
            Self::Cauchy(n, b) => n + b * ((wavelength_nm * 1e-3).powi(-2) - 0.5893f64.powi(-2)),
            Self::Ghosh([a, b, c, d, e]) => {
                let l2 = (wavelength_nm * 1e-3).powi(2);
                (1.0 + a + b * l2 / (l2 - c) + d * l2 / (l2 - e)).sqrt()
            }
        }
    }
}

/// A transparent mineral: indices and absorption along its principal optical axes X, Y, Z.
/// Uniaxial minerals have their optic axis along Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transparent {
    pub indices: [Dispersion; 3],
    /// Intensity absorption coefficients per millimetre, for each axis in the blue, green and red
    /// bands (see [`band_mix`]). Zero when unknown.
    pub absorption_per_mm: [Bands; 3],
}

impl Transparent {
    pub fn principal_indices(&self, wavelength_nm: f64) -> [f64; 3] {
        self.indices.map(|d| d.index(wavelength_nm))
    }

    /// Largest minus smallest index, in yellow light.
    pub fn largest_birefringence(&self) -> f64 {
        let n = self.principal_indices(589.3);
        n.into_iter().fold(f64::MIN, f64::max) - n.into_iter().fold(f64::MAX, f64::min)
    }

    /// Whether one section is valid for the whole spectrum.
    pub fn is_dispersive(&self) -> bool {
        self.indices.iter().any(|d| !matches!(d, Dispersion::Constant(_)))
    }
}

/// Optic axes of a crystal, for one wavelength.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticAxes {
    /// Along X, Y and Z: none when isotropic, one when uniaxial, two when biaxial.
    pub axes: Vec<[f64; 3]>,
    /// Whether the acute angle opens around the slow direction.
    pub positive: bool,
    /// Acute angle between the two axes, 0 to 90.
    pub two_v_deg: f64,
}

impl OpticAxes {
    pub fn new(indices: [f64; 3]) -> Self {
        // For some minerals Z is not the slow direction.
        let square = indices.map(|n| n.powi(-2));
        let mut order = [0, 1, 2];
        order.sort_by(|&a, &b| square[a].total_cmp(&square[b]));
        let [slow, middle, fast] = order.map(|k| square[k]);
        // Half the angle between the axes, around the slow direction.
        let half = (fast - middle).max(0.0).sqrt().atan2((middle - slow).max(0.0).sqrt());
        let positive = half < std::f64::consts::FRAC_PI_4;
        let axis = |side: f64| {
            let mut v = [0.0; 3];
            v[order[0]] = half.cos();
            v[order[2]] = side * half.sin();
            v
        };
        const SAME: f64 = 1e-9;
        let axes = if fast - slow < SAME {
            Vec::new()
        } else if (fast - middle).min(middle - slow) < SAME {
            vec![axis(1.0)]
        } else {
            vec![axis(1.0), axis(-1.0)]
        };
        let two_v = 2.0 * half.to_degrees();
        let two_v_deg = match axes.len() {
            2 if positive => two_v,
            2 => 180.0 - two_v,
            _ => 0.0,
        };
        Self { axes, positive, two_v_deg }
    }
}

/// Beta index from alpha, gamma and the optic angle 2V measured around Z, in degrees.
pub fn beta_from_2v(alpha: f64, gamma: f64, two_v_z_deg: f64) -> f64 {
    let t = (two_v_z_deg.to_radians() / 2.0).tan().powi(2);
    ((alpha.powi(-2) + t * gamma.powi(-2)) / (1.0 + t)).powf(-0.5)
}

/// Rotation taking the principal optical axes X, Y, Z to the microscope frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orientation(pub [[f64; 3]; 3]);

impl Orientation {
    /// `Rz(phi1) * Rx(phi) * Rz(phi2)`, angles in degrees: the crystal is turned by phi2 about its
    /// own Z, tilted by phi, then turned by phi1 about the light path.
    pub fn from_euler_deg(phi1: f64, phi: f64, phi2: f64) -> Self {
        let (s1, c1) = phi1.to_radians().sin_cos();
        let (s, c) = phi.to_radians().sin_cos();
        let (s2, c2) = phi2.to_radians().sin_cos();
        Self([
            [c1 * c2 - s1 * c * s2, -c1 * s2 - s1 * c * c2, s1 * s],
            [s1 * c2 + c1 * c * s2, -s1 * s2 + c1 * c * c2, -c1 * s],
            [s * s2, s * c2, c],
        ])
    }

    /// From a quaternion `[w, x, y, z]`, of any length: it takes the crystal to the microscope.
    pub fn from_quaternion(q: [f64; 4]) -> Self {
        let length = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        let [w, x, y, z] = q.map(|v| v / length);
        Self([
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
            [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
            [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
        ])
    }

    /// The same turn as a quaternion `[w, x, y, z]` of length 1, with w zero or more.
    pub fn quaternion(&self) -> [f64; 4] {
        let m = &self.0;
        // The four squares, times 4: the largest one is safe to divide by.
        let squares = [
            1.0 + m[0][0] + m[1][1] + m[2][2],
            1.0 + m[0][0] - m[1][1] - m[2][2],
            1.0 - m[0][0] + m[1][1] - m[2][2],
            1.0 - m[0][0] - m[1][1] + m[2][2],
        ];
        let most = (0..4).fold(0, |a, b| if squares[b] > squares[a] { b } else { a });
        let (wx, wy, wz) = (m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]);
        let (xy, xz, yz) = (m[0][1] + m[1][0], m[0][2] + m[2][0], m[1][2] + m[2][1]);
        let own = squares[most];
        let q = [[own, wx, wy, wz], [wx, own, xy, xz], [wy, xy, own, yz], [wz, xz, yz, own]][most];
        let length = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        let sign = if q[0] < 0.0 { -1.0 } else { 1.0 };
        q.map(|v| sign * v / length)
    }

    /// Angles that [`Self::from_euler_deg`] takes back.
    pub fn euler_deg(&self) -> [f64; 3] {
        let m = &self.0;
        let tilt = m[2][2].clamp(-1.0, 1.0).acos();
        let (first, second) = if tilt.sin() < 1e-7 {
            (m[1][0].atan2(m[0][0]), 0.0)
        } else {
            (m[0][2].atan2(-m[1][2]), m[2][0].atan2(m[2][1]))
        };
        let turn = |angle: f64| angle.to_degrees().rem_euclid(360.0);
        [turn(first), tilt.to_degrees(), turn(second)]
    }

    /// In-plane part of `R diag(d) R^T`, as (xx, yy, xy).
    fn in_plane(&self, d: [f64; 3]) -> (f64, f64, f64) {
        let sum = |i: usize, j: usize| (0..3).map(|k| self.0[i][k] * d[k] * self.0[j][k]).sum();
        (sum(0, 0), sum(1, 1), sum(0, 1))
    }
}

/// The two waves that cross the crystal along z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub n_fast: f64,
    pub n_slow: f64,
    /// Angle from x to the slow vibration direction, radians.
    pub slow_angle: f64,
    pub absorption_fast_per_mm: Bands,
    pub absorption_slow_per_mm: Bands,
}

impl Section {
    pub fn new(mineral: &Transparent, orientation: &Orientation, wavelength_nm: f64) -> Self {
        // Waves along z see the in-plane 2x2 block of the impermeability tensor 1/n^2.
        // The small eigenvalue belongs to the slow wave.
        let n = mineral.principal_indices(wavelength_nm);
        let (xx, yy, xy) = orientation.in_plane(n.map(|n| n.powi(-2)));
        let mean = 0.5 * (xx + yy);
        let half = (0.25 * (xx - yy).powi(2) + xy * xy).sqrt();
        // atan2 gives twice the angle of the large eigenvalue; the slow one is at 90 degrees.
        let slow_angle = 0.5 * (2.0 * xy).atan2(xx - yy) + std::f64::consts::FRAC_PI_2;
        let along = |angle: f64| {
            let (s, c) = angle.sin_cos();
            // Squared direction cosines of the vibration on the principal axes.
            let share: [f64; 3] = std::array::from_fn(|k| {
                (orientation.0[0][k] * c + orientation.0[1][k] * s).powi(2)
            });
            std::array::from_fn(|band| {
                (0..3).map(|k| share[k] * mineral.absorption_per_mm[k][band]).sum()
            })
        };
        Self {
            n_fast: (mean + half).powf(-0.5),
            n_slow: (mean - half).powf(-0.5),
            slow_angle,
            absorption_fast_per_mm: along(slow_angle + std::f64::consts::FRAC_PI_2),
            absorption_slow_per_mm: along(slow_angle),
        }
    }

    pub fn birefringence(&self) -> f64 {
        self.n_slow - self.n_fast
    }
}
