//! From a cut section to the image seen in the eyepiece.

use rayon::prelude::*;

use crate::color::{encode_srgb, wavelengths, Colorimeter, Illuminant};
use crate::math::{apply_inverse, fractal, hash, hash_cell, noise, smoothstep, unit, Rng};
use crate::optics::{band_mix, Transparent};
use crate::rock::{AIR, MOUNT_INDEX, PORE};
use crate::section::{Layer, ThinSection};

/// Neighbouring wavelengths merged into one: 27 bands of 15 nm.
const MERGE: usize = 3;
const BANDS: usize = crate::cie::COUNT / MERGE;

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
#[derive(Clone, Copy, Debug)]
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
    pub seed: u64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            blur_um: 0.7,
            noise: 0.006,
            vignetting: 0.12,
            tint: [1.0, 0.985, 0.95],
            contrast: 1.0,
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
    /// Retardation of an accessory plate at 45 degrees.
    pub plate_nm: Option<f64>,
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

struct Spectrum {
    weights: [[f32; 3]; BANDS],
    /// 2 pi / wavelength, per micrometre of path difference.
    wave: [f32; BANDS],
    lambda: [f64; BANDS],
}

impl Spectrum {
    fn new() -> Self {
        let colorimeter = Colorimeter::new(Illuminant::D65);
        let lambdas: Vec<f64> = wavelengths().collect();
        let lambda: [f64; BANDS] = std::array::from_fn(|b| lambdas[b * MERGE + 1]);
        Self {
            weights: std::array::from_fn(|b| {
                std::array::from_fn(|c| {
                    (0..MERGE).map(|k| colorimeter.weights()[b * MERGE + k][c] as f32).sum()
                })
            }),
            wave: lambda.map(|l| (std::f64::consts::TAU / (l * 1e-3)) as f32),
            lambda,
        }
    }

    /// Birefringence at each wavelength over that at 589 nm.
    fn dispersion(&self, mineral: Option<&Transparent>) -> [f32; BANDS] {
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
struct Analysis {
    stage: f32,
    crossed: bool,
    /// Direction passed by the analyzer.
    analyzer: (f32, f32),
    plate_um: f32,
}

fn transmitted(
    layers: &[Layer],
    ratios: &[[f32; BANDS]],
    spectrum: &Spectrum,
    optics: &Analysis,
) -> [f32; 3] {
    let mut rgb = [0.0f32; 3];
    // Field at each wavelength: x and y, real and imaginary.
    let mut field = [[1.0f32, 0.0, 0.0, 0.0]; BANDS];
    for l in layers {
        if l.density_slow[0] > 30.0 {
            return rgb;
        }
        let (s, c) = (l.angle + optics.stage).sin_cos();
        let path = (l.n_slow - l.n_fast) * l.thickness_um;
        let absorbing = l.density_slow != [0.0; 3] || l.density_fast != [0.0; 3];
        let ratio = &ratios[usize::from(l.material).min(ratios.len() - 1)];
        for b in 0..BANDS {
            let (ps, pc) = (path * ratio[b] * spectrum.wave[b]).sin_cos();
            let [xr, xi, yr, yi] = field[b];
            let (mut sr, mut si) = (xr * c + yr * s, xi * c + yi * s);
            let (mut fr, mut fi) = (yr * c - xr * s, yi * c - xi * s);
            (sr, si) = (sr * pc - si * ps, sr * ps + si * pc);
            if absorbing {
                let mix = |d: [f32; 3]| {
                    let d = band_mix(d.map(f64::from), spectrum.lambda[b]);
                    (-0.5 * d as f32).exp()
                };
                let (ts, tf) = (mix(l.density_slow), mix(l.density_fast));
                (sr, si, fr, fi) = (sr * ts, si * ts, fr * tf, fi * tf);
            }
            field[b] = [sr * c - fr * s, si * c - fi * s, sr * s + fr * c, si * s + fi * c];
        }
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
            (xr * ax + yr * ay).powi(2) + (xi * ax + yi * ay).powi(2)
        } else {
            xr * xr + xi * xi + yr * yr + yi * yi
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
        let linear = self.linear_image(view);
        let gain = view.exposure.unwrap_or(match view.mode {
            Mode::Ppl => 0.68,
            Mode::Xpl => 1.1,
            Mode::Rl => 1.25,
        }) as f32;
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
                        if let Some(c) = camera {
                            let x = 2.0 * i as f64 / width as f64 - 1.0;
                            let y = 2.0 * j as f64 / height as f64 - 1.0;
                            let shade = 1.0 - c.vignetting * 0.5 * (x * x + y * y);
                            v = std::array::from_fn(|k| {
                                let v = v[k] * c.tint[k];
                                // Shot noise grows with light; read noise does not.
                                let sigma = c.noise * (0.15 + v.clamp(0.0, 1.0)).sqrt();
                                v * shade + sigma * rng.normal()
                            });
                        }
                        let mut rgb = into_gamut(v);
                        if let Some(c) = camera {
                            // The brightest tones approach white without reaching it at once.
                            rgb = rgb.map(|v| shoulder(v.max(0.0).powf(c.contrast)));
                        }
                        encode_srgb(rgb).map(|v| (v * 255.0).round() as u8)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Linear RGB per pixel, before exposure. An empty field in plane light is 1.
    pub fn linear_image(&self, view: &View) -> Vec<[f32; 3]> {
        let mut samples =
            if view.mode == Mode::Rl { self.reflected(view) } else { self.transmitted(view) };
        let blur_um = view.camera.map_or(0.0, |c| c.blur_um);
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

    fn transmitted(&self, view: &View) -> Vec<[f32; 3]> {
        let spectrum = Spectrum::new();
        let mut ratios: Vec<[f32; BANDS]> =
            self.block.materials.iter().map(|m| spectrum.dispersion(m.optics.as_ref())).collect();
        ratios.push([1.0; BANDS]);
        let offset = view.analyzer_offset_deg.to_radians();
        let optics = Analysis {
            stage: view.stage_deg.to_radians() as f32,
            crossed: view.mode == Mode::Xpl,
            analyzer: (-offset.sin() as f32, offset.cos() as f32),
            plate_um: view.plate_nm.unwrap_or(0.0) as f32 * 1e-3,
        };
        let relief = self.relief(view);
        let mut index: Vec<f32> = self
            .block
            .materials
            .iter()
            .map(|m| m.optics.map_or(1.54, |o| o.principal_indices(589.3)[1]) as f32)
            .collect();
        index.push(1.54);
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
        // Boundary lines are about 2 um wide.
        let reach = (2.0 / self.step_um).round().max(1.0) as usize;
        // A closed contact thinner than a sample darkens it in proportion.
        let thin = (2.5 / (reach as f64 * self.step_um)).min(1.0) as f32;
        // Against resin they are wider: the edge is chipped and beveled.
        let wide = ((5.0 + 5.0 * self.contacts[0].max(self.contacts[1])) / self.step_um)
            .round()
            .max(1.0) as usize;
        (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let rgb = transmitted(self.layers_at(at), &ratios, &spectrum, &optics);
                // Grain boundaries are never perfectly closed.
                // The larger the index step, the darker the line.
                let mut step = None;
                for n in [at + reach, at + reach * self.columns] {
                    let Some(&g) = self.top.get(n) else { continue };
                    let (a, b) = (self.top_material[n].into(), self.top_material[at].into());
                    if g != self.top[at] || a != b {
                        let (a, b): (usize, usize) = (a, b);
                        if filling[a] && a == b {
                            continue;
                        }
                        // The edge of a grain set in resin chips and holds polishing powder.
                        let chipped = if filling[a] != filling[b] { 0.24 } else { 0.0 };
                        let gap = (index[a] - index[b]).abs().max(chipped);
                        let dark = 0.12 + (2.6 * gap).min(0.6);
                        let dark = if chipped > 0.0 { dark } else { dark * thin };
                        step = Some(step.unwrap_or(0.0f32).max(dark));
                    }
                }
                let edge = |n: usize| {
                    let other = self.top_material.get(n).map(|&m| filling[usize::from(m)]);
                    other.is_some_and(|f| f != filling[usize::from(self.top_material[at])])
                };
                if edge(at + wide) || edge(at + wide * self.columns) {
                    step = Some(step.unwrap_or(0.0).max(0.43));
                }
                let kept = relief[at] * step.map_or(1.0, |dark| 1.0 - dark);
                // Contacts of a cracked or weathered rock are open and dirty, here and there.
                let mut contact = [1.0f32; 3];
                if opened + stained > 0.0 {
                    let other = |n: usize| self.top.get(n).is_some_and(|&g| g != self.top[at]);
                    if other(at + wide) || other(at + wide * self.columns) {
                        let x = (at % self.columns) as f64 * self.step_um;
                        let y = (at / self.columns) as f64 * self.step_um;
                        let patch = fractal([x / 170.0, y / 170.0, 0.5], 2, seed);
                        let open = 3.6
                            * opened
                            * smoothstep(-0.45 - 0.5 * broken, 0.15 - 0.3 * broken, patch);
                        // Iron oxides come in grains.
                        let grit = 0.8 * fractal([x / 19.0, y / 19.0, 0.5], 3, seed ^ 3);
                        let stain = 1.1 * stained * smoothstep(-0.15, 0.35, -patch);
                        let stain = stain * (0.5 + 1.6 * grit).max(0.0);
                        contact = [0.75, 1.0, 1.3].map(|t| (-(open + stain * t)).exp() as f32);
                    }
                }
                // Lenses and strain let a trace of light through crossed polars.
                let leak = if optics.crossed && view.camera.is_some() {
                    [0.0018, 0.0026, 0.0052]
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
        let stage = view.stage_deg.to_radians() as f32;
        let seed = self.options.seed ^ 0x5463;
        let columns = self.columns;
        let mut path: Vec<[f32; 1]> = (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let mount = MOUNT_INDEX as f32;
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
                let rough = 0.30 * noise([x / 7.0, y / 7.0, 0.5], seed)
                    + 0.16 * noise([x / 3.1, y / 3.1, 0.5], seed ^ 1);
                [sum + last * rough as f32]
            })
            .collect();
        blur(&mut path, columns, (0.9 / self.step_um).max(0.8));
        let step = self.step_um as f32;
        let defocus = view.defocus_um as f32;
        let rows = self.rows;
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
                // Rays bent beyond about 0.35 rad are lost.
                let lost = (-slope / (0.35 * 0.35)).exp().max(0.25);
                lost * (-defocus * laplacian).clamp(-0.6, 0.35).exp()
            })
            .collect()
    }

    fn reflected(&self, view: &View) -> Vec<[f32; 3]> {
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
        let stage = view.stage_deg.to_radians();
        let vibration = [stage.cos(), -stage.sin(), 0.0];
        let seed = self.options.seed ^ 0x9175;
        let mount = ((MOUNT_INDEX - 1.0) / (MOUNT_INDEX + 1.0)).powi(2) as f32;
        (0..self.top.len())
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let material = usize::from(self.top_material[at]);
                let phase = &self.block.materials[material].phase;
                let x = (at % self.columns) as f64 * self.step_um;
                let y = (at / self.columns) as f64 * self.step_um;
                if phase.inside.pits > 0.0 {
                    // Angular holes, crowded in brittle patches, small ones everywhere.
                    let patch = fractal([x / 260.0, y / 260.0, 0.5], 2, seed);
                    let large = fractal([x / 34.0, y / 34.0, 0.5], 3, seed ^ 1);
                    let small = noise([x / 7.0, y / 7.0, 0.5], seed ^ 2);
                    if large + 0.75 * patch > 1.12 - 0.80 * phase.inside.pits
                        || small + 0.25 * patch > 0.92 - 0.35 * phase.inside.pits
                    {
                        return [0.12 * mount; 3];
                    }
                }
                // Hard and soft grains polish to different heights: a thin dark step.
                // The harder the contact, the wider the material torn from it.
                let torn = 1.2 + 6.0 * (fractal([x / 40.0, y / 40.0, 0.5], 3, seed ^ 3)).max(0.0);
                let reach = (torn / self.step_um).round().max(1.0) as usize;
                let step = [at + reach, at + reach * self.columns]
                    .iter()
                    .filter_map(|&n| self.top_material.get(n))
                    .any(|&other| {
                        self.block.materials[usize::from(other)].phase.mineral != phase.mineral
                    });
                let kept = if step { 0.12 } else { 1.0 };
                // Cracks are black here, whatever lines them.
                let open = (-7.0 * (self.dirt[at][1] - 0.12).max(0.0)).exp();
                // Bireflectance: the colour follows the axis of the crystal.
                let grain = &self.block.grains[self.top[at] as usize];
                let along = apply_inverse(&grain.rotation, vibration)[2].powi(2) as f32;
                let [across, axis] = colors[material];
                let polish = scratches(x, y, self.step_um, seed) * open;
                // Light that enters a translucent ore comes back coloured, from flaws inside.
                let glow = if self.block.materials[material].optics.is_some() {
                    smoothstep(0.42, 0.7, fractal([x / 24.0, y / 24.0, 0.5], 3, seed ^ 5)) as f32
                } else {
                    0.0
                };
                let inner = if across[0] > 0.1 { [0.10, 0.045, 0.012] } else { [0.02; 3] };
                std::array::from_fn(|c| {
                    let surface = across[c] + (axis[c] - across[c]) * along;
                    (surface * polish + glow * inner[c]) * kept
                })
            })
            .collect()
    }
}

/// Soft end of the tone curve.
fn shoulder(v: f64) -> f64 {
    const KNEE: f64 = 0.75;
    if v < KNEE {
        v
    } else {
        KNEE + (1.0 - KNEE) * (1.0 - (-(v - KNEE) / (1.0 - KNEE)).exp())
    }
}

/// Fine lines left by polishing: long, straight, in a few directions. 1 on a clean surface.
fn scratches(x: f64, y: f64, step_um: f64, seed: u64) -> f32 {
    const SPACING_UM: f64 = 260.0;
    let width = f64::max(0.9, step_um);
    let mut dark = 0.0;
    for k in 0..4u64 {
        let h = hash(seed ^ (0x5C0 + k));
        let (s, c) = (std::f64::consts::PI * unit(h)).sin_cos();
        let (across, along) = (c * x + s * y, c * y - s * x);
        let line = (across / SPACING_UM).floor();
        let own = hash_cell([line as i64, k as i64, 3], seed);
        let away = (across - (line + 0.1 + 0.8 * unit(own)) * SPACING_UM).abs();
        if away < width {
            let present = smoothstep(0.0, 0.3, noise([along / 900.0, unit(own) * 99.0, 0.5], own));
            dark += 0.22 * present * (1.0 - away / width) * (0.9 / width);
        }
    }
    (1.0 - dark).max(0.5) as f32
}

/// Colours too vivid for sRGB move towards grey until they fit, as in a photograph. Clipping each
/// channel would shift their hue.
fn into_gamut(rgb: [f64; 3]) -> [f64; 3] {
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
        let spectrum = Spectrum::new();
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
                thickness_um,
                angle: s.slow_angle as f32,
                n_slow: s.n_slow as f32,
                n_fast: s.n_fast as f32,
                density_slow: density(s.absorption_slow_per_mm).map(|v| v * thickness_um / 30.0),
                density_fast: density(s.absorption_fast_per_mm).map(|v| v * thickness_um / 30.0),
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
                    let fast = transmitted(&layers, &ratios, &spectrum, &optics);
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
