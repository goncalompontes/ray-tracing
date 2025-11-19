use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use std::io::Write;
use std::ops::{Deref, DerefMut};

pub type Color = Vec3;

fn linear_to_gamma(component: f64) -> f64 {
    if component > 0.0 {
        component.sqrt()
    } else {
        0.0
    }
}

pub trait WriteColor: Write {
    fn write_color(&mut self, color: &Color) -> std::io::Result<()>;
}

impl<T: Write> WriteColor for T {
    fn write_color(&mut self, color: &Color) -> std::io::Result<()> {
        let (r, g, b) = (color.x, color.y, color.z);

        let r = linear_to_gamma(r);
        let g = linear_to_gamma(g);
        let b = linear_to_gamma(b);

        const INTENSITY: Interval = Interval::new(0.0, 0.999);
        let rbyte = (INTENSITY.clamp(r) * 256.0) as i64;
        let gbyte = (INTENSITY.clamp(g) * 256.0) as i64;
        let bbyte = (INTENSITY.clamp(b) * 256.0) as i64;

        self.write_fmt(format_args!("{} {} {}\n", rbyte, gbyte, bbyte))
    }
}
