use std::sync::Arc;
use crate::geometry::hit::HitRecord;
use crate::math::color::Color;
use crate::material::{Surface, Scatter};
use crate::renderer::ray::Ray;
use crate::texture::Texture;
use crate::math::vec3::Vec3;

pub struct Metal {
    texture: Texture,
    fuzz: f64,
}

impl Metal {
    pub fn new(texture: Texture, fuzz: f64) -> Self {
        Self { texture, fuzz }
    }
}

impl Surface for Metal {
    fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<Scatter> {
        let mut reflected = ray.direction.reflect(hit.normal);
        reflected = reflected.unit_vector() + (Vec3::random_unit_vector() * self.fuzz);
        let scattered = Ray::new_at_time(hit.point, reflected, ray.time);
        let attenuation = self.texture.value(hit.u, hit.v, hit.point);
        if scattered.direction.dot(hit.normal) > 0. {
            Some(Scatter::new(attenuation, scattered))
        } else {
            None
        }
    }
}