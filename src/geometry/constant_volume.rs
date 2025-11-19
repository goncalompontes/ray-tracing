use rand::random_range;
use crate::geometry::{Geometry, Hittable};
use crate::geometry::hit::HitRecord;
use crate::material::{Isotropic, Material, ScatterableExt};
use crate::math::color::Color;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::Ray;
use crate::texture::Texture;

pub struct ConstantVolume {
    boundary: Geometry,
    neg_inv_density: f64,
    phase_function: Material,
}

impl ConstantVolume {
    pub fn new(boundary: Geometry, density: f64, texture: Texture) -> Self {
        Self {
            boundary,
            neg_inv_density: -1.0 / density,
            phase_function: Isotropic::new(texture).into_mat()
        }
    }

    pub fn solid(boundary: Geometry, density: f64, color: Color) -> Self {
        Self {
            boundary,
            neg_inv_density: -1.0 / density,
            phase_function: Isotropic::solid(color).into_mat()
        }
    }
}

impl Hittable for ConstantVolume {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let mut hit1 = self.boundary.hit(ray, Interval::UNIVERSE)?;
        let mut hit2 = self.boundary.hit(ray, Interval::new(hit1.root + 0.0001, f64::INFINITY))?;

        hit1.root = hit1.root.max(interval.min);
        hit2.root = hit2.root.min(interval.max);

        if hit1.root >= hit2.root {
            return None;
        }

        if hit1.root < 0.0 {
            hit1.root = 0.0;
        }

        let ray_length = ray.direction.length();
        let distance_inside_boundary = (hit2.root - hit1.root) * ray_length;
        let hit_distance = self.neg_inv_density * random_range(0.0f64..1.0).ln();

        if hit_distance > distance_inside_boundary {
            return None;
        }

        let root = hit1.root + hit_distance / ray_length;
        let point = ray.at(root);
        let normal = Vec3::new(1.0, 0.0, 0.0);
        let front_face = true;
        let mat = self.phase_function.clone();

        Some(HitRecord {
            point,
            normal,
            root,
            front_face,
            mat,
            u: 0.0,
            v: 0.0,
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.boundary.bounding_box()
    }
}