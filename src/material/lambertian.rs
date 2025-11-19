use crate::math::color::Color;
use crate::material::{Scatter, Surface};
use crate::renderer::ray::Ray;
use crate::texture::{Solid, Texture, TextureExt};
use crate::math::vec3::Vec3;
use std::sync::Arc;
use crate::geometry::hit::HitRecord;

pub struct Lambertian {
    pub texture: Texture,
}

impl Surface for Lambertian {
    fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<Scatter> {
        let mut scatter_direction = hit.normal + Vec3::random_unit_vector();

        if scatter_direction.near_zero() {
            scatter_direction = hit.normal;
        }

        let scattered = Ray::new_at_time(hit.point, scatter_direction, ray.time);
        let attenuation = self.texture.value(hit.u, hit.v, hit.point);
        Some(Scatter::new(attenuation, scattered))
    }
}

impl Lambertian {
    pub fn new(texture: Texture) -> Self {
        Self { texture }
    }

    pub fn solid(albedo: Color) -> Self {
        Self::new(Solid::new(albedo).into_tex())
    }
}
