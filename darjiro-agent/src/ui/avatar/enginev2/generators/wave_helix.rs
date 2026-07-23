use super::super::core::{radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct WaveHelixGenerator;

impl ParticleGenerator for WaveHelixGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, audio_level: f32) -> Vec<Particle3D> {
        let base_radius = (size / 2.0) * 0.75;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));

        let yaw = time * 0.4;
        let tilt = 0.3_f32;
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

        let points_per_strand = 180;
        let mut particles = Vec::with_capacity(points_per_strand * 2);

        for strand in 0..2 {
            let phase_shift = strand as f32 * std::f32::consts::PI;

            for i in 0..points_per_strand {
                let t_norm = (i as f32 / points_per_strand as f32) * 2.0 - 1.0;
                let angle = t_norm * std::f32::consts::PI * 4.0 + time * 3.0 + phase_shift;

                let amp = (1.0 - t_norm * t_norm).max(0.0).sqrt() * (0.6 + 0.5 * audio_level);
                let helix_r = base_radius * amp;

                let rx = helix_r * angle.cos();
                let ry = t_norm * base_radius;
                let rz = helix_r * angle.sin();

                let (x, y, z) = transform_3d(rx, ry, rz);
                let depth = (z / base_radius + 1.0) / 2.0;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (0.9 + 1.4 * depth + audio_level * 0.8) * rs,
                    white: 0.6 - 0.4 * depth + strand as f32 * 0.2,
                    alpha: 0.7 + 0.3 * depth,
                });
            }
        }

        particles
    }
}
