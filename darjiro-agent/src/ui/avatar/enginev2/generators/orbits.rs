use super::super::core::{hash_d, radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct OrbitsGenerator;

impl ParticleGenerator for OrbitsGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {

        let r_base_sphere = (size / 2.0) * 0.82;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
        let orbit_n = opts.get("orbitN").cloned().unwrap_or(12.0) as usize;
        let ghost_n = opts.get("ghostN").cloned().unwrap_or(40.0) as usize;
        let particles_per_orbit = opts.get("particles").cloned().unwrap_or(3.0) as usize;

        let yaw = time * 0.12;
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

        let mut particles = Vec::with_capacity(orbit_n * (ghost_n + particles_per_orbit));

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
            let ghost_r = opts.get("ghostR").cloned().unwrap_or(0.9);
            let ghost_a = opts.get("ghostA").cloned().unwrap_or(0.5);

            // Anillo fantasma tenue
            for k in 0..ghost_n {
                let a = (k as f32 / ghost_n as f32) * 2.0 * std::f32::consts::PI;
                let rx = (ux * a.cos() + vx * a.sin()) * ro;
                let ry = (uy * a.cos() + vy * a.sin()) * ro;
                let rz = (uz * a.cos() + vz * a.sin()) * ro;

                let (x, y, z) = transform_3d(rx, ry, rz);
                let depth = (z / ro + 1.0) / 2.0;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: ghost_r * rs,
                    white: 0.72,
                    alpha: ghost_a * (0.4 + 0.6 * depth),
                });
            }

            // Partículas grandes aceleradas
            let part_r = opts.get("partR").cloned().unwrap_or(1.2);
            let part_r_depth = opts.get("partRDepth").cloned().unwrap_or(1.6);
            for m in 0..particles_per_orbit {
                let a = time * speed + (m as f32 / particles_per_orbit as f32) * 2.0 * std::f32::consts::PI + h2 * 6.0;
                let rx = (ux * a.cos() + vx * a.sin()) * ro;
                let ry = (uy * a.cos() + vy * a.sin()) * ro;
                let rz = (uz * a.cos() + vz * a.sin()) * ro;

                let (x, y, z) = transform_3d(rx, ry, rz);
                let depth = (z / ro + 1.0) / 2.0;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (part_r + part_r_depth * depth) * rs,
                    white: 0.3 - 0.22 * depth,
                    alpha: 0.95,
                });
            }
        }

        particles
    }
}
