use crate::geometry::hit::HitRecord;
use crate::material::{Scatter, Surface};
use crate::math::color::Color;
use crate::renderer::ray::{Point3, Ray};
use crate::texture::{Solid, Texture, TextureExt};

pub struct Diffuse {
    texture: Texture
}

impl Diffuse {
    pub fn new(texture: Texture) -> Self {
        Self { texture }
    }

    pub fn solid(albedo: Color) -> Self {
        Self::new(Solid::new(albedo).into_tex())
    }
}

impl Surface for Diffuse {
    fn emitted(&self, u: f64, v: f64, point: Point3) -> Color {
        self.texture.value(u, v, point)
    }
}
