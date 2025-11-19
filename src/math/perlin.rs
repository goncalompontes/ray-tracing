use crate::renderer::ray::Point3;
use crate::math::vec3::Vec3;
use rand::random_range;

pub const POINT_COUNT: usize = 256;

pub struct Perlin<const N: usize = POINT_COUNT> {
    randvec: [Vec3; N],
    perm_x: [u32; N],
    perm_y: [u32; N],
    perm_z: [u32; N],
}

impl Perlin {
    pub fn new() -> Self {
        let randvec: [Vec3; POINT_COUNT] = (0..POINT_COUNT)
            .map(|_i| Vec3::random_range(-1.0, 1.0).unit_vector())
            .collect();

        let perm_x = Self::perlin_generate_perm();
        let perm_y = Self::perlin_generate_perm();
        let perm_z = Self::perlin_generate_perm();

        Self {
            randvec,
            perm_x,
            perm_y,
            perm_z,
        }
    }

    pub fn turb(&self, point: Point3, depth: i32) -> f64 {
        let mut accum = 0.0;
        let mut temp = point;
        let mut weight = 1.0;

        for i in 0..depth {
            accum += weight * self.noise(temp);
            weight *= 0.25;
            temp *= 2.0;
        };

        accum.abs()
    }

    pub fn noise(&self, point: Point3) -> f64 {
        let u = point.x - point.x.floor();
        let v = point.y - point.y.floor();
        let w = point.z - point.z.floor();

        let i = (point.x.floor() as i32 & 255) as usize;
        let j = (point.y.floor() as i32 & 255) as usize;
        let k = (point.z.floor() as i32 & 255) as usize;

        let mut c = [[[Vec3::ZERO; 2]; 2]; 2];

        for di in 0..2 {
            for dj in 0..2 {
                for dk in 0..2 {
                    c[di][dj][dk] = self.randvec[(self.perm_x[(i + di) & 255]
                        ^ self.perm_y[(j + dj) & 255]
                        ^ self.perm_z[(k + dk) & 255])
                        as usize];
                }
            }
        }

        Self::trilinear_interpolation(c, u, v, w)
    }

    fn trilinear_interpolation(c: [[[Vec3; 2]; 2]; 2], u: f64, v: f64, w: f64) -> f64 {
        let uu = u * u * (3.0 - 2.0 * u);
        let vv = v * v * (3.0 - 2.0 * v);
        let ww = w * w * (3.0 - 2.0 * w);
        let mut accum = 0.0;

        for i in 0..2 {
            let fi = i as f64;
            for j in 0..2 {
                let fj = j as f64;
                for k in 0..2 {
                    let fk = k as f64;
                    let weight_vec = Vec3::new(u - fi, v - fj, w - fk);
                    accum += (fi * uu + (1.0 - fi) * (1.0 - uu))
                        * (fj * vv + (1.0 - fj) * (1.0 - vv))
                        * (fk * ww + (1.0 - fk) * (1.0 - ww))
                        * c[i][j][k].dot(weight_vec);
                }
            }
        }

        accum
    }

    fn perlin_generate_perm() -> [u32; POINT_COUNT] {
        let mut perm = [0u32; POINT_COUNT];
        for i in 0..POINT_COUNT {
            perm[i] = i as u32;
        }
        Self::permutate(&mut perm);
        perm
    }

    fn permutate(perm: &mut [u32; POINT_COUNT]) {
        for i in (0..POINT_COUNT).rev() {
            let target = random_range(0..=i);
            let tmp = perm[i];
            perm[i] = perm[target];
            perm[target] = tmp;
        }
    }
}
