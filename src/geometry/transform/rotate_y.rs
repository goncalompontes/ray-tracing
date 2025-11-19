use crate::geometry::hit::HitRecord;
use crate::geometry::{Geometry, Hittable};
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::{Point3, Ray};

pub struct RotateY {
    geometry: Geometry,
    cos_theta: f64,
    sin_theta: f64,
    bounding_box: Aabb,
}

impl RotateY {
    pub fn new(geometry: Geometry, angle: f64) -> Self {
        let radians = angle.to_radians();
        let sin_theta = radians.sin();
        let cos_theta = radians.cos();
        let bounding_box = geometry.bounding_box();

        let mut min = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let x = i as f64 * bounding_box.x.max + (1 - i) as f64 * bounding_box.x.min;
                    let y = j as f64 * bounding_box.y.max + (1 - j) as f64 * bounding_box.y.min;
                    let z = k as f64 * bounding_box.z.max + (1 - k) as f64 * bounding_box.z.min;

                    let new_x = cos_theta * x + sin_theta * z;
                    let new_z = -sin_theta * x + cos_theta * z;

                    let tester_vec = Vec3::new(new_x, y, new_z);

                    for c in 0usize..2 {
                        min[c] = min[c].min(tester_vec[c]);
                        max[c] = max[c].max(tester_vec[c]);
                    }
                }
            }
        }

        let bounding_box = Aabb::from_bounds(min, max);

        Self {
            geometry,
            cos_theta,
            sin_theta,
            bounding_box,
        }
    }
}

impl Hittable for RotateY {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let origin = Point3::new(
            self.cos_theta * ray.origin.x - self.sin_theta * ray.origin.z,
            ray.origin.y,
            self.sin_theta * ray.origin.x + self.cos_theta * ray.origin.z,
        );

        let direction = Vec3::new(
            self.cos_theta * ray.direction.x - self.sin_theta * ray.direction.z,
            ray.direction.y,
            self.sin_theta * ray.direction.x + self.cos_theta * ray.direction.z,
        );

        let rotated_ray = Ray::new_at_time(origin, direction, ray.time);

        self.geometry.hit(&rotated_ray, interval).map(|mut hit| {
            let orig_x = hit.point.x;
            let orig_z = hit.point.z;

            hit.point.x = self.cos_theta * orig_x + self.sin_theta * orig_z;
            hit.point.z = -self.sin_theta * orig_x + self.cos_theta * orig_z;

            let norm_x = hit.normal.x;
            let norm_z = hit.normal.z;

            hit.normal.x = self.cos_theta * norm_x + self.sin_theta * norm_z;
            hit.normal.z = -self.sin_theta * norm_x + self.cos_theta * norm_z;

            hit
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}
