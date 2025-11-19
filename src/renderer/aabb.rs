use std::ops::Add;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::ray::{Point3, Ray};

#[derive(Default, Clone, Debug)]
pub struct Aabb {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}

impl Aabb {
    const EMPTY: Self = Self {
        x: Interval::EMPTY,
        y: Interval::EMPTY,
        z: Interval::EMPTY,
    };
    const UNIVERSE: Self = Self {
        x: Interval::UNIVERSE,
        y: Interval::UNIVERSE,
        z: Interval::UNIVERSE,
    };
    pub fn new(x: Interval, y: Interval, z: Interval) -> Aabb {
        let mut new = Self { x, y, z };
        new.pad_to_minimums();
        new
    }

    pub fn from_bounds(a: Point3, b: Point3) -> Aabb {
        let x = Interval::new(a.x.min(b.x), a.x.max(b.x));
        let y = Interval::new(a.y.min(b.y), a.y.max(b.y));
        let z = Interval::new(a.z.min(b.z), a.z.max(b.z));

        let mut new = Self { x, y, z };
        new.pad_to_minimums();
        new
    }

    pub fn surrounding(&self, b: &Aabb) -> Aabb {
        let x = Interval::surrouding(&self.x, &b.x);
        let y = Interval::surrouding(&self.y, &b.y);
        let z = Interval::surrouding(&self.z, &b.z);
        Aabb { x, y, z }
    }

    pub fn axis_interval(&self, n: u64) -> Interval {
        if n == 1 {
            return self.y;
        }
        if n == 2 {
            return self.z;
        }
        self.x
    }

    pub fn longest_axis(&self) -> u64 {
        if self.x.size() > self.y.size() {
            if self.x.size() > self.z.size() {
                return 0;
            }
            2
        } else {
            if self.y.size() > self.z.size() {
                return 1;
            }
            2
        }
    }

    pub fn hit(&self, ray: &Ray, mut interval: Interval) -> bool {
        for axis in 0u64..2 {
            let ax = self.axis_interval(axis);
            let adinv = 1.0 / ray.direction[axis as usize];

            let t0 = (ax.min - ray.origin[axis as usize]) * adinv;
            let t1 = (ax.max - ray.origin[axis as usize]) * adinv;

            if t0 < t1 {
                if t0 > interval.min {
                    interval.min = t0;
                }
                if t1 < interval.max {
                    interval.max = t1;
                }
            } else {
                if t1 > interval.min {
                    interval.min = t1;
                }
                if t0 < interval.max {
                    interval.max = t0;
                }
            }

            if interval.max <= interval.min {
                return false;
            }
        }
        true
    }

    fn pad_to_minimums(&mut self) {
        let delta = 0.0001;
        if self.x.size() < delta {
            self.x.expand(delta);
        }
        if self.y.size() < delta {
            self.y.expand(delta);
        }
        if self.z.size() < delta {
            self.z.expand(delta);
        }
    }
}

impl Add<Vec3> for Aabb {
    type Output = Aabb;

    fn add(self, rhs: Vec3) -> Self::Output {
        Aabb::new(self.x + rhs.x, self.y + rhs.x, self.z + rhs.z)
    }
}

impl Add<Aabb> for Vec3 {
    type Output = Aabb;
    fn add(self, rhs: Aabb) -> Self::Output {
        rhs + self
    }
}
