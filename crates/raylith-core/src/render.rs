//! From a cut section to the image seen in the eyepiece.

use rayon::prelude::*;

use crate::color::{encode_srgb, wavelengths, Colorimeter, Illuminant};
use crate::crystal::Crystal;
use crate::math::{apply, apply_inverse, fractal, hash, hash_cell, noise, smoothstep, unit, Rng};
use crate::optics::{band_mix, Transparent};
use crate::progress::Step;
use crate::rock::{Grain, AIR, PORE};
use crate::section::{Layer, ThinSection};
use crate::settings::Settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Plane-polarized light.
    Ppl,
    /// Crossed polars.
    Xpl,
    /// Reflected light on the polished surface.
    Rl,
}

/// What a real microscope and its camera add to the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Blur of the objective, standard deviation.
    pub blur_um: f64,
    /// Sensor noise, relative to full scale.
    pub noise: f64,
    /// Darkening of the corners.
    pub vignetting: f64,
    /// Colour of an empty field: lamp and white balance.
    pub tint: [f64; 3],
    /// Exponent of the tone curve: above 1, shadows deepen.
    pub contrast: f64,
    /// Numerical aperture of the objective, as engraved on it: sets the finest detail, the blur of what is out of focus and
    /// the light lost on steep edges. Without it, `blur_um` and the settings of `focus` stand for the lens.
    pub aperture: Option<f64>,
    /// Numerical aperture of the light that the condenser sends, set by its diaphragm. `None` fills the objective.
    pub condenser: Option<f64>,
    /// Aperture of the light for which the exposure was set. `None` sets it again for every lens, as automatic cameras do.
    pub exposed_for: Option<f64>,
    pub seed: u64,
}

impl Camera {
    /// Standard deviation of the whole blur, in micrometres, for light of a wavelength and a distance to exact focus.
    pub fn whole_blur_um(&self, mode: Mode, wavelength_nm: f64, defocus_um: f64) -> f64 {
        let Some(aperture) = self.aperture else { return self.blur_um };
        let cone = self.cone(mode).unwrap_or(aperture);
        // Two points are told apart when they are wavelength / (aperture + cone) from each other (Abbe).
        let mean = 0.5 * (aperture + cone);
        // Gaussian closest to the Airy disc: Zhang, Zerubia and Olivo-Marin, Applied Optics 46, 1819 (2007).
        let airy = std::f64::consts::SQRT_2 * wavelength_nm * 1e-3 / (std::f64::consts::TAU * mean);
        // Out of focus, a point becomes a disc as wide as the cone of light; half its radius is its spread along an axis.
        let disc = 0.5 * defocus_um.abs() * cone / (1.0 - cone * cone).sqrt();
        (self.blur_um.powi(2) + airy * airy + disc * disc).sqrt()
    }

    /// Aperture of the light that makes the image: that of the condenser, no more than the objective takes in. In
    /// reflected light, the objective is its own condenser.
    fn cone(&self, mode: Mode) -> Option<f64> {
        let aperture = self.aperture?;
        Some(match self.condenser {
            Some(condenser) if mode != Mode::Rl => condenser.min(aperture),
            _ => aperture,
        })
    }

    /// Light on a sensor cell, linear: tint, dark corners and noise. `away`: squared distance to the centre of the image, over
    /// half its width.
    fn expose(&self, set: &Settings, light: [f64; 3], away: f64, rng: &mut Rng) -> [f64; 3] {
        let shade = 1.0 - self.vignetting * 0.5 * away;
        std::array::from_fn(|k| {
            let v = light[k] * self.tint[k];
            // Shot noise grows with light; read noise does not.
            let sigma = self.noise * (set.sensor.read_noise + v.clamp(0.0, 1.0)).sqrt();
            v * shade + sigma * rng.normal()
        })
    }

    /// The brightest tones approach white without reaching it at once.
    fn tone(&self, set: &Settings, rgb: [f64; 3]) -> [f64; 3] {
        rgb.map(|v| shoulder(v.max(0.0).powf(self.contrast), set.sensor.knee))
    }

    /// Light on the sensor over what the exposure expects, at the same magnification: it grows as the square of the aperture.
    pub fn light(&self, mode: Mode) -> f64 {
        match (self.cone(mode), self.exposed_for) {
            (Some(cone), Some(usual)) => (cone / usual).powi(2),
            _ => 1.0,
        }
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            blur_um: 0.7,
            noise: 0.006,
            vignetting: 0.12,
            tint: [1.0, 0.985, 0.95],
            contrast: 1.0,
            aperture: None,
            condenser: None,
            exposed_for: None,
            seed: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub mode: Mode,
    pub stage_deg: f64,
    /// Offset of the analyzer from the crossed position.
    pub analyzer_offset_deg: f64,
    /// Retardation of an accessory plate at 45 degrees, at the left and at the right of the image: a wedge
    /// when they differ.
    pub plate_nm: Option<[f64; 2]>,
    /// Brightness multiplier. `None` takes a usual setting for the mode.
    pub exposure: Option<f64>,
    /// Distance to exact focus: makes relief and Becke lines visible.
    pub defocus_um: f64,
    /// `None` gives the ideal optical image.
    pub camera: Option<Camera>,
}

impl View {
    pub fn new(mode: Mode, stage_deg: f64) -> Self {
        Self {
            mode,
            stage_deg,
            analyzer_offset_deg: 0.0,
            plate_nm: None,
            exposure: None,
            defocus_um: 5.5,
            camera: Some(Camera::default()),
        }
    }
}

/// `N` bands, each made of neighbouring wavelengths of the CIE tables.
struct Spectrum<const N: usize> {
    weights: [[f32; 3]; N],
    /// 2 pi / wavelength, per micrometre of path difference.
    wave: [f32; N],
    lambda: [f64; N],
}

impl<const N: usize> Spectrum<N> {
    const MERGE: usize = crate::cie::COUNT / N;

    fn new(light: Illuminant) -> Self {
        let colorimeter = Colorimeter::new(light);
        let lambdas: Vec<f64> = wavelengths().collect();
        let lambda: [f64; N] = std::array::from_fn(|b| lambdas[b * Self::MERGE + Self::MERGE / 2]);
        Self {
            weights: std::array::from_fn(|b| {
                std::array::from_fn(|c| {
                    (0..Self::MERGE)
                        .map(|k| colorimeter.weights()[b * Self::MERGE + k][c] as f32)
                        .sum()
                })
            }),
            wave: lambda.map(|l| (std::f64::consts::TAU / (l * 1e-3)) as f32),
            lambda,
        }
    }

    /// Birefringence at each wavelength over that at 589 nm.
    fn dispersion(&self, mineral: Option<&Transparent>) -> [f32; N] {
        let spread = |l: f64| {
            mineral.map_or(0.0, |m| {
                let n = m.principal_indices(l);
                n[2] - n[0]
            })
        };
        let reference = spread(589.3);
        self.lambda.map(
            |l| {
                if reference.abs() < 1e-6 {
                    1.0
                } else {
                    (spread(l) / reference) as f32
                }
            },
        )
    }
}

/// What the light goes through after the crystal.
#[derive(Clone, Copy)]
struct Analysis {
    stage: f32,
    crossed: bool,
    /// Direction passed by the analyzer.
    analyzer: (f32, f32),
    plate_um: f32,
}

/// `mingled` tells, for each material, whether its light is the mean of countless crystals turned at random rather than that of the
/// ones drawn. The mean of a retarder over its angles keeps (1 + cos(phase)) / 2 of the linear polarization; the rest of the light
/// loses its polarization, and an analyzer passes half of it.
/// How the light of a layer adds up.
#[derive(Clone, Copy, PartialEq)]
enum Mingled {
    /// One crystal.
    No,
    /// The mean of countless crystals turned at random.
    AtRandom,
    /// The mean of countless fibres side by side, almost parallel: they delay the light by so many lengths that their slow and fast
    /// beams no longer interfere. The slow one, or the fast one: add both.
    Beam(bool),
}

fn transmitted<const N: usize>(
    layers: &[Layer],
    ratios: &[[f32; N]],
    spectrum: &Spectrum<N>,
    optics: &Analysis,
    mingled: impl Fn(&Layer) -> Mingled,
) -> [f32; 3] {
    let mut rgb = [0.0f32; 3];
    // Field at each wavelength: x and y, real and imaginary.
    let mut field = [[1.0f32, 0.0, 0.0, 0.0]; N];
    // Intensity without polarization.
    let mut plain = [0.0f32; N];
    let mut split = false;
    for l in layers {
        if l.density_slow[0] > 30.0 {
            return rgb;
        }
        let mingled = mingled(l);
        let (s, c) = (l.angle + optics.stage).sin_cos();
        let path = (l.n_slow - l.n_fast) * l.thickness_um;
        let absorbing = l.density_slow != [0.0; 3] || l.density_fast != [0.0; 3];
        let ratio = &ratios[usize::from(l.material).min(ratios.len() - 1)];
        for b in 0..N {
            let (ps, pc) = (path * ratio[b] * spectrum.wave[b]).sin_cos();
            let mix = |d: [f32; 3]| {
                let d = band_mix(d.map(f64::from), spectrum.lambda[b]);
                (-0.5 * d as f32).exp()
            };
            let (ts, tf) =
                if absorbing { (mix(l.density_slow), mix(l.density_fast)) } else { (1.0, 1.0) };
            let passed = 0.5 * (ts * ts + tf * tf);
            plain[b] *= passed;
            if mingled == Mingled::AtRandom {
                let kept = 0.5 * (1.0 + pc);
                let intensity: f32 = field[b].iter().map(|v| v * v).sum();
                plain[b] += (1.0 - kept) * passed * intensity;
                field[b] = field[b].map(|v| v * (kept * passed).sqrt());
                continue;
            }
            let [xr, xi, yr, yi] = field[b];
            let (mut sr, mut si) = (xr * c + yr * s, xi * c + yi * s);
            let (mut fr, mut fi) = (yr * c - xr * s, yi * c - xi * s);
            if let Mingled::Beam(slow) = mingled {
                // The first bundle shares the light between two beams that no longer interfere; the next ones, almost
                // parallel, turn each a little and take nothing.
                let whole = xr * xr + xi * xi + yr * yr + yi * yi;
                let (own, other) = if slow {
                    ([&mut sr, &mut si], [&mut fr, &mut fi])
                } else {
                    ([&mut fr, &mut fi], [&mut sr, &mut si])
                };
                other.into_iter().for_each(|v| *v = 0.0);
                let kept = own.iter().map(|v| **v * **v).sum::<f32>();
                if split && kept > 1e-9 {
                    let more = (whole / kept).sqrt();
                    own.into_iter().for_each(|v| *v *= more);
                }
            }
            (sr, si) = (sr * pc - si * ps, sr * ps + si * pc);
            (sr, si, fr, fi) = (sr * ts, si * ts, fr * tf, fi * tf);
            field[b] = [sr * c - fr * s, si * c - fi * s, sr * s + fr * c, si * s + fi * c];
        }
        split |= matches!(mingled, Mingled::Beam(_));
    }
    for (b, [xr, xi, yr, yi]) in field.into_iter().enumerate() {
        let (mut xr, mut xi, mut yr, mut yi) = (xr, xi, yr, yi);
        if optics.plate_um > 0.0 {
            let (ps, pc) = (optics.plate_um * spectrum.wave[b]).sin_cos();
            let (sr, si) = ((xr + yr) * 0.5, (xi + yi) * 0.5);
            let (fr, fi) = ((yr - xr) * 0.5, (yi - xi) * 0.5);
            let (sr, si) = (sr * pc - si * ps, sr * ps + si * pc);
            (xr, xi, yr, yi) = (sr - fr, si - fi, sr + fr, si + fi);
        }
        let intensity = if optics.crossed {
            let (ax, ay) = optics.analyzer;
            (xr * ax + yr * ay).powi(2) + (xi * ax + yi * ay).powi(2) + 0.5 * plain[b]
        } else {
            xr * xr + xi * xi + yr * yr + yi * yi + plain[b]
        };
        for (sum, weight) in rgb.iter_mut().zip(spectrum.weights[b]) {
            *sum += weight * intensity;
        }
    }
    rgb
}

/// Spread of the path difference, in micrometres, below which a cone of light changes no colour.
const CLEAR_UM: f32 = 0.02;

/// What makes the rays of a cone of light differ in a material.
#[derive(Clone, Copy, Default)]
struct Spread {
    /// Largest birefringence.
    most: f32,
    /// The same times the spread of the angles inside the crystals, in radians.
    turned: f32,
    /// Spread of the length crossed in the tiny crystals of an aggregate, over its mean.
    uneven: f32,
    /// Thickness of the slide.
    slide_um: f32,
}

/// Standard deviation of the path difference of a layer over the directions of the light. Between its optic axis and the
/// perpendicular, the birefringence of a crystal follows the squared sine of the angle: it changes fastest half way. This is exact
/// with one axis, and close with two.
fn path_spread(l: &Layer, of: &Spread) -> f32 {
    if of.most <= 0.0 {
        return 0.0;
    }
    let between = l.n_slow - l.n_fast;
    let share = (between / of.most).clamp(0.0, 1.0);
    let turned = 2.0 * of.turned * (share * (1.0 - share)).sqrt();
    // A crystal that takes the whole slide is as thick for every ray; the others end on slopes.
    let sloping = of.uneven * (1.0 - l.thickness_um / of.slide_um).clamp(0.0, 1.0) * between;
    l.thickness_um * turned.hypot(sloping)
}

/// As `transmitted`, for the light of a condenser: rays of many directions, delayed a little differently, blur the phase of each
/// crystal. Light that is partly polarized has no field but it has Stokes parameters: intensity, and three of polarization.
fn through_cone<const N: usize>(
    layers: &[Layer],
    ratios: &[[f32; N]],
    spectrum: &Spectrum<N>,
    optics: &Analysis,
    spread_of: impl Fn(&Layer) -> Spread,
) -> [f32; 3] {
    // Polarized along x. Angles of polarization count twice.
    let mut light = [[1.0f32, 1.0, 0.0, 0.0]; N];
    for l in layers {
        if l.density_slow[0] > 30.0 {
            return [0.0; 3];
        }
        let (s, c) = (2.0 * (l.angle + optics.stage)).sin_cos();
        let path = (l.n_slow - l.n_fast) * l.thickness_um;
        let spread = path_spread(l, &spread_of(l));
        let absorbing = l.density_slow != [0.0; 3] || l.density_fast != [0.0; 3];
        let ratio = &ratios[usize::from(l.material).min(ratios.len() - 1)];
        for (b, stokes) in light.iter_mut().enumerate() {
            let wave = ratio[b] * spectrum.wave[b];
            let (ps, pc) = (path * wave).sin_cos();
            let kept = (-0.5 * (spread * wave).powi(2)).exp();
            let pass = |d: [f32; 3]| {
                if absorbing {
                    (-band_mix(d.map(f64::from), spectrum.lambda[b]) as f32).exp()
                } else {
                    1.0
                }
            };
            let (ts, tf) = (pass(l.density_slow), pass(l.density_fast));
            let [i, x, y, v] = *stokes;
            // Seen from the slow direction.
            let (q, u) = (x * c + y * s, y * c - x * s);
            let (slow, fast) = (0.5 * (i + q) * ts, 0.5 * (i - q) * tf);
            let both = (ts * tf).sqrt() * kept;
            let (q, u, v) = (slow - fast, (u * pc + v * ps) * both, (v * pc - u * ps) * both);
            *stokes = [slow + fast, q * c - u * s, q * s + u * c, v];
        }
    }
    let mut rgb = [0.0f32; 3];
    let (ax, ay) = optics.analyzer;
    for (b, [i, x, y, v]) in light.into_iter().enumerate() {
        // The accessory plate has its slow direction at 45 degrees.
        let (ps, pc) = (optics.plate_um * spectrum.wave[b]).sin_cos();
        let x = x * pc - v * ps;
        let intensity = if optics.crossed {
            0.5 * (i + x * (ax * ax - ay * ay) + y * 2.0 * ax * ay)
        } else {
            i
        };
        for (sum, weight) in rgb.iter_mut().zip(spectrum.weights[b]) {
            *sum += weight * intensity;
        }
    }
    rgb
}

/// Separable Gaussian blur.
fn blur<const N: usize>(data: &mut Vec<[f32; N]>, columns: usize, sigma: f64) {
    if sigma < 0.2 {
        return;
    }
    let radius = (3.0 * sigma).ceil() as i64;
    let mut kernel: Vec<f32> =
        (-radius..=radius).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp() as f32).collect();
    let total: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= total);
    let rows = data.len() / columns;
    let pass = |source: &[[f32; N]], horizontal: bool| -> Vec<[f32; N]> {
        (0..source.len())
            .into_par_iter()
            .with_min_len(4096)
            .map(|at| {
                let (i, j) = ((at % columns) as i64, (at / columns) as i64);
                let mut sum = [0.0; N];
                for (k, w) in kernel.iter().enumerate() {
                    let o = k as i64 - radius;
                    let index = if horizontal {
                        j as usize * columns + (i + o).clamp(0, columns as i64 - 1) as usize
                    } else {
                        (j + o).clamp(0, rows as i64 - 1) as usize * columns + i as usize
                    };
                    for c in 0..N {
                        sum[c] += w * source[index][c];
                    }
                }
                sum
            })
            .collect()
    };
    *data = pass(&pass(data, true), false);
}

impl ThinSection {
    /// sRGB bytes, row by row.
    pub fn image(&self, view: &View) -> Vec<u8> {
        self.developed(view, |v| (v * 255.0).round() as u8)
    }

    /// The same image with 65536 levels.
    pub fn image16(&self, view: &View) -> Vec<u16> {
        self.developed(view, |v| (v * 65535.0).round() as u16)
    }

    fn developed<T: Send>(&self, view: &View, level: impl Fn(f64) -> T + Sync) -> Vec<T> {
        let set = &*self.block.set;
        let linear = self.linear_image(view);
        let gain = view.exposure.unwrap_or(match view.mode {
            Mode::Ppl => set.exposure.ppl,
            Mode::Xpl => set.exposure.xpl,
            Mode::Rl => set.exposure.rl,
        }) * view.camera.map_or(1.0, |c| c.light(view.mode));
        let gain = gain as f32;
        let camera = view.camera;
        let (width, height) = (self.options.width_px, self.options.height_px);
        linear
            .par_chunks(width)
            .enumerate()
            .flat_map_iter(|(j, row)| {
                let mut rng = Rng::new(camera.map_or(0, |c| c.seed) ^ ((j as u64) << 20));
                row.iter()
                    .enumerate()
                    .flat_map(|(i, rgb)| {
                        let mut v = rgb.map(|v| f64::from(v * gain));
                        let x = 2.0 * i as f64 / width as f64 - 1.0;
                        let y = 2.0 * j as f64 / height as f64 - 1.0;
                        if let Some(c) = camera {
                            v = c.expose(set, v, x * x + y * y, &mut rng);
                        }
                        let mut rgb = into_gamut(v);
                        if let Some(c) = camera {
                            rgb = c.tone(set, rgb);
                        }
                        encode_srgb(rgb).map(&level)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Linear RGB per pixel, before exposure. An empty field in plane light is 1.
    pub fn linear_image(&self, view: &View) -> Vec<[f32; 3]> {
        let name = match view.mode {
            Mode::Ppl => "plain_light",
            Mode::Xpl => "crossed_polars",
            Mode::Rl => "reflected_light",
        };
        let step = Step::new(name, self.top.len() as u64);
        let mut samples = match (view.mode, self.block.set.precision.bands) {
            (Mode::Rl, _) => self.reflected(view, &step),
            (_, 81) => self.transmitted::<81>(view, &step),
            _ => self.transmitted::<27>(view, &step),
        };
        let light_nm = self.block.set.focus.wavelength_nm;
        // The surface of a polished section is in focus.
        let defocus_um = if view.mode == Mode::Rl { 0.0 } else { view.defocus_um };
        let blur_um = view.camera.map_or(0.0, |c| c.whole_blur_um(view.mode, light_nm, defocus_um));
        blur(&mut samples, self.columns, blur_um / self.step_um);
        let ss = self.options.supersample;
        let share = 1.0 / (ss * ss) as f32;
        (0..self.options.width_px * self.options.height_px)
            .into_par_iter()
            .map(|at| {
                let (i, j) = (at % self.options.width_px, at / self.options.width_px);
                let mut sum = [0.0; 3];
                for dj in 0..ss {
                    for di in 0..ss {
                        let s = samples[(j * ss + dj) * self.columns + i * ss + di];
                        for c in 0..3 {
                            sum[c] += share * s[c];
                        }
                    }
                }
                sum
            })
            .collect()
    }

    /// What makes the rays of a cone of light differ, for each material and for what has none. Only crossed polars show it.
    fn spreads(&self, view: &View) -> Vec<Spread> {
        let set = &*self.block.set;
        let cone = view.camera.and_then(|c| c.cone(view.mode)).unwrap_or(set.light.cone);
        let mut spreads = vec![Spread::default(); self.block.materials.len() + 1];
        if view.mode != Mode::Xpl {
            return spreads;
        }
        for (spread, m) in spreads.iter_mut().zip(&self.block.materials) {
            let Some(o) = &m.optics else { continue };
            let most = o.largest_birefringence();
            *spread = Spread {
                most: most as f32,
                // Along one direction, an evenly lit disc spreads by half its radius.
                turned: (most * 0.5 * cone / o.principal_indices(589.3)[1]) as f32,
                uneven: if m.is_aggregate() { set.aggregate.uneven as f32 } else { 0.0 },
                slide_um: self.options.thickness_um as f32,
            };
        }
        spreads
    }

    fn transmitted<const N: usize>(&self, view: &View, step: &Step) -> Vec<[f32; 3]> {
        let set = &*self.block.set;
        let spectrum = Spectrum::<N>::new(set.light.lamp.illuminant());
        let mut ratios: Vec<[f32; N]> =
            self.block.materials.iter().map(|m| spectrum.dispersion(m.optics.as_ref())).collect();
        ratios.push([1.0; N]);
        let offset = view.analyzer_offset_deg.to_radians();
        let optics = Analysis {
            stage: view.stage_deg.to_radians() as f32,
            crossed: view.mode == Mode::Xpl,
            analyzer: (-offset.sin() as f32, offset.cos() as f32),
            plate_um: 0.0,
        };
        let plate_um = view.plate_nm.unwrap_or([0.0; 2]).map(|r| r as f32 * 1e-3);
        let spreads = self.spreads(view);
        let relief = self.relief(view);
        let mut index: Vec<f32> = self
            .block
            .materials
            .iter()
            .map(|m| m.optics.map_or(set.mount.index, |o| o.principal_indices(589.3)[1]) as f32)
            .collect();
        index.push(set.mount.index as f32);
        let [cracked, broken, stained] = self.contacts;
        let opened = cracked.max(broken);
        let seed = self.options.seed ^ 0xED6E;
        let mut filling: Vec<bool> = self
            .block
            .materials
            .iter()
            .map(|m| [PORE, AIR].contains(&m.phase.mineral.as_str()))
            .collect();
        filling.push(false);
        // Two masses of tiny crystals merge rather than meet at a clean contact.
        let mut massive: Vec<bool> =
            self.block.materials.iter().map(|m| m.is_aggregate()).collect();
        massive.push(false);
        let soft = set.aggregate.contact as f32;
        let mud: Vec<f32> = self
            .block
            .materials
            .iter()
            .map(|m| m.dots(self.step_um, self.options.thickness_um) as f32)
            .collect();
        let fibrous: Vec<bool> = self.block.materials.iter().map(|m| m.is_fibrous()).collect();
        // Boundary lines are about 2 um wide.
        let reach = (set.contact.line_um / self.step_um).round().max(1.0) as usize;
        // A closed contact thinner than a sample darkens it in proportion.
        let thin = (set.contact.closed_um / (reach as f64 * self.step_um)).min(1.0) as f32;
        // Against resin they are wider: the edge is chipped and beveled.
        let wide = ((set.contact.resin_um[0]
            + set.contact.resin_um[1] * self.contacts[0].max(self.contacts[1]))
            / self.step_um)
            .round()
            .max(1.0) as usize;
        (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                step.tick_at(at);
                let across = ((at % self.columns) as f32 + 0.5) / self.columns as f32;
                let plate_um = plate_um[0] + (plate_um[1] - plate_um[0]) * across;
                let optics = Analysis { plate_um, ..optics };
                let layers = self.layers_at(at);
                let spread_of = |l: &Layer| spreads[usize::from(l.material).min(spreads.len() - 1)];
                let mut rgb = if layers.iter().any(|l| path_spread(l, &spread_of(l)) > CLEAR_UM) {
                    through_cone(layers, &ratios, &spectrum, &optics, spread_of)
                } else {
                    transmitted(layers, &ratios, &spectrum, &optics, |_| Mingled::No)
                };
                // What is left of the dots of one draw: the mean of so many has theirs over the square root of their number.
                let left = |l: &Layer| mud.get(usize::from(l.material)).copied().unwrap_or(1.0);
                let dots = layers.iter().map(left).fold(1.0, f32::min);
                if dots < 1.0 {
                    let sum = |slow: bool| {
                        transmitted(layers, &ratios, &spectrum, &optics, |l| match left(l) < 1.0 {
                            true if fibrous[usize::from(l.material)] => Mingled::Beam(slow),
                            true => Mingled::AtRandom,
                            false => Mingled::No,
                        })
                    };
                    let bundle =
                        layers.iter().any(|l| left(l) < 1.0 && fibrous[usize::from(l.material)]);
                    let (mean, fast) = (sum(true), if bundle { sum(false) } else { [0.0; 3] });
                    let mean: [f32; 3] = std::array::from_fn(|c| mean[c] + fast[c]);
                    rgb = std::array::from_fn(|c| mean[c] + dots * (rgb[c] - mean[c]));
                }
                // Grain boundaries are never perfectly closed.
                // The larger the index step, the darker the line.
                let mut step = None;
                // Nothing lies beyond the right edge: the next sample there starts another row.
                let right = |by: usize| {
                    if at % self.columns + by < self.columns {
                        at + by
                    } else {
                        usize::MAX
                    }
                };
                for n in [right(reach), at + reach * self.columns] {
                    let Some(&g) = self.top.get(n) else { continue };
                    let (a, b) = (self.top_material[n].into(), self.top_material[at].into());
                    if g != self.top[at] || a != b {
                        let (a, b): (usize, usize) = (a, b);
                        if filling[a] && a == b {
                            continue;
                        }
                        // The edge of a grain set in resin chips and holds polishing powder.
                        let chipped =
                            if filling[a] != filling[b] { set.contact.chipped as f32 } else { 0.0 };
                        let gap = (index[a] - index[b]).abs().max(chipped);
                        let dark = (set.contact.dark as f32)
                            + ((set.contact.index_gain as f32) * gap)
                                .min(set.contact.index_max as f32);
                        let dark = if chipped > 0.0 { dark } else { dark * thin };
                        let dark = if massive[a] && massive[b] { dark * soft } else { dark };
                        step = Some(step.unwrap_or(0.0f32).max(dark));
                    }
                }
                let edge = |n: usize| {
                    let other = self.top_material.get(n).map(|&m| filling[usize::from(m)]);
                    other.is_some_and(|f| f != filling[usize::from(self.top_material[at])])
                };
                if edge(right(wide)) || edge(at + wide * self.columns) {
                    step = Some(step.unwrap_or(0.0).max(set.contact.resin_edge as f32));
                }
                let kept = relief[at] * step.map_or(1.0, |dark| 1.0 - dark);
                // Contacts of a cracked or weathered rock are open and dirty, here and there.
                let mut contact = [1.0f32; 3];
                if opened + stained > 0.0 {
                    let other = |n: usize| self.top.get(n).is_some_and(|&g| g != self.top[at]);
                    if other(right(wide)) || other(at + wide * self.columns) {
                        let x = (at % self.columns) as f64 * self.step_um;
                        let y = (at / self.columns) as f64 * self.step_um;
                        let patch = fractal(
                            [x / set.contact.patch_um, y / set.contact.patch_um, 0.5],
                            2,
                            seed,
                        );
                        let open = set.contact.open
                            * opened
                            * smoothstep(
                                set.contact.open_limits[0] - set.contact.broken[0] * broken,
                                set.contact.open_limits[1] - set.contact.broken[1] * broken,
                                patch,
                            );
                        // Iron oxides come in grains.
                        let grit = set.contact.grit
                            * fractal(
                                [x / set.contact.grit_um, y / set.contact.grit_um, 0.5],
                                3,
                                seed ^ 3,
                            );
                        let stain = set.contact.stain
                            * stained
                            * smoothstep(
                                set.contact.stain_limits[0],
                                set.contact.stain_limits[1],
                                -patch,
                            );
                        let stain = stain
                            * (set.contact.grit_level + set.contact.grit_gain * grit).max(0.0);
                        contact = set.tint.contacts.map(|t| (-(open + stain * t)).exp() as f32);
                    }
                }
                // Lenses and strain let a trace of light through crossed polars.
                let leak = if optics.crossed && view.camera.is_some() {
                    set.light.leak.map(|v| v as f32)
                } else {
                    [0.0; 3]
                };
                std::array::from_fn(|c| {
                    (rgb[c] + leak[c]) * kept * contact[c] * (-self.dirt[at][c]).exp()
                })
            })
            .collect()
    }

    /// Light redistributed by differences of refractive index. The optical path W bends rays by
    /// its gradient: a defocused image brightens where rays converge (Becke line, transport of
    /// intensity equation), and steep edges throw light outside the objective.
    fn relief(&self, view: &View) -> Vec<f32> {
        let set = &*self.block.set;
        let stage = view.stage_deg.to_radians() as f32;
        let seed = self.options.seed ^ 0x5463;
        let columns = self.columns;
        let mut path: Vec<[f32; 1]> = (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let mount = self.block.set.mount.index as f32;
                let mut sum = 0.0;
                let mut last = 0.0;
                for l in self.layers_at(at) {
                    // Index met by light vibrating along the polarizer.
                    let c = (l.angle + stage).cos().powi(2);
                    last = l.n_slow * c + l.n_fast * (1.0 - c) - mount;
                    sum += last * l.thickness_um;
                }
                let x = (at % columns) as f64 * self.step_um;
                let y = (at / columns) as f64 * self.step_um;
                // Grinding leaves the surface slightly rough ("shagreen").
                let rough = set.slide.rough[0]
                    * noise(
                        [x / set.slide.rough_scale_um[0], y / set.slide.rough_scale_um[0], 0.5],
                        seed,
                    )
                    + set.slide.rough[1]
                        * noise(
                            [x / set.slide.rough_scale_um[1], y / set.slide.rough_scale_um[1], 0.5],
                            seed ^ 1,
                        );
                [sum + last * rough as f32]
            })
            .collect();
        blur(&mut path, columns, (set.focus.blur_um / self.step_um).max(0.8));
        let step = self.step_um as f32;
        let defocus = view.defocus_um as f32;
        let rows = self.rows;
        // The slope of the optical path is the sine of the angle in air: what the aperture bounds.
        let aperture = view.camera.and_then(|c| c.aperture).unwrap_or(set.focus.acceptance_rad);
        let widest = (aperture as f32) * (aperture as f32);
        (0..path.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let (i, j) = (at % columns, at / columns);
                let get = |i: usize, j: usize| path[j * columns + i][0];
                let (w, e) = (get(i.saturating_sub(1), j), get((i + 1).min(columns - 1), j));
                let (n, s) = (get(i, j.saturating_sub(1)), get(i, (j + 1).min(rows - 1)));
                let here = path[at][0];
                let laplacian = (w + e + n + s - 4.0 * here) / (step * step);
                let slope = ((e - w).powi(2) + (s - n).powi(2)) / (4.0 * step * step);
                // Rays bent beyond it are lost.
                let lost = (-slope / widest).exp().max(set.focus.darkest as f32);
                lost * (-defocus * laplacian)
                    .clamp(set.focus.limits[0] as f32, set.focus.limits[1] as f32)
                    .exp()
            })
            .collect()
    }

    fn reflected(&self, view: &View, step: &Step) -> Vec<[f32; 3]> {
        let colors: Vec<[[f32; 3]; 2]> = self
            .block
            .materials
            .iter()
            .map(|m| {
                m.reflectance.map_or_else(
                    || {
                        // Fresnel, normal incidence in air.
                        let n = m.optics.map_or(1.5, |o| o.principal_indices(589.3)[1]);
                        [[(((n - 1.0) / (n + 1.0)).powi(2)) as f32; 3]; 2]
                    },
                    |pair| pair.map(|rgb| rgb.map(|v| v as f32)),
                )
            })
            .collect();
        let set = &*self.block.set;
        let stage = view.stage_deg.to_radians();
        let vibration = [stage.cos(), -stage.sin(), 0.0];
        let seed = self.options.seed ^ 0x9175;
        let glow_dark = set.reflected.glow_dark_limit as f32;
        let mount = ((set.mount.index - 1.0) / (set.mount.index + 1.0)).powi(2) as f32;
        (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                step.tick_at(at);
                let material = usize::from(self.top_material[at]);
                let phase = &self.block.materials[material].phase;
                let x = (at % self.columns) as f64 * self.step_um;
                let y = (at / self.columns) as f64 * self.step_um;
                if phase.inside.pits > 0.0 {
                    // Angular holes, crowded in brittle patches, small ones everywhere.
                    let patch = fractal(
                        [x / set.reflected.pit_patch_um, y / set.reflected.pit_patch_um, 0.5],
                        2,
                        seed,
                    );
                    let large = fractal(
                        [x / set.reflected.pit_large_um, y / set.reflected.pit_large_um, 0.5],
                        3,
                        seed ^ 1,
                    );
                    let small = noise(
                        [x / set.reflected.pit_small_um, y / set.reflected.pit_small_um, 0.5],
                        seed ^ 2,
                    );
                    if large + set.reflected.pit_crowding[0] * patch
                        > set.reflected.pit_large[0]
                            - set.reflected.pit_large[1] * phase.inside.pits
                        || small + set.reflected.pit_crowding[1] * patch
                            > set.reflected.pit_small[0]
                                - set.reflected.pit_small[1] * phase.inside.pits
                    {
                        return [(set.reflected.pit_light as f32) * mount; 3];
                    }
                }
                let grain = &self.block.grains[self.top[at] as usize];
                let crystal = &self.block.materials[material].crystal;
                if crystal.plucked > 0.0 && plucked(set, crystal, grain, [x, y]) {
                    return [(set.reflected.pit_light as f32) * mount; 3];
                }
                // Hard and soft grains polish to different heights: a thin dark step.
                // The harder the contact, the wider the material torn from it.
                let torn = set.reflected.torn_um[0]
                    + set.reflected.torn_um[1]
                        * (fractal(
                            [x / set.reflected.torn_scale_um, y / set.reflected.torn_scale_um, 0.5],
                            3,
                            seed ^ 3,
                        ))
                        .max(0.0);
                let reach = (torn / self.step_um).round().max(1.0) as usize;
                let step = [at + reach, at + reach * self.columns]
                    .iter()
                    .filter_map(|&n| self.top_material.get(n))
                    .any(|&other| {
                        self.block.materials[usize::from(other)].phase.mineral != phase.mineral
                    });
                let kept = if step { set.reflected.torn_light as f32 } else { 1.0 };
                // Cracks are black here, whatever lines them. Cleavages under the surface do not show.
                let cracked = self.dirt[at][1] - self.inside[at].cleavage;
                let open = (-(set.reflected.crack_gain as f32)
                    * (cracked - (set.reflected.crack_level as f32)).max(0.0))
                .exp();
                // Bireflectance: the colour follows the axis of the crystal.
                let along = apply_inverse(&grain.rotation, vibration)[2].powi(2) as f32;
                let [across, axis] = colors[material];
                let polish = scratches(set, x, y, self.step_um, crystal.hardness, seed) * open;
                // Light that enters a translucent ore comes back coloured, from flaws inside.
                let glow = if self.block.materials[material].optics.is_some() {
                    smoothstep(
                        set.reflected.glow_limits[0],
                        set.reflected.glow_limits[1],
                        fractal(
                            [x / set.reflected.glow_um, y / set.reflected.glow_um, 0.5],
                            3,
                            seed ^ 5,
                        ),
                    ) as f32
                } else {
                    0.0
                };
                let inner = if across[0] > glow_dark {
                    set.reflected.glow_color.map(|v| v as f32)
                } else {
                    set.reflected.glow_color_dark.map(|v| v as f32)
                };
                std::array::from_fn(|c| {
                    let surface = across[c] + (axis[c] - across[c]) * along;
                    (surface * polish + glow * inner[c]) * kept
                })
            })
            .collect()
    }
}

/// An interference figure as the camera takes it, from its linear light: the blur of the lens that shows it, dust on that
/// lens, then what the sensor does. sRGB colours (0..1).
pub fn photograph_figure(
    set: &Settings,
    camera: &Camera,
    figure: &[[f64; 3]],
    size: usize,
) -> Vec<[f64; 3]> {
    let mut light: Vec<[f32; 3]> = figure.iter().map(|v| v.map(|v| v as f32)).collect();
    // Specks: place, radius and darkness, over the width of the figure.
    let mut rng = Rng::new(hash(camera.seed ^ 0xD057));
    let specks: Vec<[f64; 4]> = (0..set.figure.dust)
        .map(|_| {
            let wide = rng.range(set.figure.dust_size[0], set.figure.dust_size[1]);
            [rng.uniform(), rng.uniform(), 0.5 * wide, set.figure.dust_dark * rng.uniform()]
        })
        .collect();
    blur(&mut light, size, set.figure.blur * size as f64);
    light
        .par_chunks(size)
        .enumerate()
        .flat_map_iter(|(j, row)| {
            let mut rng = Rng::new(camera.seed ^ ((j as u64) << 20) ^ 0xF16);
            let (specks, wide) = (&specks, size as f64);
            row.iter()
                .enumerate()
                .map(move |(i, rgb)| {
                    let (u, v) = ((i as f64 + 0.5) / wide, (j as f64 + 0.5) / wide);
                    let kept = specks.iter().fold(1.0, |kept, [x, y, radius, dark]| {
                        let away = (u - x).hypot(v - y);
                        kept * (1.0 - dark * smoothstep(1.5 * radius, 0.5 * radius, away))
                    });
                    let (x, y) = (2.0 * u - 1.0, 2.0 * v - 1.0);
                    let lit = rgb.map(|v| f64::from(v) * kept);
                    let seen = camera.expose(set, lit, x * x + y * y, &mut rng);
                    encode_srgb(camera.tone(set, into_gamut(seen)))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Soft end of the tone curve.
fn shoulder(v: f64, knee: f64) -> f64 {
    if v < knee {
        v
    } else {
        knee + (1.0 - knee) * (1.0 - (-(v - knee) / (1.0 - knee)).exp())
    }
}

/// Fine lines left by polishing: long, straight, in a few directions. 1 on a clean surface.
/// Where polishing plucked a corner out of a grain, between three of its cleavages: a triangle, the same way round in
/// the whole crystal, in rows along one of them.
fn plucked(set: &Settings, crystal: &Crystal, grain: &Grain, p: [f64; 2]) -> bool {
    // The three planes, turned towards the eye: how steep each is, and the way it goes down in the surface.
    let planes: [(f64, [f64; 2]); 3] = std::array::from_fn(|i| {
        let n = apply(&grain.rotation, crystal.cleavages[i].normal);
        let up = if n[2] < 0.0 { -1.0 } else { 1.0 };
        let flat = n[0].hypot(n[1]).max(1e-6);
        (n[2].abs() / flat, [up * n[0] / flat, up * n[1] / flat])
    });
    let least = planes.iter().map(|v| v.0).fold(f64::MAX, f64::min);
    let oblique = smoothstep(set.reflected.plucked_flat[0], set.reflected.plucked_flat[1], least);
    if oblique <= 0.0 {
        return false;
    }
    let [along, between] = set.reflected.plucked_row_um;
    let way = planes[0].1;
    let q = [p[1] * way[0] - p[0] * way[1], p[0] * way[0] + p[1] * way[1]];
    let cell = [(q[0] / along).floor() as i64, (q[1] / between).floor() as i64];
    (-1..=1).flat_map(|i| (-1..=1).map(move |j| [cell[0] + i, cell[1] + j])).any(|c| {
        let h = hash_cell([c[0], c[1], 0x71], grain.seed);
        let row = hash_cell([c[1], 0x72, 0], grain.seed);
        if unit(h) > crystal.plucked * oblique * 2.0 * unit(row) {
            return false;
        }
        let draw = |k: u64| unit(hash(h ^ k));
        let place = [
            (c[0] as f64 + draw(1)) * along,
            (c[1] as f64 + unit(hash(row ^ 1)) + 0.03 * draw(2)) * between,
        ];
        let size = set.reflected.plucked_um[0] + set.reflected.plucked_um[1] * draw(3).powi(2);
        let d = [q[0] - place[0], q[1] - place[1]];
        // Back to the frame of the image.
        let d = [d[1] * way[0] - d[0] * way[1], d[1] * way[1] + d[0] * way[0]];
        planes.iter().all(|(steep, n)| d[0] * n[0] + d[1] * n[1] > -size * steep.min(1.5))
    })
}

fn scratches(set: &Settings, x: f64, y: f64, step_um: f64, hardness: f64, seed: u64) -> f32 {
    let [soft, hard] = set.scratch.by_hardness;
    let marked = 2.0 - 1.9 * smoothstep(soft, hard, hardness);
    let width = f64::max(set.scratch.width_um, step_um);
    let mut dark = 0.0;
    for k in 0..4u64 {
        let h = hash(seed ^ (0x5C0 + k));
        let (s, c) = (std::f64::consts::PI * unit(h)).sin_cos();
        let (across, along) = (c * x + s * y, c * y - s * x);
        let line = (across / set.scratch.spacing_um).floor();
        let own = hash_cell([line as i64, k as i64, 3], seed);
        let away = (across
            - (line + set.scratch.place[0] + set.scratch.place[1] * unit(own))
                * set.scratch.spacing_um)
            .abs();
        if away < width {
            let present = smoothstep(
                0.0,
                set.scratch.fade,
                noise([along / set.scratch.length_um, unit(own) * 99.0, 0.5], own),
            );
            dark += marked
                * set.scratch.dark
                * present
                * (1.0 - away / width)
                * (set.scratch.width_um / width);
        }
    }
    (1.0 - dark).max(set.scratch.least_light) as f32
}

/// Colours too vivid for sRGB move towards grey until they fit, as in a photograph. Clipping each
/// channel would shift their hue.
pub(crate) fn into_gamut(rgb: [f64; 3]) -> [f64; 3] {
    let grey = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
    let low = rgb.iter().copied().fold(f64::MAX, f64::min);
    if low >= 0.0 || grey <= 0.0 {
        return rgb;
    }
    let keep = grey / (grey - low);
    rgb.map(|v| grey + keep * (v - grey))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Analyzer, Catalog, Microscope, Orientation, Section};

    /// The fast renderer (27 bands, single precision) against the reference one (81 wavelengths).
    /// Merging bands costs a few thousandths of full scale, more for very high orders (calcite).
    #[test]
    fn matches_the_reference_microscope() {
        let catalog = Catalog::builtin();
        let spectrum = Spectrum::<27>::new(Illuminant::D65);
        for (name, tolerance) in
            [("quartz", 1e-3), ("olivine", 4e-3), ("biotite", 4e-3), ("calcite", 2e-2)]
        {
            let mineral = catalog.transparent(name, None).unwrap();
            let orientation = Orientation::from_euler_deg(20.0, 70.0, 35.0);
            let s = Section::new(&mineral, &orientation, 589.3);
            let density = |mu: [f64; 3]| mu.map(|v| (v * 0.03) as f32);
            let layer = |thickness_um: f32| Layer {
                grain: 0,
                material: 0,
                twin: 0,
                composition: f32::NAN,
                bend: 0.0,
                thickness_um,
                angle: s.slow_angle as f32,
                n_slow: s.n_slow as f32,
                n_fast: s.n_fast as f32,
                density_slow: density(s.absorption_slow_per_mm).map(|v| v * thickness_um / 30.0),
                density_fast: density(s.absorption_fast_per_mm).map(|v| v * thickness_um / 30.0),
                flow: 0.0,
            };
            let ratios = [spectrum.dispersion(Some(&mineral))];
            for (crossed, plate) in [(true, None), (false, None), (true, Some(530.0))] {
                let analyzer =
                    if crossed { Analyzer::Crossed { offset_deg: 7.0 } } else { Analyzer::Out };
                let scope = Microscope::new(analyzer, plate, Illuminant::D65);
                let offset = 7f32.to_radians();
                for stage in [0.0f64, 33.0, 71.0] {
                    let optics = Analysis {
                        stage: stage.to_radians() as f32,
                        crossed,
                        analyzer: (-offset.sin(), offset.cos()),
                        plate_um: plate.unwrap_or(0.0) as f32 * 1e-3,
                    };
                    // Two halves of a crystal behave as the whole.
                    let layers = [layer(12.0), layer(18.0)];
                    let fast = transmitted(&layers, &ratios, &spectrum, &optics, |_| Mingled::No);
                    // The light of a closed condenser is that of a parallel beam, an open one only takes contrast away.
                    let most = 1.01 * (layers[0].n_slow - layers[0].n_fast);
                    let cone = |spread: f32| {
                        through_cone(&layers, &ratios, &spectrum, &optics, |_| Spread {
                            most,
                            turned: spread,
                            ..Spread::default()
                        })
                    };
                    for (a, b) in cone(0.0).iter().zip(fast) {
                        assert!((a - b).abs() < 2e-3, "{name} {stage}: {:?} {fast:?}", cone(0.0));
                    }
                    let grey = cone(1e3);
                    assert!(grey.iter().all(|v| (-1e-3..1.001).contains(v)), "{name}: {grey:?}");
                    let colorimeter = Colorimeter::new(Illuminant::D65);
                    let exact = colorimeter.linear_rgb(wavelengths().map(|l| {
                        let s = Section::new(&mineral, &orientation, l);
                        scope.intensity(&s, 30.0, stage, l)
                    }));
                    for (a, b) in fast.iter().zip(exact) {
                        let gap = (f64::from(*a) - b).abs();
                        assert!(gap < tolerance, "{name} {stage}: {fast:?} {exact:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn gamut_mapping_keeps_grey_and_removes_negatives() {
        assert_eq!(into_gamut([0.4, 0.5, 0.6]), [0.4, 0.5, 0.6]);
        assert!(into_gamut([-0.2, 0.5, 0.9]).iter().all(|v| *v > -1e-12));
    }
}
