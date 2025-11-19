use std::cmp::Ordering;
use crate::material::Material;
use crate::math::vec3::Vec3;
use crate::renderer::ray::{Point3, Ray};

pub struct HitRecord {
    pub point: Point3,
    pub normal: Vec3,
    pub root: f64,
    pub front_face: bool,
    pub mat: Material,
    pub u: f64,
    pub v: f64,
}

impl HitRecord {
    pub fn get_normal(ray_direction: Vec3, outward_normal: Vec3) -> (bool, Vec3) {
        let front_face = ray_direction.dot(outward_normal) < 0.;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        (front_face, normal)
    }
}

impl PartialEq<Self> for HitRecord {
    fn eq(&self, other: &Self) -> bool {
        self.point == other.point && self.normal == other.normal && self.root == other.root
    }
}

impl PartialOrd for HitRecord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.root.partial_cmp(&other.root)
    }
}