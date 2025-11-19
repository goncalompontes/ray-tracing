use crate::math::color::Color;
use crate::math::perlin::Perlin;
use crate::renderer::ray::Point3;
use crate::texture::{Sampleable, Texture};

pub struct Noise {
    noise: Perlin,
    scale: f64,
    // Turbulence parameters
    turbulence_depth: i32,
    // Color modulation
    color: Color,
    // Frequency and amplitude
    frequency: f64,
    amplitude: f64,
    // Octaves for fractal noise
    octaves: i32,
    persistence: f64,  // How much each octave contributes (typically 0.5)
    lacunarity: f64,   // Frequency multiplier per octave (typically 2.0)
}

impl Noise {
    pub fn new(scale: f64) -> Self {
        Self {
            scale,
            noise: Perlin::new(),
            turbulence_depth: 7,
            color: Color::new(1.0, 1.0, 1.0),
            frequency: 1.0,
            amplitude: 1.0,
            octaves: 1,
            persistence: 0.5,
            lacunarity: 2.0,
        }
    }

    // Builder methods for easy configuration
    pub fn with_turbulence_depth(mut self, depth: i32) -> Self {
        self.turbulence_depth = depth;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn with_frequency(mut self, frequency: f64) -> Self {
        self.frequency = frequency;
        self
    }

    pub fn with_amplitude(mut self, amplitude: f64) -> Self {
        self.amplitude = amplitude;
        self
    }

    pub fn with_octaves(mut self, octaves: i32, persistence: f64, lacunarity: f64) -> Self {
        self.octaves = octaves;
        self.persistence = persistence;
        self.lacunarity = lacunarity;
        self
    }

    // Different noise patterns
    fn fractal_noise(&self, point: Point3) -> f64 {
        let mut total = 0.0;
        let mut frequency = self.frequency;
        let mut amplitude = self.amplitude;
        let mut max_value = 0.0;

        for _ in 0..self.octaves {
            total += self.noise.noise(point * frequency) * amplitude;
            max_value += amplitude;
            amplitude *= self.persistence;
            frequency *= self.lacunarity;
        }

        total / max_value
    }

    fn turbulence(&self, point: Point3) -> f64 {
        self.noise.turb(point * self.frequency, self.turbulence_depth) * self.amplitude
    }

    fn marble_pattern(&self, point: Point3) -> f64 {
        // Creates marble-like veins
        (self.scale * point.z + 10.0 * self.turbulence(point)).sin() * 0.5 + 0.5
    }

    fn wood_pattern(&self, point: Point3) -> f64 {
        // Creates wood grain rings
        let grain = (point.x * point.x + point.z * point.z).sqrt() * self.scale;
        (grain + self.turbulence(point) * 10.0).sin() * 0.5 + 0.5
    }
}

// Enum for different noise types
pub enum NoiseType {
    Basic,
    Turbulence,
    Fractal,
    Marble,
    Wood,
}

pub struct ConfigurableNoise {
    noise: Perlin,
    scale: f64,
    noise_type: NoiseType,
    turbulence_depth: i32,
    color: Color,
    frequency: f64,
    amplitude: f64,
    octaves: i32,
    persistence: f64,
    lacunarity: f64,
}

impl ConfigurableNoise {
    pub fn new(scale: f64, noise_type: NoiseType) -> Self {
        Self {
            scale,
            noise: Perlin::new(),
            noise_type,
            turbulence_depth: 7,
            color: Color::new(1.0, 1.0, 1.0),
            frequency: 1.0,
            amplitude: 1.0,
            octaves: 4,
            persistence: 0.5,
            lacunarity: 2.0,
        }
    }

    fn compute_noise(&self, point: Point3) -> f64 {
        match self.noise_type {
            NoiseType::Basic => {
                self.noise.noise(point * self.scale * self.frequency) * self.amplitude
            }
            NoiseType::Turbulence => {
                self.noise.turb(point * self.scale * self.frequency, self.turbulence_depth)
                    * self.amplitude
            }
            NoiseType::Fractal => {
                let mut total = 0.0;
                let mut freq = self.frequency;
                let mut amp = self.amplitude;
                let mut max_value = 0.0;

                for _ in 0..self.octaves {
                    total += self.noise.noise(point * self.scale * freq) * amp;
                    max_value += amp;
                    amp *= self.persistence;
                    freq *= self.lacunarity;
                }

                total / max_value
            }
            NoiseType::Marble => {
                let turb = self.noise.turb(point * self.frequency, self.turbulence_depth);
                (self.scale * point.z + 10.0 * turb).sin() * 0.5 + 0.5
            }
            NoiseType::Wood => {
                let grain = (point.x * point.x + point.z * point.z).sqrt() * self.scale;
                let turb = self.noise.turb(point * self.frequency, self.turbulence_depth);
                (grain + turb * 10.0).sin() * 0.5 + 0.5
            }
        }
    }
}

impl Sampleable for Noise {
    fn value(&self, u: f64, v: f64, point: Point3) -> Color {
        // Choose which pattern to use
        let noise_value = self.turbulence(point);

        // Apply color modulation
        self.color * noise_value
    }
}

impl Sampleable for ConfigurableNoise {
    fn value(&self, u: f64, v: f64, point: Point3) -> Color {
        let noise_value = self.compute_noise(point);
        self.color * noise_value
    }
}