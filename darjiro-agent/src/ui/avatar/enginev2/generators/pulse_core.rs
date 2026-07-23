use super::super::core::{fib_dir, radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct PulseCoreGenerator;

impl ParticleGenerator for PulseCoreGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, audio_level: f32) -> Vec<Particle3D> {
        // 1. Respiración de Escala (Scale Breathing): Expansión sutil del 5-8% con el nivel de voz
        let scale_mod = 1.0 + audio_level * 0.08 + (time * 3.5).sin() * 0.02 * audio_level;
        let r_base_sphere = (size / 2.0) * 0.78 * scale_mod;

        // 2. Aceleración de giro suave al hablar
        let spin_mod = 1.0 + audio_level * 0.5;
        let spin = opts.get("spin").cloned().unwrap_or(1.0) * spin_mod;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));

        let yaw = time * 0.1 * spin;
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

        let mut particles = Vec::new();

        // 3. Esfera de fondo Fibonacci (brilla sutilmente al hablar)
        let ghost_n = opts.get("ghostN").cloned().unwrap_or(150.0) as usize;
        for i in 0..ghost_n {
            let d = fib_dir(i, ghost_n);
            let (x, y, z) = transform_3d(d.0 * r_base_sphere, d.1 * r_base_sphere, d.2 * r_base_sphere);
            let depth = (z / r_base_sphere + 1.0) / 2.0;

            particles.push(Particle3D {
                x,
                y,
                z,
                r: (0.8 + audio_level * 0.2) * rs,
                white: 0.78,
                alpha: (0.1 + 0.22 * depth + audio_level * 0.15).clamp(0.0, 1.0),
            });
        }

        // 4. Cinta (Ribbon) de 5 bandas: Geometría 100% limpia con pulso de brillo y tamaño
        let ya = time * 0.24 * spin;
        let ta = 0.55 + 0.3 * (time * 0.18).sin() * spin;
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
                let wob = (0.16 * (a * 3.0 - time * 1.7 + w_f * 0.22).sin() + 0.07 * (a * 5.0 + time * 1.1).sin()) * wob_mul;
                let off = lane_off + wob;

                let rx = ux * a.cos() + vx * a.sin() + nx * off;
                let ry = uy * a.cos() + vy * a.sin() + ny * off;
                let rz = uz * a.cos() + vz * a.sin() + nz * off;
                let l = (rx * rx + ry * ry + rz * rz).sqrt().max(1e-6);

                let (x, y, z) = transform_3d((rx / l) * r_base_sphere, (ry / l) * r_base_sphere, (rz / l) * r_base_sphere);
                let depth = (z / r_base_sphere + 1.0) / 2.0;

                // Intensificación de brillo (glow) y escala armónica con la voz
                let glow_boost = audio_level * 0.35;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (r_base + r_depth * depth) * (1.0 + audio_level * 0.15) * (1.0 - 0.25 * edge) * rs,
                    white: (0.52 - 0.44 * depth + 0.18 * edge + glow_boost).clamp(0.0, 1.0),
                    alpha: (0.4 + 0.6 * depth + audio_level * 0.25).clamp(0.0, 1.0),
                });
            }
        }

        particles
    }
}
