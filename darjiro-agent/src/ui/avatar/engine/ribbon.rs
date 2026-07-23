use super::core::{fib_dir, make_proj, paint_dots, radius_scale, Dot};
use super::profiles::ModeOpts;
use eframe::egui;

pub fn draw_ribbon(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    t: f32,
    accent: egui::Color32,
    opts: &ModeOpts,
) {
    let cx = center.x;
    let cy = center.y;
    let r_base_sphere = (size / 2.0) * 0.78;
    let spin = opts.get("spin").cloned().unwrap_or(1.0);
    let pt = make_proj(t * 0.1 * spin, 0.3, cx, cy, 1.0);
    let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
    let r_min = opts.get("rMin").cloned().unwrap_or(0.3);

    let mut dots = Vec::new();

    // Fondo de partículas en esfera de Fibonacci
    let ghost_n = opts.get("ghostN").cloned().unwrap_or(150.0) as usize;
    for i in 0..ghost_n {
        let d = fib_dir(i, ghost_n);
        let (px, py, z) = pt(d.0 * r_base_sphere, d.1 * r_base_sphere, d.2 * r_base_sphere);
        let depth = (z / r_base_sphere + 1.0) / 2.0;
        dots.push(Dot {
            x: px,
            y: py,
            z,
            r: 0.8 * rs,
            white: 0.78,
            alpha: 0.1 + 0.22 * depth,
        });
    }

    // Plano de banda en precesión
    let ya = t * 0.24 * spin;
    let ta = 0.55 + 0.3 * (t * 0.18).sin() * spin;
    let ux = ya.cos();
    let uy = 0.0;
    let uz = ya.sin();
    let vx = -uz * ta.sin();
    let vy = ta.cos();
    let vz = ux * ta.sin();

    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;

    let base_lanes = opts.get("lanes").cloned().unwrap_or(5.0);
    let band_mul = opts.get("bandMul").cloned().unwrap_or(1.0);
    let segs = opts.get("segs").cloned().unwrap_or(88.0) as usize;
    let lanes = 1.max((base_lanes * band_mul).round() as usize);
    let wob_mul = opts.get("wobMul").cloned().unwrap_or(1.0);

    let r_base = opts.get("rBase").cloned().unwrap_or(1.1);
    let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);

    for w in 0..lanes {
        let w_f = w as f32;
        let lanes_f = lanes as f32;
        let lane_off = (w_f - (lanes_f - 1.0) / 2.0) * 0.075;
        let edge = (w_f - (lanes_f - 1.0) / 2.0).abs() / 1.0_f32.max((lanes_f - 1.0) / 2.0);

        for k in 0..segs {
            let a = (k as f32 / segs as f32) * 2.0 * std::f32::consts::PI;
            let wob = (0.16 * (a * 3.0 - t * 1.7 + w_f * 0.22).sin() + 0.07 * (a * 5.0 + t * 1.1).sin()) * wob_mul;
            let off = lane_off + wob;

            let x = ux * a.cos() + vx * a.sin() + nx * off;
            let y = uy * a.cos() + vy * a.sin() + ny * off;
            let z = uz * a.cos() + vz * a.sin() + nz * off;
            let l = (x * x + y * y + z * z).sqrt().max(1e-6);

            let (px, py, zr) = pt((x / l) * r_base_sphere, (y / l) * r_base_sphere, (z / l) * r_base_sphere);
            let depth = (zr / r_base_sphere + 1.0) / 2.0;

            dots.push(Dot {
                x: px,
                y: py,
                z: zr,
                r: (r_base + r_depth * depth) * (1.0 - 0.25 * edge) * rs,
                white: 0.52 - 0.44 * depth + 0.18 * edge,
                alpha: 0.4 + 0.6 * depth,
            });
        }
    }

    paint_dots(painter, dots, accent, r_min);
}
