use std::cmp::Ordering;
use crate::geometry::{Geometry, Hittable, HittableExt};
use crate::geometry::hit::HitRecord;
use crate::math::interval::Interval;
use crate::renderer::aabb::Aabb;
use crate::renderer::bvh::Bvh;
use crate::renderer::ray::Ray;

pub struct Scene {
    objects: Vec<Geometry>,
    bounding_box: Aabb
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            bounding_box: Default::default()
        }
    }

    pub fn add(&mut self, object: Geometry) {
        self.bounding_box = object.bounding_box().surrounding(&self.bounding_box);
        self.objects.push(object);
    }

    pub fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        self.objects
            .iter()
            .filter_map(|object| object.hit(ray, interval))
            .min_by(|a, b| a.root.partial_cmp(&b.root).unwrap_or(Ordering::Equal))
    }

    pub fn apply_bvh(mut self) -> Self {
        let mut scene = Scene::new();
        let node = Bvh::build(&mut self).into_geo();
        scene.add(node);
        scene
    }

    pub fn inner_ref(&self) -> &Vec<Geometry> {
        &self.objects
    }

    pub fn inner_mut(&mut self) -> &mut Vec<Geometry> {
        &mut self.objects
    }
}

impl Hittable for Scene {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        self.hit(ray, interval)
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}