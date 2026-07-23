use super::super::core::{radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct Morph3DGenerator;

type Point3D = (f32, f32, f32);

fn smooth_e(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn sphere_pt(u: f32, v: f32) -> Point3D {
    let lat = -std::f32::consts::FRAC_PI_2 + v * std::f32::consts::PI;
    let lon = u * 2.0 * std::f32::consts::PI;
    let cos_lat = lat.cos();
    (cos_lat * lon.cos() * 0.8, lat.sin() * 0.8, cos_lat * lon.sin() * 0.8)
}

fn pyramid_pt(u: f32, v: f32) -> Point3D {
    let height = 0.85;
    let face_slot = (u * 5.0).floor() as usize;
    let sub_u = (u * 5.0) - face_slot as f32;

    if face_slot == 4 {
        let angle = sub_u * 2.0 * std::f32::consts::PI;
        let radius = v * 0.6;
        (radius * angle.cos(), -0.42, radius * angle.sin())
    } else {
        let radius = (1.0 - v) * 0.65;
        let angle = face_slot as f32 * std::f32::consts::FRAC_PI_2 + sub_u * std::f32::consts::FRAC_PI_2;
        let x = radius * angle.cos();
        let z = radius * angle.sin();
        let y = v * height - 0.42;
        (x, y, z)
    }
}

fn cube_pt(u: f32, v: f32) -> Point3D {
    let face_slot = (u * 6.0).floor() as usize;
    let sub_u = (u * 6.0) - face_slot as f32;
    let x_val = (sub_u - 0.5) * 1.2;
    let y_val = (v - 0.5) * 1.2;

    match face_slot % 6 {
        0 => (x_val, y_val, 0.6),
        1 => (0.6, y_val, -x_val),
        2 => (-x_val, y_val, -0.6),
        3 => (-0.6, y_val, x_val),
        4 => (x_val, 0.6, y_val),
        _ => (x_val, -0.6, y_val),
    }
}

impl ParticleGenerator for Morph3DGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {

        let r_base_sphere = (size / 2.0) * 0.80;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));

        let spin = opts.get("spin").cloned().unwrap_or(0.4);
        let tilt = 0.35 + 0.1 * (time * 0.4).sin();
        let yaw = time * spin;

        let st = tilt.sin();
        let ct = tilt.cos();
        let sy = yaw.sin();
        let cyw = yaw.cos();

        let transform_3d = |x: f32, y: f32, z: f32| -> (f32, f32, f32) {
            let x1 = x * cyw + z * sy;
            let z1 = -x * sy + z * cyw;
            let y1 = y * ct - z1 * st;
            let z2 = y * st + z1 * ct;
            (x1, y1, z2)
        };

        let hold = 1.5;
        let morph_dur = 1.0;
        let seg_dur = hold + morph_dur;
        let k_count = 3;

        let tc = time % (seg_dur * k_count as f32);
        let k = (tc / seg_dur).floor() as usize;
        let local = tc - k as f32 * seg_dur;
        let m = if local > hold { smooth_e((local - hold) / morph_dur) } else { 0.0 };

        let get_shape_pt = |idx: usize, u: f32, v: f32| -> Point3D {
            match idx % 3 {
                0 => sphere_pt(u, v),
                1 => pyramid_pt(u, v),
                _ => cube_pt(u, v),
            }
        };

        let rows = 16;
        let cols = 18;
        let mut particles = Vec::with_capacity(rows * cols);

        for r in 0..rows {
            let v = r as f32 / (rows - 1) as f32;
            for c in 0..cols {
                let u = c as f32 / cols as f32;

                let pt_a = get_shape_pt(k, u, v);
                let pt_b = get_shape_pt(k + 1, u, v);

                let rx = pt_a.0 + (pt_b.0 - pt_a.0) * m;
                let ry = pt_a.1 + (pt_b.1 - pt_a.1) * m;
                let rz = pt_a.2 + (pt_b.2 - pt_a.2) * m;

                let (x, y, z) = transform_3d(rx * r_base_sphere, ry * r_base_sphere, rz * r_base_sphere);
                let depth = (z / r_base_sphere + 1.0) / 2.0;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (0.7 + 1.6 * depth) * rs,
                    white: 0.55 - 0.45 * depth,
                    alpha: 0.85 + 0.15 * depth,
                });
            }
        }

        particles
    }
}
