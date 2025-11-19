mod lambertian;
mod metal;
mod dieletric;
mod diffuse;
mod isotropic;

use crate::math::color::Color;
use crate::renderer::ray::{Point3, Ray};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
pub use lambertian::*;
pub use metal::*;
pub use dieletric::*;
pub use diffuse::*;
pub use isotropic::*;
use crate::geometry::hit::HitRecord;

pub struct Scatter {
    attenuation: Color,
    scattered_ray: Ray,
}

impl Scatter {
    pub fn new(attenuation: Color, scattered_ray: Ray) -> Self {
        Self {
            attenuation,
            scattered_ray,
        }
    }

    pub fn attenuation(&self) -> Color {
        self.attenuation
    }

    pub fn scattered_ray(&self) -> &Ray {
        &self.scattered_ray
    }
}

#[derive(Clone)]
pub struct Material(Arc<dyn Surface>);
impl Material {
    pub fn new(mat: Arc<dyn Surface>) -> Self {
        Self(mat)
    }
}

impl Deref for Material {
    type Target = Arc<dyn Surface>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Material {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub trait Surface: Send + Sync + 'static {
    fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<Scatter> {
        None
    }

    fn emitted(&self, u: f64, v: f64, point: Point3) -> Color {
        Color::ZERO
    }
}

impl<T: Surface> From<T> for Material {
    fn from(mat: T) -> Self {
        Self(Arc::new(mat))
    }
}

pub trait ScatterableExt {
    fn into_mat(self) -> Material;
}

impl<T: Surface> ScatterableExt for T {
    fn into_mat(self) -> Material {
        self.into()
    }
}
