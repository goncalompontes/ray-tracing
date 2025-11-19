use crate::math::color::Color;
use crate::renderer::ray::Point3;
use crate::texture::Sampleable;

pub struct Solid {
    albedo: Color,
}

impl Solid {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }

    pub fn rgb(red: f64, green: f64, blue: f64) -> Self {
        Self::new(Color::new(red, green, blue))
    }
}

impl Sampleable for Solid {
    fn value(&self, u: f64, v: f64, p: Point3) -> Color {
        self.albedo
    }
}