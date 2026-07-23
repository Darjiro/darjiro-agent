use super::core::{make_proj, paint_dots, radius_scale, Dot};
use super::profiles::ModeOpts;
use eframe::egui;

pub fn draw_wave(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    t: f32,
    accent: egui::Color32,
    opts: &ModeOpts,
) {
    let cx = center.x;
    let cy = center.y;
    let r_base_sphere = (size / 2.0) * 0.874;
    let pt = make_proj(t * 0.18, 0.38, cx, cy, 1.0);
    let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
    let r_min = opts.get("rMin").cloned().unwrap_or(0.3);

    let rings = opts.get("rings").cloned().unwrap_or(15.0) as usize;
    let lon_density = opts.get("lonDensity").cloned().unwrap_or(40.0) as usize;

    let mut dots = Vec::new();

    for ri in 0..=rings {
        let ri_f = ri as f32;
        let lat = -std::f32::consts::FRAC_PI_2 + (ri_f / rings as f32) * std::f32::consts::PI;
        let cos_lat = lat.cos();
        let sin_lat = lat.sin();

        // Dos ondas con tempi diferentes - armónico y orgánico
        let w = 0.62 * (t * 2.1 - ri_f * 0.52).sin() + 0.38 * (t * 1.27 + ri_f * 0.83).sin();
        let rr = r_base_sphere * (0.88 + 0.105 * w);
        let lon_count = 1.max((cos_lat.abs() * lon_density as f32).round() as usize);

        for lj in 0..lon_count {
            let lon = (lj as f32 / lon_count as f32) * 2.0 * std::f32::consts::PI;
            let (px, py, z) = pt(cos_lat * lon.cos() * rr, sin_lat * rr, cos_lat * lon.sin() * rr);
            let depth = (z / r_base_sphere + 1.0) / 2.0;
            let crest = 0.0_f32.max(w);

            let r_base = opts.get("rBase").cloned().unwrap_or(0.6);
            let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);

            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (r_base + r_depth * depth) * (1.0 + 0.4 * crest) * rs,
                white: 0.66 - 0.56 * depth - 0.1 * crest,
                alpha: 0.85,
            });
        }
    }

    paint_dots(painter, dots, accent, r_min);
}
