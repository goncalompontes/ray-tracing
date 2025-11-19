mod solid;
mod checker;
mod image;
mod noise;

use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use crate::math::color::Color;
use crate::renderer::ray::Point3;

pub use solid::*;
pub use checker::*;
pub use image::*;
pub use noise::*;

#[derive(Clone)]
pub struct Texture(Arc<dyn Sampleable>);

impl Deref for Texture {
    type Target = Arc<dyn Sampleable>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Texture {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub trait Sampleable: Send + Sync + 'static {
    fn value(&self, u: f64, v: f64, point: Point3) ->
                                                Color;
}

pub trait TextureExt {
    fn into_tex(self) -> Texture;
}

impl<T: Sampleable> TextureExt for T {
    fn into_tex(self) -> Texture {
        Texture(Arc::new(self))
    }
}