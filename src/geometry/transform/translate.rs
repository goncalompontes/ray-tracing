use crate::geometry::hit::HitRecord;
use crate::geometry::{Geometry, Hittable};
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::Ray;

pub struct Translate {
    offset: Vec3,
    geometry: Geometry,
    bounding_box: Aabb,
}

impl Translate {
    pub fn new(geometry: Geometry, offset: Vec3) -> Self {
        let bounding_box = geometry.bounding_box() + offset;
        Self {
            offset,
            geometry,
            bounding_box,
        }
    }
}

impl Hittable for Translate {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let offset_ray = Ray::new_at_time(ray.origin - self.offset, ray.direction, ray.time);

        self.geometry.hit(&offset_ray, interval).map(|mut hit| {
            hit.point += self.offset;
            hit
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}
