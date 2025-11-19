use crate::math::color::Color;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::scene::Scene;

pub type Point3 = Vec3;

#[derive(Debug)]
pub struct Ray {
    pub origin: Point3,
    pub direction: Vec3,
    pub time: f64,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Self {
        Self::new_at_time(origin, direction, 0.0)
    }

    pub fn new_at_time(origin: Point3, direction: Vec3, time: f64) -> Self {
        Self {
            origin,
            direction,
            time,
        }
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.origin + self.direction * t
    }

    pub fn color(&self, world: &Scene) -> Color {
        match world.hit(&self, Interval::POSITIVE) {
            None => {
                let unit_direction = self.direction.unit_vector();
                let a = 0.5 * (unit_direction.y + 1.0);
                Vec3::new(1.0, 1.0, 1.0) * (1.0 - a) + Vec3::new(0.5, 0.7, 1.0) * a
            }
            Some(hit) => ((hit.normal + Vec3::new(1.0, 1.0, 1.0)) * 0.5).into(),
        }
    }

    pub fn hit_sphere(&self, center: Point3, radius: f64) -> Option<f64> {
        let oc = center - self.origin;
        let a = self.direction.length_squared();
        let h = self.direction.dot(oc);
        let c = oc.length_squared() - radius * radius;

        let discriminant = h * h - a * c;

        if discriminant < 0. {
            None
        } else {
            Some(h - discriminant.sqrt() / a)
        }
    }
}
