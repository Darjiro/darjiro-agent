use super::super::core::{angle_delta, radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct GlobeGenerator;

impl ParticleGenerator for GlobeGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {

        let radius = (size / 2.0) * 0.82;
        let spin = 0.5;
        let scan_mul = opts.get("scanMul").cloned().unwrap_or(4.08);
        let dim_base = opts.get("dimBase").cloned().unwrap_or(0.45);
        let scan = time * (spin + (1.7 - spin) * scan_mul);
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));

        let r_base = opts.get("rBase").cloned().unwrap_or(0.6);
        let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);
        let r_boost = opts.get("rBoost").cloned().unwrap_or(1.0);
        let ink_far = opts.get("inkFar").cloned().unwrap_or(0.62);
        let ink_span = opts.get("inkSpan").cloned().unwrap_or(0.54);

        let lat_rings = opts.get("latRings").cloned().unwrap_or(17.0) as usize;
        let lon_density = opts.get("lonDensity").cloned().unwrap_or(44.0) as usize;

        let yaw = time * spin;
        let tilt = 0.4 + 0.06 * (time * 0.35).sin();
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

        let mut particles = Vec::new();

        for li in 0..=lat_rings {
            let lat = -std::f32::consts::FRAC_PI_2 + (li as f32 / lat_rings as f32) * std::f32::consts::PI;
            let cos_lat = lat.cos();
            let sin_lat = lat.sin();
            let lon_count = 1.max((cos_lat.abs() * lon_density as f32).round() as usize);

            for lj in 0..lon_count {
                let lon = (lj as f32 / lon_count as f32) * 2.0 * std::f32::consts::PI;
                let rx = cos_lat * lon.cos() * radius;
                let ry = sin_lat * radius;
                let rz = cos_lat * lon.sin() * radius;

                let (x, y, z) = transform_3d(rx, ry, rz);
                let depth = (z / radius + 1.0) / 2.0;

                let d = angle_delta(lon + time * spin, scan);
                let boost = (- (d * d) / 0.18).exp() * 0.0_f32.max(z / radius);

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (r_base + r_depth * depth + r_boost * boost) * rs,
                    white: ink_far - ink_span * depth,
                    alpha: dim_base + (1.0 - dim_base) * 1.0_f32.min(boost),
                });
            }
        }

        particles
    }
}
