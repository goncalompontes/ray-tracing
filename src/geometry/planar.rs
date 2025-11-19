use crate::geometry::hit::HitRecord;
use crate::geometry::Hittable;
use crate::material::Material;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::{Point3, Ray};

pub struct Planar<T: Shape> {
    q: Point3,
    u: Vec3,
    v: Vec3,
    d: f64,
    w: Vec3,
    normal: Vec3,
    bounding_box: Aabb,
    mat: Material,
    shape: T
}

impl<T: Shape> Planar<T> {
    pub fn new(q: Point3, u: Vec3, v: Vec3, material: Material, shape: T) -> Self {
        let n = u.cross(v);
        let normal = n.unit_vector();
        let d = normal.dot(q);
        let w = n / n.dot(n);

        Self {
            q,
            u,
            v,
            normal,
            d,
            bounding_box: Self::compute_bounding_box(q, u, v),
            mat: material,
            w,
            shape
        }
    }

    fn compute_bounding_box(q: Point3, u: Vec3, v: Vec3) -> Aabb {
        let bbox_diagonal1 = Aabb::from_bounds(q, q + u + v);
        let bbox_diagonal2 = Aabb::from_bounds(q + u, q + v);

        Aabb::surrounding(&bbox_diagonal1, &bbox_diagonal2)
    }
}

impl<T: Shape + Send + Sync + 'static> Hittable for Planar<T> {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);

        if denom.abs() < 1e-8 {
            return None;
        }

        let root = (self.d - self.normal.dot(ray.origin)) / denom;
        if !interval.contains(root) {
            return None;
        }

        let point = ray.at(root);
        let p = point - self.q;
        let u = self.w.dot(p.cross(self.v));
        let v = self.w.dot(self.u.cross(p));

        if !self.shape.is_interior(u, v) {
            return None;
        }

        let (front_face, normal) = HitRecord::get_normal(ray.direction, self.normal);

        Some(HitRecord {
            point,
            normal,
            root,
            front_face,
            mat: self.mat.clone(),
            u,
            v,
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}

pub trait Shape {
    fn is_interior(&self, alpha: f64, beta: f64) -> bool;
}