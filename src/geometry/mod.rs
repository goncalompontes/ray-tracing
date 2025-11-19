use std::fmt::Debug;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use crate::geometry::hit::HitRecord;
use crate::math::interval::Interval;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::Ray;

pub mod sphere;
pub mod hit;
pub mod planar;
pub mod quad;
pub mod triangle;
pub mod disk;
pub mod transform;
pub mod cuboid;
pub mod constant_volume;

pub use transform::*;

#[derive(Clone)]
pub struct Geometry(Arc<dyn Hittable>);

impl Debug for Geometry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Geometry")
    }
}

impl Geometry {
    pub fn new(object: Arc<dyn Hittable>) -> Self {
        Self(object)
    }
}

impl Deref for Geometry {
    type Target = Arc<dyn Hittable>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Geometry {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T: Hittable> From<T> for Geometry {
    fn from(object: T) -> Self {
        Self(Arc::new(object))
    }
}

pub trait Hittable: Sync + Send + 'static {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord>;
    fn bounding_box(&self) -> Aabb;
}

pub trait HittableExt {
    fn into_geo(self) -> Geometry;
}

impl<T: Hittable> HittableExt for T {
    fn into_geo(self) -> Geometry {
        self.into()
    }
}

