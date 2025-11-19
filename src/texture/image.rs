use std::path::{Path, PathBuf};
use crate::math::color::Color;
use crate::math::interval::Interval;
use crate::renderer::ray::Point3;
use crate::texture::{Sampleable, Texture};
use image::{DynamicImage, GenericImageView};

pub struct Image {
    image: DynamicImage,
}

impl Image {
    pub fn new(filename: &str) -> Result<Self, image::ImageError> {
        let mut path = PathBuf::new();
        path.push("./assets/textures/");
        path.push(filename);
        let image = image::open(path)?;
        Ok(Self { image })
    }
}

impl Sampleable for Image {
    fn value(&self, u: f64, v: f64, point: Point3) -> Color {

        if self.image.height() <= 0 {
            return Color::new(0.0, 1.0, 1.0);
        }

        let u = Interval::new(0.0, 1.0).clamp(u);
        let v = Interval::new(0.0, 1.0).clamp(v);

        let i = (u * (self.image.width() - 1) as f64) as u32;
        let j = (v * (self.image.height() - 1) as f64) as u32;
        let pixel = self.image.get_pixel(i, j);

        let color_scale = 1.0 / 255.0;
        Color::new(
            pixel[0] as f64 * color_scale,
            pixel[1] as f64 * color_scale,
            pixel[2] as f64 * color_scale,
        )
    }
}
