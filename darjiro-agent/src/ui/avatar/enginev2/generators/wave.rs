use super::super::core::{radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct WaveGenerator;

impl ParticleGenerator for WaveGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {


        let r_base_sphere = (size / 2.0) * 0.874;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
        let r_base = opts.get("rBase").cloned().unwrap_or(0.6);
        let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);

        let rings = opts.get("rings").cloned().unwrap_or(15.0) as usize;
        let lon_density = opts.get("lonDensity").cloned().unwrap_or(40.0) as usize;

        let yaw = time * 0.18;
        let tilt = 0.38_f32;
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

        for ri in 0..=rings {
            let ri_f = ri as f32;
            let lat = -std::f32::consts::FRAC_PI_2 + (ri_f / rings as f32) * std::f32::consts::PI;
            let cos_lat = lat.cos();
            let sin_lat = lat.sin();

            let w = 0.62 * (time * 2.1 - ri_f * 0.52).sin() + 0.38 * (time * 1.27 + ri_f * 0.83).sin();
            let rr = r_base_sphere * (0.88 + 0.105 * w);
            let lon_count = 1.max((cos_lat.abs() * lon_density as f32).round() as usize);

            for lj in 0..lon_count {
                let lon = (lj as f32 / lon_count as f32) * 2.0 * std::f32::consts::PI;
                let rx = cos_lat * lon.cos() * rr;
                let ry = sin_lat * rr;
                let rz = cos_lat * lon.sin() * rr;

                let (x, y, z) = transform_3d(rx, ry, rz);
                let depth = (z / r_base_sphere + 1.0) / 2.0;
                let crest = 0.0_f32.max(w);

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (r_base + r_depth * depth) * (1.0 + 0.4 * crest) * rs,
                    white: 0.66 - 0.56 * depth - 0.1 * crest,
                    alpha: 0.85,
                });
            }
        }

        particles
    }
}
