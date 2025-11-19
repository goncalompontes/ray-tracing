use crate::math::color::{Color, WriteColor};
use crate::math::interval::Interval;
use crate::math::vec3::Vec3;
use crate::renderer::ray::{Point3, Ray};
use crate::renderer::scene::Scene;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use rand::random_range;
use rayon::iter::ParallelIterator;
use rayon::prelude::IntoParallelIterator;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;
use crate::material::Scatter;

pub struct ViewVector {
    pub look_from: Point3,
    pub look_at: Point3,
    pub view_up: Vec3,
}

pub struct CameraSettings {
    pub aspect_ratio: f64,
    pub image_width: u32,
    pub sample_rate: u32,
    pub max_bounces: u32,
    pub vertical_fov: f64,
    pub view_vector: ViewVector,
    pub defocus_angle: f64,
    pub focus_distance: f64,
    pub background_color: Color,
}

pub struct Camera {
    image_width: u32,
    sample_rate: u32,
    max_bounces: u32,

    image_height: u32,
    camera_center: Point3,
    pixel00_loc: Point3,
    pixel_delta_w: Vec3,
    pixel_delta_h: Vec3,
    pixel_samples_scale: f64,
    u: Vec3,
    v: Vec3,
    w: Vec3,

    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
    defocus_angle: f64,

    background_color: Color,
}

impl Camera {
    const DEFAULT_SAMPLES_PER_PIXEL: u32 = 10;
    pub fn new(setts: CameraSettings) -> Self {
        let CameraSettings {
            aspect_ratio,
            image_width,
            sample_rate,
            max_bounces,
            vertical_fov,
            defocus_angle,
            focus_distance,
            view_vector:
                ViewVector {
                    look_from,
                    look_at,
                    view_up,
                },
            background_color,
        } = setts;

        let image_height = (image_width as f64 / aspect_ratio).max(1.0) as u32;

        let theta = vertical_fov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * focus_distance;
        let viewport_width = viewport_height * (image_width as f64 / image_height as f64);
        let camera_center = look_from;

        let w = (look_from - look_at).unit_vector();
        let u = view_up.cross(w).unit_vector();
        let v = w.cross(u);

        // Viewport vectors
        let viewport_w = u * viewport_width;
        let viewport_h = (-v) * viewport_height;

        // Pixel deltas
        let pixel_delta_w = viewport_w / image_width as f64;
        let pixel_delta_h = viewport_h / image_height as f64;

        // Starting pixel
        let viewport_upper_left =
            camera_center - (w * focus_distance) - viewport_w / 2.0 - viewport_h / 2.0;
        let pixel00_loc = viewport_upper_left + (pixel_delta_w + pixel_delta_h) * 0.5;

        let defocus_radius = focus_distance * (defocus_angle / 2.0).to_radians().tan();
        let defocus_disk_u = u * defocus_radius;
        let defocus_disk_v = v * defocus_radius;

        let pixel_samples_scale = 1.0 / sample_rate as f64;

        Self {
            max_bounces,
            image_width,
            image_height,
            camera_center,
            pixel00_loc,
            pixel_delta_w,
            pixel_delta_h,
            pixel_samples_scale,
            u,
            v,
            sample_rate,
            w,
            defocus_disk_u,
            defocus_disk_v,
            defocus_angle,
            background_color,
        }
    }

    pub fn render(&self, world: Scene, path: impl AsRef<std::path::Path>) {
        let mut buf = PathBuf::new();
        buf.push("./renders");
        buf.push(path);
        buf.set_extension("ppm");
        let file = File::create(buf).unwrap();
        let mut file = std::io::BufWriter::new(file);

        let start = Instant::now();

        let m = MultiProgress::new();

        let spinner = m.add(ProgressBar::new_spinner());
        spinner.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} [{elapsed_precise}] {msg}")
                .unwrap(),
        );
        spinner.set_message("Rendering...");

        let pb = m.add(ProgressBar::new(self.image_height as u64));
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{bar:40.cyan/blue} {pos:>7}/{len:7} {percent}% ETA: {eta}")
                .unwrap()
                .progress_chars("##-"),
        );

        file.write_fmt(format_args!(
            "P3\n{} {}\n255\n",
            self.image_width, self.image_height
        ))
        .unwrap();

        pb.tick();
        spinner.tick();

        let rows: Vec<Vec<Vec3>> = (0..self.image_height)
            .into_par_iter()
            .map(|h| {
                spinner.set_message(format!("Rendering row {}", h));
                let row = (0..self.image_width)
                    .map(|w| {
                        let mut color = Vec3::ZERO;
                        for _sample in 0..self.sample_rate {
                            let ray = self.get_ray(w as f64, h as f64);
                            color += self.ray_color(&ray, &world, self.max_bounces);
                        }
                        color * self.pixel_samples_scale
                    })
                    .collect();
                pb.inc(1);
                spinner.tick();
                row
            })
            .collect();

        // Write all rows sequentially
        for row in rows {
            for pixel in row {
                file.write_color(&pixel).unwrap();
            }
        }

        file.flush().unwrap();
        pb.finish();
        spinner.finish_with_message(format!("Done in {:.2?}", start.elapsed()));
    }

    fn get_ray(&self, w: f64, h: f64) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + (self.pixel_delta_w * (offset.x + w))
            + (self.pixel_delta_h * (offset.y + h));

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.camera_center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;
        let ray_time = random_range(0.0..1.0);

        Ray::new_at_time(ray_origin, ray_direction, ray_time)
    }

    fn defocus_disk_sample(&self) -> Point3 {
        let point = Vec3::random_in_unit_disk();
        self.camera_center + (self.defocus_disk_u * point.x) + (self.defocus_disk_v * point.y)
    }

    fn sample_square(&self) -> Vec3 {
        let rand_x = random_range(0.0..1.0);
        let rand_y = random_range(0.0..1.0);
        Vec3::new(rand_x - 0.5, rand_y - 0.5, 0.0)
    }

    fn ray_color(&self, ray: &Ray, world: &Scene, depth: u32) -> Color {
        if depth <= 0 {
            return Color::ZERO;
        }

        match world.hit(ray, Interval::new(0.0001, f64::INFINITY)) {
            None => {
                self.background_color
            }
            Some(hit) => {
                let emitted = hit.mat.emitted(hit.u, hit.v, hit.point);
                let scattered = hit.mat.scatter(ray, &hit);
                match scattered {
                    None => emitted,
                    Some(scatter) => {
                        let scattered_color = scatter.attenuation() * self.ray_color(&scatter.scattered_ray(), world, depth - 1);
                        emitted + scattered_color
                    }
                }
            }
        }
    }
}
