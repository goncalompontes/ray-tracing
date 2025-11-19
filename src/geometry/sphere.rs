use std::f64::consts::PI;
use std::sync::Arc;
use crate::geometry::hit::HitRecord;
use crate::geometry::Hittable;
use crate::renderer::aabb::Aabb;
use crate::math::interval::Interval;
use crate::material::{Material, Surface};
use crate::renderer::ray::{Point3, Ray};
use crate::math::vec3::Vec3;

pub struct Sphere {
    center: Ray,
    radius: f64,
    mat: Material,
    bounding_box: Aabb,
}

impl Sphere {
    pub fn new_static(center: Point3, radius: f64, mat: Material) -> Self {
        let rvec = Vec3::new(radius, radius, radius);
        let bounding_box = Aabb::from_bounds(center - rvec, center + rvec );
        Self {
            mat,
            center: Ray::new(center, Vec3::ZERO),
            radius: radius.max(0.0),
            bounding_box
        }
    }

    pub fn new_animated(from: Point3, to: Point3, radius: f64, mat: Material) -> Self {
        let center = Ray::new(from, to - from);
        let rvec = Vec3::new(radius, radius, radius);
        let box1 = Aabb::from_bounds(center.at(0.0) - rvec, center.at(0.0) + rvec);
        let box2 = Aabb::from_bounds(center.at(1.0) - rvec, center.at(1.0) + rvec);
        let bounding_box = Aabb::surrounding(&box1, &box2);
        Self {
            center,
            radius,
            mat,
            bounding_box,
        }
    }

    fn get_sphere_uv(&self, point: &Point3) -> (f64, f64) {
        let theta = (-point.y).clamp(-1.0, 1.0).acos();
        let phi = (-point.z).atan2(point.x) + PI;
        (phi / (2.0 * PI), theta / PI)
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let current_center = self.center.at(ray.time);
        let oc = current_center - ray.origin;
        let a = ray.direction.length_squared();
        let h = ray.direction.dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;

        if discriminant < 0. {
            return None;
        }

        let sqrt_discriminant = discriminant.sqrt();

        let mut root = (h - sqrt_discriminant) / a;
        if !interval.surrounds(root) {
            root = (h + sqrt_discriminant) / a;
            if !interval.surrounds(root) {
                return None;
            }
        }

        let point = ray.at(root);
        let outward_normal = (point - current_center) / self.radius;
        let front_face = ray.direction.dot(outward_normal) < 0.;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        let (u, v) = self.get_sphere_uv(&normal);

        Some(HitRecord {
            mat: self.mat.clone(),
            point,
            normal,
            root,
            front_face,
            u, v
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}
