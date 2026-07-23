use super::core::{hash_d, make_proj, paint_dots, radius_scale, Dot};
use super::profiles::ModeOpts;
use eframe::egui;

pub fn draw_orbits(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    t: f32,
    accent: egui::Color32,
    opts: &ModeOpts,
) {
    let cx = center.x;
    let cy = center.y;
    let r_base_sphere = (size / 2.0) * 0.82;
    let pt = make_proj(t * 0.12, 0.3, cx, cy, 1.0);
    let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
    let r_min = opts.get("rMin").cloned().unwrap_or(0.3);

    let orbit_n = opts.get("orbitN").cloned().unwrap_or(12.0) as usize;
    let ghost_n = opts.get("ghostN").cloned().unwrap_or(40.0) as usize;
    let particles = opts.get("particles").cloned().unwrap_or(3.0) as usize;

    let mut dots = Vec::new();

    for orb in 0..orbit_n {
        let orb_f = orb as f32;
        let h1 = hash_d(orb_f, 1.7);
        let h2 = hash_d(orb_f, 5.2);
        let h3 = hash_d(orb_f, 8.9);

        let ro = r_base_sphere * (0.45 + 0.52 * h1);
        let th = h1 * 2.0 * std::f32::consts::PI;
        let phi = (2.0 * h2 - 1.0).acos();

        let nx = phi.sin() * th.cos();
        let ny = phi.cos();
        let nz = phi.sin() * th.sin();

        let mut ux = -ny;
        let mut uy = nx;
        let uz = 0.0;
        let ul = (ux * ux + uy * uy).sqrt().max(1e-6);
        ux /= ul;
        uy /= ul;

        let vx = ny * uz - nz * uy;
        let vy = nz * ux - nx * uz;
        let vz = nx * uy - ny * ux;

        let speed = (0.25 + 0.55 * h3) * if h3 > 0.5 { 1.0 } else { -1.0 };

        // Trazado fantasma de la órbita
        let ghost_r = opts.get("ghostR").cloned().unwrap_or(0.9);
        let ghost_a = opts.get("ghostA").cloned().unwrap_or(0.5);
        for k in 0..ghost_n {
            let a = (k as f32 / ghost_n as f32) * 2.0 * std::f32::consts::PI;
            let (px, py, z) = pt(
                (ux * a.cos() + vx * a.sin()) * ro,
                (uy * a.cos() + vy * a.sin()) * ro,
                (uz * a.cos() + vz * a.sin()) * ro,
            );
            let depth = (z / ro + 1.0) / 2.0;

            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: ghost_r * rs,
                white: 0.72,
                alpha: ghost_a * (0.4 + 0.6 * depth),
            });
        }

        // Partículas aceleradas recorriendo la órbita
        let part_r = opts.get("partR").cloned().unwrap_or(1.2);
        let part_r_depth = opts.get("partRDepth").cloned().unwrap_or(1.6);
        for m in 0..particles {
            let a = t * speed + (m as f32 / particles as f32) * 2.0 * std::f32::consts::PI + h2 * 6.0;
            let (px, py, z) = pt(
                (ux * a.cos() + vx * a.sin()) * ro,
                (uy * a.cos() + vy * a.sin()) * ro,
                (uz * a.cos() + vz * a.sin()) * ro,
            );
            let depth = (z / ro + 1.0) / 2.0;

            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (part_r + part_r_depth * depth) * rs,
                white: 0.3 - 0.22 * depth,
                alpha: 0.95,
            });
        }
    }

    paint_dots(painter, dots, accent, r_min);
}
