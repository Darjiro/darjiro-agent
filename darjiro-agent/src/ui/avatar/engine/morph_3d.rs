use super::core::{make_proj, paint_dots, radius_scale, Dot};
use super::profiles::ModeOpts;
use eframe::egui;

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
        // Base inferior plana de la pirámide (cara 5)
        let angle = sub_u * 2.0 * std::f32::consts::PI;
        let radius = v * 0.6;
        (radius * angle.cos(), -0.42, radius * angle.sin())
    } else {
        // 4 Caras laterales inclinadas de la pirámide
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
        0 => (x_val, y_val, 0.6),    // Cara Frontal
        1 => (0.6, y_val, -x_val),   // Cara Derecha
        2 => (-x_val, y_val, -0.6),  // Cara Trasera
        3 => (-0.6, y_val, x_val),   // Cara Izquierda
        4 => (x_val, 0.6, y_val),    // Tapa Superior (Top Base)
        _ => (x_val, -0.6, y_val),   // Tapa Inferior (Bottom Base)
    }
}

pub fn draw_morph_3d(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    t: f32,
    accent: egui::Color32,
    opts: &ModeOpts,
) {
    let cx = center.x;
    let cy = center.y;
    let radius_sphere = (size / 2.0) * 0.80;

    let spin = opts.get("spin").cloned().unwrap_or(0.4);
    let tilt = 0.35 + 0.1 * (t * 0.4).sin();
    let pt = make_proj(t * spin, tilt, cx, cy, radius_sphere);

    let hold = 1.5;
    let morph_dur = 1.0;
    let seg_dur = hold + morph_dur;
    let k_count = 3;

    let tc = t % (seg_dur * k_count as f32);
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

    let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
    let r_min = opts.get("rMin").cloned().unwrap_or(0.3);

    let rows = 16;
    let cols = 18;
    let mut dots = Vec::with_capacity(rows * cols);

    for r in 0..rows {
        let v = r as f32 / (rows - 1) as f32;
        for c in 0..cols {
            let u = c as f32 / cols as f32;

            let pt_a = get_shape_pt(k, u, v);
            let pt_b = get_shape_pt(k + 1, u, v);

            // Interpolación 3D en los 3 ejes X, Y, Z
            let x = pt_a.0 + (pt_b.0 - pt_a.0) * m;
            let y = pt_a.1 + (pt_b.1 - pt_a.1) * m;
            let z = pt_a.2 + (pt_b.2 - pt_a.2) * m;

            let (px, py, zr) = pt(x, y, z);
            let depth = (zr + 1.0) / 2.0;

            dots.push(Dot {
                x: px,
                y: py,
                z: zr,
                r: (0.7 + 1.6 * depth) * rs,
                white: 0.55 - 0.45 * depth,
                alpha: 0.85 + 0.15 * depth,
            });
        }
    }

    paint_dots(painter, dots, accent, r_min);
}
