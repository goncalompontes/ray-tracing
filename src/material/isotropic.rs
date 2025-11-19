use crate::geometry::hit::HitRecord;
use crate::material::{Material, Scatter, Surface};
use crate::math::color::Color;
use crate::math::vec3::Vec3;
use crate::renderer::ray::Ray;
use crate::texture::{Solid, Texture, TextureExt};

pub struct Isotropic {
    texture: Texture,
}

impl Isotropic {
    pub fn new(texture: Texture) -> Self {
        Self { texture }
    }

    pub fn solid(albedo: Color) -> Self {
        Self::new(Solid::new(albedo).into_tex())
    }
}

impl Surface for Isotropic {
    fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<Scatter> {
        let scattered_ray = Ray::new_at_time(hit.point, Vec3::random_unit_vector(), ray.time);
        let attenuation = self.texture.value(hit.u, hit.v, hit.point);
        Some(Scatter {
            attenuation,
            scattered_ray,
        })
    }
}