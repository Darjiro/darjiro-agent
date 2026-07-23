use super::core::{angle_delta, make_proj, paint_dots, radius_scale, Dot};
use super::profiles::ModeOpts;
use eframe::egui;

pub fn draw_globe(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    t: f32,
    accent: egui::Color32,
    opts: &ModeOpts,
) {
    let spin = 0.5;
    let cx = center.x;
    let cy = center.y;
    let radius = (size / 2.0) * 0.82;
    let tilt = 0.4 + 0.06 * (t * 0.35).sin();
    let pt = make_proj(t * spin, tilt, cx, cy, radius);

    let scan_mul = opts.get("scanMul").cloned().unwrap_or(4.08);
    let dim_base = opts.get("dimBase").cloned().unwrap_or(0.45);
    let scan = t * (spin + (1.7 - spin) * scan_mul);
    let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
    let r_min = opts.get("rMin").cloned().unwrap_or(0.3);

    let lat_rings = opts.get("latRings").cloned().unwrap_or(17.0) as usize;
    let lon_density = opts.get("lonDensity").cloned().unwrap_or(44.0) as usize;

    let mut dots = Vec::new();

    for li in 0..=lat_rings {
        let lat = -std::f32::consts::FRAC_PI_2 + (li as f32 / lat_rings as f32) * std::f32::consts::PI;
        let cos_lat = lat.cos();
        let sin_lat = lat.sin();
        let lon_count = 1.max((cos_lat.abs() * lon_density as f32).round() as usize);

        for lj in 0..lon_count {
            let lon = (lj as f32 / lon_count as f32) * 2.0 * std::f32::consts::PI;
            let (px, py, z) = pt(cos_lat * lon.cos(), sin_lat, cos_lat * lon.sin());
            let depth = (z + 1.0) / 2.0;

            // Meridiano de escaneo: brillo que viaja en sentido contrario
            let d = angle_delta(lon + t * spin, scan);
            let boost = (- (d * d) / 0.18).exp() * 0.0_f32.max(z);

            let r_base = opts.get("rBase").cloned().unwrap_or(0.6);
            let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);
            let r_boost = opts.get("rBoost").cloned().unwrap_or(1.0);
            let ink_far = opts.get("inkFar").cloned().unwrap_or(0.62);
            let ink_span = opts.get("inkSpan").cloned().unwrap_or(0.54);

            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (r_base + r_depth * depth + r_boost * boost) * rs,
                white: ink_far - ink_span * depth,
                alpha: dim_base + (1.0 - dim_base) * 1.0_f32.min(boost),
            });
        }
    }

    paint_dots(painter, dots, accent, r_min);
}
