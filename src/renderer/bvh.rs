use std::cmp::Ordering;
use rand::random_range;
use crate::geometry::{Geometry, Hittable};
use crate::geometry::hit::HitRecord;
use crate::renderer::aabb::Aabb;
use crate::math::interval::Interval;
use crate::renderer::ray::Ray;
use crate::renderer::scene::Scene;

#[derive(Debug, Clone)]
pub enum Bvh {
    Leaf(BvhLeaf),
    Node(Box<BvhNode>),
    None
}

#[derive(Debug, Clone)]
pub struct BvhLeaf {
    geometry: Geometry,
    bounding_box: Aabb,
}

#[derive(Debug, Clone)]
pub struct BvhNode {
    left: Bvh,
    right: Bvh,
    bounding_box: Aabb,
}

impl Bvh {
    pub fn build(objects: &mut Scene) -> Self {
        let mut objects = objects.inner_mut();
        if objects.is_empty() {
            return Bvh::None;
        }
        let len = objects.len();
        Self::new(&mut objects, 0, len)
    }

    fn new(objects: &mut Vec<Geometry>, start: usize, end: usize) -> Self {
        let mut bounding_box = Aabb::default();
        for index in start..end {
            bounding_box = bounding_box.surrounding(&objects[index].bounding_box());
        }

        let axis = bounding_box.longest_axis();

        let comparator = match axis {
            0 => Self::box_x_compare,
            1 => Self::box_y_compare,
            _ => Self::box_z_compare
        };

        let object_span = end - start;

        match object_span {
            1 => {
                // Single object - create a leaf
                Bvh::Leaf(BvhLeaf {
                    geometry: objects[start].clone(),
                    bounding_box,
                })
            }
            2 => {
                // Two objects - create a node with two leaves
                let left = BvhLeaf {
                    geometry: objects[start].clone(),
                    bounding_box: objects[start].bounding_box(),
                };
                let right = BvhLeaf {
                    geometry: objects[start + 1].clone(),
                    bounding_box: objects[start + 1].bounding_box(),
                };
                Bvh::Node(Box::new(BvhNode {
                    left: Bvh::Leaf(left),
                    right: Bvh::Leaf(right),
                    bounding_box,
                }))
            }
            _ => {
                // Multiple objects - recursively split
                objects[start..end].sort_by(|a, b| comparator(a, b));

                let mid = start + object_span / 2;
                let left = Self::new(objects, start, mid);
                let right = Self::new(objects, mid, end);

                Bvh::Node(Box::new(BvhNode {
                    left,
                    right,
                    bounding_box,
                }))
            }
        }
    }

    fn box_compare(a: &Geometry, b: &Geometry, axis_index: u64) -> Ordering {
        let a_axis_interval = a.bounding_box().axis_interval(axis_index);
        let b_axis_interval = b.bounding_box().axis_interval(axis_index);
        a_axis_interval.min.partial_cmp(&b_axis_interval.min).unwrap_or(Ordering::Equal)
    }

    fn box_x_compare(a: &Geometry, b: &Geometry) -> Ordering {
        Self::box_compare(a, b, 0)
    }

    fn box_y_compare(a: &Geometry, b: &Geometry) -> Ordering {
        Self::box_compare(a, b, 1)
    }

    fn box_z_compare(a: &Geometry, b: &Geometry) -> Ordering {
        Self::box_compare(a, b, 2)
    }
}

impl Hittable for Bvh {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        match self {
            Bvh::Leaf(leaf) => leaf.hit(ray, interval),
            Bvh::Node(node) => node.hit(ray, interval),
            Bvh::None => None,
        }
    }

    fn bounding_box(&self) -> Aabb {
        match self {
            Bvh::Leaf(leaf) => leaf.bounding_box.clone(),
            Bvh::Node(node) => node.bounding_box.clone(),
            Bvh::None => Aabb::default(),
        }
    }
}

impl Hittable for BvhLeaf {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        self.geometry.hit(ray, interval)
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}

impl Hittable for BvhNode {
    fn hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord> {
        if !self.bounding_box.hit(ray, interval) {
            None
        } else {
            let hit_left = self.left.hit(ray, interval);
            let right_max = match &hit_left {
                None => interval.max,
                Some(hit) => hit.root
            };
            let hit_right = self.right.hit(ray, Interval::new(interval.min, right_max));

            hit_right.or(hit_left)
        }
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box.clone()
    }
}