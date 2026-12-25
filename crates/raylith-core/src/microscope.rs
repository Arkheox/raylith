//! Polarizer, crystal on a rotating stage, optional accessory plate, analyzer.

use std::ops::{Add, Mul};

use rayon::prelude::*;

use crate::color::{encode_srgb, wavelengths, Colorimeter, Illuminant};
use crate::math::{mul, rotation};
use crate::optics::{band_mix, Bands, Orientation, Section, Transparent};
use crate::render::into_gamut;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub fn polar(amplitude: f64, phase: f64) -> Self {
        let (s, c) = phase.sin_cos();
        Self { re: amplitude * c, im: amplitude * s }
    }
    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self { re: self.re + o.re, im: self.im + o.im }
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}

impl Mul<f64> for Complex {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self { re: self.re * k, im: self.im * k }
    }
}

/// Jones vector (x, y) after a plate with transmissions `slow` and `fast`, slow axis at `angle`.
pub(crate) fn through_plate(
    field: [Complex; 2],
    angle: f64,
    slow: Complex,
    fast: Complex,
) -> [Complex; 2] {
    let (s, c) = angle.sin_cos();
    let along_slow = (field[0] * c + field[1] * s) * slow;
    let along_fast = (field[0] * -s + field[1] * c) * fast;
    [along_slow * c + along_fast * -s, along_slow * s + along_fast * c]
}

/// sRGB colours (0..1) of linear ones, as an ideal camera gives them.
pub fn developed(linear: &[[f64; 3]]) -> Vec<[f64; 3]> {
    linear.iter().map(|&rgb| encode_srgb(into_gamut(rgb))).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Analyzer {
    /// Plane-polarized light.
    Out,
    /// Offset in degrees from the crossed position (0 = crossed polars).
    Crossed { offset_deg: f64 },
}

#[derive(Clone, Debug)]
pub struct Microscope {
    pub analyzer: Analyzer,
    /// Retardation of the accessory plate, slow axis at 45 degrees (530 for a lambda plate).
    pub plate_nm: Option<f64>,
    colorimeter: Colorimeter,
}

impl Microscope {
    pub fn new(analyzer: Analyzer, plate_nm: Option<f64>, illuminant: Illuminant) -> Self {
        Self { analyzer, plate_nm, colorimeter: Colorimeter::new(illuminant) }
    }

    /// Transmitted fraction of the light leaving the polarizer.
    /// Surface reflections are ignored: a mounted section loses little light there.
    pub fn intensity(
        &self,
        section: &Section,
        thickness_um: f64,
        stage_deg: f64,
        wavelength_nm: f64,
    ) -> f64 {
        let tau = std::f64::consts::TAU;
        let amplitude = |mu_per_mm: Bands| {
            (-0.5 * band_mix(mu_per_mm, wavelength_nm) * thickness_um * 1e-3).exp()
        };
        let retardation_nm = section.birefringence() * thickness_um * 1e3;
        let input = [Complex { re: 1.0, im: 0.0 }, Complex { re: 0.0, im: 0.0 }];
        let mut field = through_plate(
            input,
            section.slow_angle + stage_deg.to_radians(),
            Complex::polar(
                amplitude(section.absorption_slow_per_mm),
                tau * retardation_nm / wavelength_nm,
            ),
            Complex::polar(amplitude(section.absorption_fast_per_mm), 0.0),
        );
        if let Some(plate_nm) = self.plate_nm {
            field = through_plate(
                field,
                std::f64::consts::FRAC_PI_4,
                Complex::polar(1.0, tau * plate_nm / wavelength_nm),
                Complex::polar(1.0, 0.0),
            );
        }
        match self.analyzer {
            Analyzer::Out => field[0].norm_sqr() + field[1].norm_sqr(),
            Analyzer::Crossed { offset_deg } => {
                let (s, c) = offset_deg.to_radians().sin_cos();
                (field[0] * -s + field[1] * c).norm_sqr()
            }
        }
    }

    /// sRGB colour (0..1) of a crystal at each stage angle.
    pub fn colors(
        &self,
        mineral: &Transparent,
        orientation: &Orientation,
        thickness_um: f64,
        stage_deg: &[f64],
    ) -> Vec<[f64; 3]> {
        let sections: Vec<(f64, Section)> = if mineral.is_dispersive() {
            wavelengths().map(|l| (l, Section::new(mineral, orientation, l))).collect()
        } else {
            let section = Section::new(mineral, orientation, 589.3);
            wavelengths().map(|l| (l, section)).collect()
        };
        stage_deg
            .par_iter()
            .map(|&angle| {
                let spectrum =
                    sections.iter().map(|(l, s)| self.intensity(s, thickness_um, angle, *l));
                encode_srgb(self.colorimeter.linear_rgb(spectrum))
            })
            .collect()
    }

    /// Interference figure: what the back of the objective shows in convergent light. Each point of the
    /// disc is one direction, from the light path at the centre to `aperture` (sine of the angle in
    /// air) at the edge. Linear colours, `size` by `size`, black outside the disc: see [`developed`].
    #[allow(clippy::too_many_arguments)]
    pub fn figure(
        &self,
        mineral: &Transparent,
        orientation: &Orientation,
        thickness_um: f64,
        stage_deg: f64,
        aperture: f64,
        size: usize,
        exposure: f64,
    ) -> Vec<[f64; 3]> {
        let turned = mul(&rotation([0.0, 0.0, 1.0], stage_deg.to_radians()), &orientation.0);
        let index = mineral.principal_indices(589.3)[1];
        (0..size * size)
            .into_par_iter()
            .map(|at| {
                let place = |k: usize| (2 * k + 1) as f64 / size as f64 - 1.0;
                let (x, y) = (place(at % size), place(at / size));
                let radius = x.hypot(y);
                if radius > 1.0 {
                    return [0.0; 3];
                }
                // Rays bend when they enter the crystal.
                let angle = (radius * aperture / index).asin();
                let tilted = if radius > 0.0 {
                    // The objective carries each ray, with its vibration, to the vertical.
                    let axis = [-y / radius, x / radius, 0.0];
                    Orientation(mul(&rotation(axis, -angle), &turned))
                } else {
                    Orientation(turned)
                };
                let path_um = thickness_um / angle.cos();
                let fixed = Section::new(mineral, &tilted, 589.3);
                let spectrum = wavelengths().map(|l| {
                    let section = if mineral.is_dispersive() {
                        Section::new(mineral, &tilted, l)
                    } else {
                        fixed
                    };
                    self.intensity(&section, path_um, 0.0, l)
                });
                self.colorimeter.linear_rgb(spectrum).map(|v| v * exposure)
            })
            .collect()
    }

    /// sRGB colour between crossed polars, at 45 degrees, for a given retardation.
    pub fn interference_color(&self, retardation_nm: f64) -> [f64; 3] {
        let spectrum =
            wavelengths().map(|l| (std::f64::consts::PI * retardation_nm / l).sin().powi(2));
        encode_srgb(self.colorimeter.linear_rgb(spectrum))
    }
}
