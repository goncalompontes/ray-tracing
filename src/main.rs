mod geometry;
mod material;
mod math;
mod renderer;
mod texture;

use crate::geometry::constant_volume::ConstantVolume;
use crate::geometry::cuboid::Cuboid;
use crate::geometry::disk::Disk;
use crate::geometry::planar::Planar;
use crate::geometry::quad::Quad;
use geometry::transform::translate::Translate;
use crate::geometry::triangle::Triangle;
use crate::geometry::{HittableExt, RotateY};
use crate::material::{Dieletric, Diffuse, Lambertian, Metal, ScatterableExt};
use crate::renderer::scene::Scene;
use crate::texture::{Checker, ConfigurableNoise, Image, Noise, NoiseType, Solid, TextureExt};
use geometry::sphere::Sphere;
use math::color::{Color, WriteColor};
use math::vec3::Vec3;
use rand::random_range;
use renderer::camera::{Camera, CameraSettings, ViewVector};
use renderer::ray::Point3;
use std::fs::File;
use std::io::{BufWriter, Write};

fn bouncing_spheres() {
    let mut world = Scene::new();

    let checker =
        Checker::solid(0.32, Color::new(0.2, 0.3, 0.1), Color::new(0.9, 0.9, 0.9)).into_tex();
    let checker_mat = Lambertian::new(checker).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, -1000.0, 0.0), 1000.0, checker_mat).into_geo());

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat: f64 = rand::random();
            let center = Point3::new(
                a as f64 + 0.9 * random_range(0.0..1.0),
                0.2,
                b as f64 + 0.9 * random_range(0.0..1.0),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Lambertian::solid(albedo).into_mat();
                    let to = center + Vec3::new(0.0, random_range(0.0..0.5), 0.0);
                    world.add(Sphere::new_animated(center, to, 0.2, sphere_material).into_geo());
                } else if choose_mat < 0.95 {
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = random_range(0.0..0.5);
                    let texture = Solid::new(albedo).into_tex();
                    let sphere_material = Metal::new(texture, fuzz).into_mat();
                    world.add(Sphere::new_static(center, 0.2, sphere_material).into_geo());
                } else {
                    let solid = Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex();
                    let sphere_material = Dieletric::new(solid, 1.5).into_mat();
                    world.add(Sphere::new_static(center, 0.2, sphere_material).into_geo());
                }
            }
        }
    }

    let solid = Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex();
    let mat1 = Dieletric::new(solid, 1.5).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, 1.0, 0.0), 1.0, mat1).into_geo());

    let mat2 = Lambertian::solid(Color::new(0.4, 0.2, 0.1)).into_mat();
    world.add(Sphere::new_static(Point3::new(-4.0, 1.0, 0.0), 1.0, mat2).into_geo());

    let solid = Solid::new(Color::new(0.7, 0.6, 0.5)).into_tex();
    let mat3 = Metal::new(solid, 0.0).into_mat();
    world.add(Sphere::new_static(Point3::new(4.0, 1.0, 0.0), 1.0, mat3).into_geo());

    let view_vector = ViewVector {
        look_from: Point3::new(13.0, 2.0, 3.0),
        look_at: Point3::ZERO,
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 16.0 / 9.0,
        image_width: 600,
        sample_rate: 20,
        max_bounces: 10,
        vertical_fov: 20.0,
        view_vector,
        defocus_angle: 0.6,
        focus_distance: 10.0,
        background_color: Color::new(0.70, 0.80, 1.00),
    };

    let cam = Camera::new(setts);

    cam.render(world.apply_bvh(), "../renders/bouncing_spheres.ppm");
}

fn checkered_spheres() {
    let mut world = Scene::new();

    let checker =
        Checker::solid(0.32, Color::new(0.2, 0.3, 0.1), Color::new(0.9, 0.9, 0.9)).into_tex();
    let lambertian = Lambertian::new(checker).into_mat();

    let sphere1 =
        Sphere::new_static(Point3::new(0.0, -10.0, 0.0), 10.0, lambertian.clone()).into_geo();
    let sphere2 = Sphere::new_static(Point3::new(0.0, 10.0, 0.0), 10.0, lambertian).into_geo();

    world.add(sphere1);
    world.add(sphere2);

    let view_vector = ViewVector {
        look_from: Point3::new(13.0, 2.0, 3.0),
        look_at: Point3::ZERO,
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 16.0 / 9.0,
        image_width: 800,
        sample_rate: 100,
        max_bounces: 50,
        vertical_fov: 20.0,
        view_vector,
        defocus_angle: 0.6,
        focus_distance: 10.0,
        background_color: Color::new(0.70, 0.80, 1.00),
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "../renders/checkered_spheres.ppm");
}

fn golden_ball() {
    let mut scene = Scene::new();

    let golden_texture = Image::new("golden.jpg").unwrap().into_tex();
    let mat = Dieletric::new(golden_texture, 2.0).into_mat();
    let sphere = Sphere::new_static(Point3::new(0.0, 0.0, 0.0), 2.5, mat).into_geo();

    scene.add(sphere);

    let view_vector = ViewVector {
        look_from: Point3::new(0.0, 0.0, 12.0),
        look_at: Point3::ZERO,
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 16.0 / 9.0,
        image_width: 1400,
        sample_rate: 50,
        max_bounces: 100,
        vertical_fov: 20.0,
        view_vector,
        defocus_angle: 0.0,
        focus_distance: 10.0,
        background_color: Color::new(0.70, 0.80, 1.00),
    };

    let cam = Camera::new(setts);
    cam.render(scene.apply_bvh(), "../renders/golden_ball.ppm")
}

fn perlin_spheres() {
    let mut world = Scene::new();

    // Ground sphere with marble pattern
    let marble_texture = ConfigurableNoise::new(4.0, NoiseType::Marble).into_tex();
    let marble_mat = Lambertian::new(marble_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, -1000.0, 0.0), 1000.0, marble_mat).into_geo());

    // Center large sphere with fractal noise (blue-tinted)
    let fractal_texture = Noise::new(4.0)
        .with_octaves(5, 0.5, 2.0)
        .with_color(Color::new(0.7, 0.8, 1.0))
        .into_tex();
    let fractal_mat = Lambertian::new(fractal_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, 10.0, 0.0), 10.0, fractal_mat).into_geo());

    // Left sphere with wood grain pattern
    let wood_texture = ConfigurableNoise::new(3.0, NoiseType::Wood).into_tex();
    let wood_mat = Lambertian::new(wood_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(-15.0, 5.0, 0.0), 5.0, wood_mat).into_geo());

    // Right sphere with turbulence (greenish)
    let turb_texture = Noise::new(5.0)
        .with_turbulence_depth(10)
        .with_color(Color::new(0.6, 1.0, 0.7))
        .with_amplitude(1.5)
        .into_tex();
    let turb_mat = Lambertian::new(turb_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(15.0, 5.0, 0.0), 5.0, turb_mat).into_geo());

    // Small sphere front-left with high-frequency noise
    let high_freq_texture = Noise::new(2.0)
        .with_frequency(8.0)
        .with_color(Color::new(1.0, 0.8, 0.6))
        .into_tex();
    let high_freq_mat = Lambertian::new(high_freq_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(-8.0, 2.5, 10.0), 2.5, high_freq_mat).into_geo());

    // Small sphere front-right with basic perlin
    let basic_texture = ConfigurableNoise::new(6.0, NoiseType::Basic).into_tex();
    let basic_mat = Lambertian::new(basic_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(8.0, 2.5, 10.0), 2.5, basic_mat).into_geo());

    // Back sphere with coarse turbulence (reddish)
    let coarse_texture = Noise::new(2.0)
        .with_turbulence_depth(4)
        .with_color(Color::new(1.0, 0.6, 0.7))
        .with_frequency(0.5)
        .into_tex();
    let coarse_mat = Lambertian::new(coarse_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, 3.0, -12.0), 3.0, coarse_mat).into_geo());

    // Elevated small sphere with fine marble
    let fine_marble_texture = ConfigurableNoise::new(8.0, NoiseType::Marble).into_tex();
    let fine_marble_mat = Lambertian::new(fine_marble_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(-5.0, 15.0, 5.0), 2.0, fine_marble_mat).into_geo());

    // Another elevated sphere with layered fractal
    let layered_texture = Noise::new(3.0)
        .with_octaves(6, 0.6, 2.5)
        .with_color(Color::new(0.9, 0.7, 1.0))
        .into_tex();
    let layered_mat = Lambertian::new(layered_texture).into_mat();
    world.add(Sphere::new_static(Point3::new(5.0, 15.0, 5.0), 2.0, layered_mat).into_geo());

    let view_vector = ViewVector {
        look_from: Point3::new(40.0, 8.0, 30.0),
        look_at: Point3::new(2.0, 8.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 16.0 / 9.0,
        image_width: 1600,
        sample_rate: 200,
        max_bounces: 30,
        vertical_fov: 40.0,
        view_vector,
        defocus_angle: 1.0,
        focus_distance: 50.0,
        background_color: Color::new(0.70, 0.80, 1.00),
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "../renders/perlin_spheres.ppm");
}

fn planars() {
    let mut world = Scene::new();

    let left_red = Lambertian::solid(Color::new(1.0, 0.2, 0.2)).into_mat();
    let back_green = Lambertian::solid(Color::new(0.2, 1.0, 0.2)).into_mat();
    let right_blue = Lambertian::solid(Color::new(0.2, 0.2, 1.0)).into_mat();
    let upper_orange = Lambertian::solid(Color::new(1.0, 0.5, 0.0)).into_mat();
    let lower_teal = Lambertian::solid(Color::new(0.2, 0.8, 0.8)).into_mat();

    let left_quad = Quad::new(
        Point3::new(-3.0, -2.0, 5.0),
        Vec3::new(0.0, 0.0, -4.0),
        Vec3::new(0.0, 4.0, 0.0),
        left_red,
    )
    .into_geo();
    let back_quad = Disk::new(
        Point3::new(-2.0, -2.0, 0.0),
        Vec3::new(4.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        1.0,
        back_green,
    )
    .into_geo();
    let right_quad = Triangle::new(
        Point3::new(3.0, -2.0, 1.0),
        Vec3::new(0.0, 0.0, 4.0),
        Vec3::new(0.0, 4.0, 0.0),
        right_blue,
    )
    .into_geo();
    let upper_quad = Quad::new(
        Point3::new(-2.0, 3.0, 1.0),
        Vec3::new(4.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 4.0),
        upper_orange,
    )
    .into_geo();
    let lower_quad = Quad::new(
        Point3::new(-2.0, -3.0, 5.0),
        Vec3::new(4.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -4.0),
        lower_teal,
    )
    .into_geo();

    world.add(left_quad);
    world.add(back_quad);
    world.add(right_quad);
    world.add(upper_quad);
    world.add(lower_quad);

    let view_vector = ViewVector {
        look_from: Point3::new(0.0, 0.0, 9.0),
        look_at: Point3::ZERO,
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 1.0,
        image_width: 800,
        sample_rate: 100,
        max_bounces: 50,
        vertical_fov: 80.0,
        view_vector,
        defocus_angle: 1.0,
        focus_distance: 10.0,
        background_color: Color::new(0.70, 0.80, 1.00),
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "planars");
}

fn simple_light() {
    let mut world = Scene::new();

    let noise = Noise::new(4.0).into_tex();
    let mat = Lambertian::new(noise).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, -1000.0, 0.0), 1000.0, mat.clone()).into_geo());

    let metal = Metal::new(Solid::new(Color::new(0.8, 0.8, 0.8)).into_tex(), 0.2).into_mat();
    let glass = Dieletric::new(Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex(), 0.80).into_mat();
    world.add(Sphere::new_static(Point3::new(0.0, 2.0, 2.0), 2.0, glass).into_geo());
    world.add(Sphere::new_static(Point3::new(0.0, 2.0, 2.0), 1.5, metal).into_geo());

    let difflight = Diffuse::solid(Color::new(20.0, 20.0, 20.0)).into_mat();
    world.add(
        Quad::new(
            Point3::new(4.0, 1.0, -2.0),
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(0.0, 5.0, 0.0),
            difflight,
        )
        .into_geo(),
    );

    let view_vector = ViewVector {
        look_from: Point3::new(10.0, 2.0, 4.0),
        look_at: Point3::new(0.0, 1.5, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 16.0 / 9.0,
        image_width: 800,
        sample_rate: 500,
        max_bounces: 100,
        vertical_fov: 40.0,
        view_vector,
        defocus_angle: 0.5,
        focus_distance: 10.0,
        background_color: Color::ZERO,
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "simple_light.ppm");
}

fn cornell_box() {
    let mut world = Scene::new();

    let red = Lambertian::solid(Color::new(0.65, 0.05, 0.05)).into_mat();
    let white = Lambertian::solid(Color::new(0.73, 0.73, 0.73)).into_mat();
    let green = Lambertian::solid(Color::new(0.12, 0.45, 0.15)).into_mat();
    let light = Diffuse::solid(Color::new(15.0, 15.0, 15.0)).into_mat();

    world.add(
        Quad::new(
            Point3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            green,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            red,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(343.0, 554.0, 332.0),
            Vec3::new(-130.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -105.0),
            light,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            white.clone(),
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(555.0, 555.0, 555.0),
            Vec3::new(-555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -555.0),
            white.clone(),
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 555.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            white.clone(),
        )
        .into_geo(),
    );

    let mut box1 = Cuboid::new(
        Point3::new(130.0, 0.0, 65.0),
        Point3::new(295.0, 165.0, 230.0),
        white.clone(),
    )
    .into_geo();
    let mut box2 = Cuboid::new(
        Point3::new(265.0, 0.0, 295.0),
        Point3::new(430.0, 330.0, 460.0),
        white.clone(),
    )
    .into_geo();

    box1 = RotateY::new(box1, 15.0).into_geo();
    box1 = Translate::new(box1, Vec3::new(265.0, 0.0, 295.0)).into_geo();

    box2 = RotateY::new(box2, -18.0).into_geo();
    box2 = Translate::new(box2, Vec3::new(130.0, 0.0, 65.0)).into_geo();

    world.add(box1);
    world.add(box2);

    let view_vector = ViewVector {
        look_from: Point3::new(278.0, 278.0, -800.0),
        look_at: Point3::new(278.0, 278.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 1.0,
        image_width: 600,
        sample_rate: 500,
        max_bounces: 20,
        vertical_fov: 40.0,
        view_vector,
        defocus_angle: 0.0,
        focus_distance: 10.0,
        background_color: Color::ZERO,
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "cornell_box.ppm");
}

fn cornell_smoke() {
    let mut world = Scene::new();

    let red = Lambertian::solid(Color::new(0.65, 0.05, 0.05)).into_mat();
    let white = Lambertian::solid(Color::new(0.73, 0.73, 0.73)).into_mat();
    let green = Lambertian::solid(Color::new(0.12, 0.45, 0.15)).into_mat();
    let light = Diffuse::solid(Color::new(15.0, 15.0, 15.0)).into_mat();

    world.add(
        Quad::new(
            Point3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            green,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            red,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(343.0, 554.0, 332.0),
            Vec3::new(-130.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -105.0),
            light,
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            white.clone(),
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(555.0, 555.0, 555.0),
            Vec3::new(-555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -555.0),
            white.clone(),
        )
        .into_geo(),
    );
    world.add(
        Quad::new(
            Point3::new(0.0, 0.0, 555.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            white.clone(),
        )
        .into_geo(),
    );

    let mut box1 = Cuboid::new(
        Point3::new(130.0, 0.0, 65.0),
        Point3::new(295.0, 165.0, 230.0),
        white.clone(),
    )
    .into_geo();
    let mut box2 = Cuboid::new(
        Point3::new(265.0, 0.0, 295.0),
        Point3::new(430.0, 330.0, 460.0),
        white.clone(),
    )
    .into_geo();

    box1 = RotateY::new(box1, 15.0).into_geo();
    box1 = Translate::new(box1, Vec3::new(265.0, 0.0, 295.0)).into_geo();

    box2 = RotateY::new(box2, -18.0).into_geo();
    box2 = Translate::new(box2, Vec3::new(130.0, 0.0, 65.0)).into_geo();

    world.add(ConstantVolume::solid(box1, 0.01, Color::ZERO).into_geo());
    world.add(ConstantVolume::solid(box2, 0.01, Color::new(1.0, 1.0, 1.0)).into_geo());

    let view_vector = ViewVector {
        look_from: Point3::new(278.0, 278.0, -800.0),
        look_at: Point3::new(278.0, 278.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 1.0,
        image_width: 600,
        sample_rate: 500,
        max_bounces: 20,
        vertical_fov: 40.0,
        view_vector,
        defocus_angle: 0.0,
        focus_distance: 10.0,
        background_color: Color::ZERO,
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "cornell_box.ppm");
}

fn final_scene(image_width: u32, sample_rate: u32, max_bounces: u32) {
    let mut boxes = Scene::new();
    let ground = Lambertian::solid(Color::new(0.48, 0.83, 0.53)).into_mat();

    let boxes_per_side = 20;
    for i in 0..boxes_per_side {
        for j in 0..boxes_per_side {
            let w = 100.0;
            let x0 = -1000.0 + i as f64 * w;
            let z0 = -1000.0 + j as f64 * w;
            let y0 = 0.0;
            let x1 = x0 + w;
            let y1 = random_range(1.0..101.0);
            let z1 = z0 + w;

            boxes.add(
                Cuboid::new(
                    Point3::new(x0, y0, z0),
                    Point3::new(x1, y1, z1),
                    ground.clone(),
                )
                .into_geo(),
            );
        }
    }

    let mut world = Scene::new();

    world.add(boxes.apply_bvh().into_geo());

    let light = Diffuse::solid(Color::new(7.0, 7.0, 7.0)).into_mat();
    world.add(
        Quad::new(
            Point3::new(123.0, 554.0, 147.0),
            Vec3::new(300.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 265.0),
            light,
        )
        .into_geo(),
    );

    let center1 = Point3::new(400.0, 400.0, 200.0);
    let center2 = center1 + Point3::new(30.0, 0.0, 0.0);
    let sphere_material = Lambertian::solid(Color::new(0.7, 0.3, 0.1)).into_mat();
    world.add(Sphere::new_animated(center1, center2, 50.0, sphere_material).into_geo());

    world.add(
        Sphere::new_static(
            Point3::new(260.0, 150.0, 45.0),
            50.0,
            Dieletric::new(Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex(), 1.5).into_mat(),
        )
        .into_geo(),
    );
    world.add(
        Sphere::new_static(
            Point3::new(0.0, 150.0, 145.0),
            50.0,
            Metal::new(Solid::new(Color::new(0.8, 0.8, 0.9)).into_tex(), 1.0).into_mat(),
        )
        .into_geo(),
    );

    let boundary = Sphere::new_static(
        Point3::new(360.0, 150.0, 145.0),
        70.0,
        Dieletric::new(Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex(), 1.5).into_mat(),
    ).into_geo();
    world.add(boundary.clone());
    world.add(ConstantVolume::solid(boundary, 0.2, Color::new(0.2, 0.4, 0.9)).into_geo());

    let boundary = Sphere::new_static(
        Point3::ZERO,
        5000.0,
        Dieletric::new(Solid::new(Color::new(1.0, 1.0, 1.0)).into_tex(), 1.5).into_mat(),
    ).into_geo();
    world.add(ConstantVolume::solid(boundary, 0.0001, Color::new(1.0, 1.0, 1.0)).into_geo());

    let gmat = Lambertian::new(Image::new("golden.jpg").unwrap().into_tex()).into_mat();
    world.add(Sphere::new_static(Point3::new(400.0, 200.0, 400.0), 100.0, gmat).into_geo());
    let pertext = Noise::new(0.2).into_tex();
    world.add(Sphere::new_static(Point3::new(220.0, 280.0, 300.0), 80.0, Lambertian::new(pertext).into_mat()).into_geo());

    let mut boxes = Scene::new();
    let white = Lambertian::solid(Color::new(0.73, 0.73, 0.73)).into_mat();
    let ns = 1000;
    for j in 0..ns {
        boxes.add(Sphere::new_static(Point3::random_range(0.0, 200.0), 10.0, white.clone()).into_geo());
    };

    world.add(Translate::new(RotateY::new(boxes.apply_bvh().into_geo(), 15.0).into_geo(), Vec3::new(-100.0, 270.0, 395.0)).into_geo());

    let view_vector = ViewVector {
        look_from: Point3::new(478.0, 278.0, -600.0),
        look_at: Point3::new(278.0, 278.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
    };

    let setts = CameraSettings {
        aspect_ratio: 1.0,
        image_width,
        sample_rate,
        max_bounces,
        vertical_fov: 40.0,
        view_vector,
        defocus_angle: 0.0,
        focus_distance: 10.0,
        background_color: Color::ZERO,
    };

    let cam = Camera::new(setts);
    cam.render(world.apply_bvh(), "final_scene.ppm");
}

fn main() {
    match 9 {
        1 => bouncing_spheres(),
        2 => checkered_spheres(),
        3 => golden_ball(),
        4 => perlin_spheres(),
        5 => planars(),
        6 => simple_light(),
        7 => cornell_box(),
        8 => cornell_smoke(),
        9 => final_scene(800, 300, 40),
        _ => final_scene(400, 250, 4),
    }
}
