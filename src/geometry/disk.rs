use crate::geometry::planar::{Planar, Shape};
use crate::material::Material;
use crate::math::vec3::Vec3;
use crate::renderer::ray::Point3;

pub struct Disk {
    radius: f64,
}

impl Disk {
    pub fn new(q: Point3, u: Vec3, v: Vec3, radius: f64, material: Material) -> Planar<Disk> {
        Planar::new(q, u, v, material, Disk { radius })
    }
}

impl Shape for Disk {
    fn is_interior(&self, alpha: f64, beta: f64) -> bool {
        (alpha * alpha + beta * beta).sqrt() <= self.radius
    }
}