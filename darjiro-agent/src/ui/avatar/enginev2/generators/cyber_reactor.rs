use super::super::core::{fib_dir, radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct CyberReactorGenerator;

impl ParticleGenerator for CyberReactorGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, audio_level: f32) -> Vec<Particle3D> {
        let base_radius = (size / 2.0) * 0.78;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));

        let yaw = time * 0.3;
        let tilt = 0.45_f32;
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

        // 1. Núcleo denso central
        let core_n = 120;
        let core_r = base_radius * (0.35 + 0.15 * audio_level);
        for i in 0..core_n {
            let d = fib_dir(i, core_n);
            let (x, y, z) = transform_3d(d.0 * core_r, d.1 * core_r, d.2 * core_r);
            let depth = (z / base_radius + 1.0) / 2.0;

            particles.push(Particle3D {
                x,
                y,
                z,
                r: (1.2 + 1.5 * depth + audio_level * 1.0) * rs,
                white: 0.85,
                alpha: 0.9,
            });
        }

        // 2. Anillo reactor exterior en toroide
        let ring_n = 280;
        let ring_r = base_radius * 0.85;
        let ring_tube = base_radius * (0.1 + 0.15 * audio_level);

        for i in 0..ring_n {
            let u = (i as f32 / ring_n as f32) * 2.0 * std::f32::consts::PI;
            let v = u * 6.0 + time * 4.0;

            let rx = (ring_r + ring_tube * v.cos()) * u.cos();
            let ry = ring_tube * v.sin();
            let rz = (ring_r + ring_tube * v.cos()) * u.sin();

            let (x, y, z) = transform_3d(rx, ry, rz);
            let depth = (z / base_radius + 1.0) / 2.0;

            particles.push(Particle3D {
                x,
                y,
                z,
                r: (0.8 + 1.3 * depth) * rs,
                white: 0.3 + 0.5 * (v.sin() * 0.5 + 0.5),
                alpha: 0.6 + 0.4 * depth,
            });
        }

        particles
    }
}
