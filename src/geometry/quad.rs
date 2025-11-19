use std::sync::Arc;
use crate::geometry::{Geometry, Hittable, HittableExt};
use crate::geometry::planar::{Planar, Shape};
use crate::material::Material;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::ray::Point3;

pub struct Quad;
impl Quad {
    pub fn new(q: Point3, u: Vec3, v: Vec3, material: Material) -> Planar<Self> {
        Planar::new(q, u, v, material, Quad)
    }
}

impl Shape for Quad {
    fn is_interior(&self, alpha: f64, beta: f64) -> bool {
        let unit_interval = Interval::new(0.0, 1.0);
        unit_interval.contains(alpha) && unit_interval.contains(beta)
    }
}
