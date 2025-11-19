use rand::random_range;
use crate::geometry::hit::HitRecord;
use crate::math::color::Color;
use crate::material::{Scatter, Surface};
use crate::renderer::ray::Ray;
use crate::texture::Texture;

pub struct Dieletric {
    texture: Texture,
    refractive_index: f64,
}

impl Dieletric {
    pub fn new(texture: Texture, refractive_index: f64) -> Self {
        Self { texture, refractive_index }
    }

    fn reflectance(cosine: f64, ref_idx: f64) -> f64 {
        let r0 = (1.0 - ref_idx) / (1.0 + ref_idx);
        let r0 = r0 * r0;
        r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
    }
}

impl Surface for Dieletric {
    fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<Scatter> {
        let attenuation = self.texture.value(hit.u, hit.v, hit.point);
        let ri = if hit.front_face { 1.0 / self.refractive_index } else { self.refractive_index };

        let unit_direction = ray.direction.unit_vector();
        let cos_theta = hit.normal.dot(-unit_direction).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let direction = if ri * sin_theta > 1.0 || Self::reflectance(cos_theta, ri) > random_range(0.0..1.0) {
            unit_direction.reflect(hit.normal)
        } else {
            unit_direction.refract(hit.normal, ri)
        };

        let scattered = Ray::new_at_time(hit.point, direction, ray.time);
        Some(Scatter::new(attenuation, scattered))
    }
}


