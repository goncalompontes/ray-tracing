use std::ops::Add;

#[derive(Copy, Clone, Default, Debug)]
pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    pub const EMPTY: Self = Self {
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
    };
    pub const UNIVERSE: Self = Self {
        min: f64::NEG_INFINITY,
        max: f64::INFINITY,
    };
    pub const POSITIVE: Self = Self {
        min: 0.0,
        max: f64::INFINITY,
    };
    pub const NEGATIVE: Self = Self {
        min: f64::NEG_INFINITY,
        max: 0.0,
    };

    pub const fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    pub fn empty() -> Self {
        Self::new(f64::INFINITY, f64::NEG_INFINITY)
    }

    pub fn size(&self) -> f64 {
        self.max - self.min
    }

    pub fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    pub fn clamp(&self, x: f64) -> f64 {
        x.max(self.min).min(self.max)
    }

    pub fn expand(&self, delta: f64) -> Interval {
        let padding = delta/2.0;
        Interval::new(self.min - padding, self.max + padding)
    }

    pub fn surrouding(a: &Interval, b: &Interval) -> Interval {
        let min = a.min.min(b.min);
        let max = a.max.max(b.max);
        Interval::new(min, max)
    }
}

impl Add<f64> for Interval {
    type Output = Interval;

    fn add(self, rhs: f64) -> Self::Output {
        Interval::new(self.min + rhs, self.max + rhs)
    }
}

impl Add<Interval> for f64 {
    type Output = Interval;
    fn add(self, rhs: Interval) -> Self::Output {
        rhs + self
    }
}