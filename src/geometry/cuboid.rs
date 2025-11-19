use crate::geometry::hit::HitRecord;
use crate::geometry::{Geometry, Hittable, HittableExt};
use crate::geometry::quad::Quad;
use crate::material::Material;
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::aabb::Aabb;
use crate::renderer::ray::{Point3, Ray};
use crate::renderer::scene::Scene;

pub struct Cuboid {
    scene: Scene
}

impl Cuboid {
    pub fn new(a: Point3, b: Point3, mat: Material) -> Self {
        let min = Point3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z));
        let max = Point3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z));

        let dx = Vec3::new(max.x - min.x, 0.0, 0.0);
        let dy = Vec3::new(0.0, max.y - min.y, 0.0);
        let dz = Vec3::new(0.0, 0.0, max.z - min.z);

        let mut scene = Scene::new();

        scene.add(Quad::new(Point3::new(min.x, min.y, max.z), dx, dy, mat.clone()).into_geo());
        scene.add(Quad::new(Point3::new(max.x, min.y, max.z), -dz, dy, mat.clone()).into_geo());
        scene.add(Quad::new(Point3::new(max.x, min.y, min.z), -dx, dy, mat.clone()).into_geo());
        scene.add(Quad::new(Point3::new(min.x, min.y, min.z), dz, dy, mat.clone()).into_geo());
        scene.add(Quad::new(Point3::new(min.x, max.y, max.z), dx, -dz, mat.clone()).into_geo());
        scene.add(Quad::new(Point3::new(min.x, min.y, min.z), dx, dz, mat.clone()).into_geo());

        Self {
            scene,
        }
    }
}

impl Hittable for Cuboid {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        self.scene.hit(ray, interval)
    }

    fn bounding_box(&self) -> Aabb {
        self.scene.bounding_box()
    }
}