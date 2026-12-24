//! Spectrum to sRGB.

use crate::cie;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Illuminant {
    D65,
    A,
}

/// Turns transmitted or reflected spectra into sRGB, white-balanced so that an empty field is white.
#[derive(Clone, Debug)]
pub struct Colorimeter {
    /// Linear RGB contributed by each wavelength.
    weights: Vec<[f64; 3]>,
}

pub fn wavelengths() -> impl Iterator<Item = f64> {
    (0..cie::COUNT).map(|i| cie::START_NM + cie::STEP_NM * i as f64)
}

impl Colorimeter {
    pub fn new(illuminant: Illuminant) -> Self {
        let light = match illuminant {
            Illuminant::D65 => &cie::ILLUMINANT_D65,
            Illuminant::A => &cie::ILLUMINANT_A,
        };
        let mut weights: Vec<[f64; 3]> = (0..cie::COUNT)
            .map(|i| {
                let [x, y, z] = [cie::X_BAR[i], cie::Y_BAR[i], cie::Z_BAR[i]].map(|v| v * light[i]);
                // IEC 61966-2-1, XYZ to linear sRGB.
                [
                    3.2406 * x - 1.5372 * y - 0.4986 * z,
                    -0.9689 * x + 1.8758 * y + 0.0415 * z,
                    0.0557 * x - 0.2040 * y + 1.0570 * z,
                ]
            })
            .collect();
        let mut white = [0.0; 3];
        for w in &weights {
            for c in 0..3 {
                white[c] += w[c];
            }
        }
        for w in &mut weights {
            for c in 0..3 {
                w[c] /= white[c];
            }
        }
        Self { weights }
    }

    /// Linear RGB weight of each wavelength; every column sums to 1.
    pub fn weights(&self) -> &[[f64; 3]] {
        &self.weights
    }

    /// Linear RGB of a spectrum sampled at [`wavelengths`]. Can leave 0..1 for saturated colours.
    pub fn linear_rgb(&self, spectrum: impl IntoIterator<Item = f64>) -> [f64; 3] {
        let mut rgb = [0.0; 3];
        for (w, s) in self.weights.iter().zip(spectrum) {
            for c in 0..3 {
                rgb[c] += w[c] * s;
            }
        }
        rgb
    }
}

/// Clips to the display gamut and applies the sRGB curve.
pub fn encode_srgb(linear: [f64; 3]) -> [f64; 3] {
    linear.map(|v| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
    })
}

pub fn decode_srgb(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
