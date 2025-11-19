use crate::math::color::Color;
use crate::renderer::ray::Point3;
use crate::texture::solid::Solid;
use crate::texture::{Sampleable, Texture, TextureExt};
use std::sync::Arc;

pub struct Checker {
    inv_scale: f64,
    even: Texture,
    odd: Texture,
}

impl Checker {
    pub fn new(scale: f64, odd: Texture, even: Texture) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            odd,
            even,
        }
    }

    pub fn solid(scale: f64, odd: Color, even: Color) -> Self {
        Self::new(
            scale,
            Solid::new(odd).into_tex(),
            Solid::new(even).into_tex(),
        )
    }
}

impl Sampleable for Checker {
    fn value(&self, u: f64, v: f64, point: Point3) -> Color {
        let x = (point.x * self.inv_scale).floor() as i64;
        let y = (point.y * self.inv_scale).floor() as i64;
        let z = (point.z * self.inv_scale).floor() as i64;

        let is_even = (x + y + z) % 2 == 0;

        is_even
            .then_some(self.even.value(u, v, point))
            .unwrap_or(self.odd.value(u, v, point))
    }
}
