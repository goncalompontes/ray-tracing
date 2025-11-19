use crate::geometry::planar::{Planar, Shape};
use crate::material::Material;
use crate::math::vec3::Vec3;
use crate::renderer::ray::Point3;

pub struct Triangle;
impl Triangle {
    pub fn new(q: Point3, u: Vec3, v: Vec3, mat: Material) -> Planar<Self> {
        Planar::new(q, u, v, mat, Triangle)
    }
}

impl Shape for Triangle {
    fn is_interior(&self, alpha: f64, beta: f64) -> bool {
        alpha > 0.0 && beta > 0.0 && (alpha + beta) < 1.0
    }
}