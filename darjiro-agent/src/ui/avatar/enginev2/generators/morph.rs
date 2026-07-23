use super::super::core::{radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct MorphGenerator;

fn smooth_e(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

type PathPoint = (f32, f32);

fn circle_path(f: f32) -> PathPoint {
    let a = -std::f32::consts::FRAC_PI_2 + f * 2.0 * std::f32::consts::PI;
    (a.cos() * 0.24, a.sin() * 0.24)
}

fn poly_path(verts: &[(f32, f32)], f: f32) -> PathPoint {
    let v_len = verts.len();
    let mut lengths = Vec::with_capacity(v_len);
    let mut total = 0.0;

    for i in 0..v_len {
        let a = verts[i];
        let b = verts[(i + 1) % v_len];
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        lengths.push(l);
        total += l;
    }

    let mut target = f * total;
    let mut i = 0;
    while target > lengths[i] && i < v_len - 1 {
        target -= lengths[i];
        i += 1;
    }

    let a = verts[i];
    let b = verts[(i + 1) % v_len];
    let ff = if lengths[i] > 0.0 { (target / lengths[i]).min(1.0) } else { 0.0 };

    (a.0 + (b.0 - a.0) * ff, a.1 + (b.1 - a.1) * ff)
}

fn triangle_path(f: f32) -> PathPoint {
    let verts = [(0.0, -0.26), (0.24, 0.16), (-0.24, 0.16)];
    poly_path(&verts, f)
}

fn square_path(f: f32) -> PathPoint {
    let verts = [(0.0, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2), (-0.2, -0.2)];
    poly_path(&verts, f)
}

impl ParticleGenerator for MorphGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {

        let hold = 1.4;
        let morph_dur = 0.9;
        let seg_dur = hold + morph_dur;
        let k_count = 3;

        let tc = time % (seg_dur * k_count as f32);
        let k = (tc / seg_dur).floor() as usize;
        let local = tc - k as f32 * seg_dur;
        let m = if local > hold { smooth_e((local - hold) / morph_dur) } else { 0.0 };
        let sprd = opts.get("spread").cloned().unwrap_or(1.45);

        let get_path = |idx: usize, f: f32| -> PathPoint {
            match idx % 3 {
                0 => circle_path(f),
                1 => triangle_path(f),
                _ => square_path(f),
            }
        };

        let m_samples = 160;
        let mut pts = Vec::with_capacity(m_samples);
        for i in 0..m_samples {
            let f = i as f32 / m_samples as f32;
            let a = get_path(k, f);
            let b = get_path(k + 1, f);
            pts.push(((a.0 + (b.0 - a.0) * m) * sprd, (a.1 + (b.1 - a.1) * m) * sprd));
        }

        let mut lengths = Vec::with_capacity(m_samples);
        let mut total = 0.0;
        for i in 0..m_samples {
            let a = pts[i];
            let b = pts[(i + 1) % m_samples];
            let l = (b.0 - a.0).hypot(b.1 - a.1);
            lengths.push(l);
            total += l;
        }

        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
        let icon_d = opts.get("iconD").cloned().unwrap_or(1.0);
        let n_dots = 6.max((48.0 * icon_d).round() as usize);
        let r_dot = 2.2 * rs;
        let pulse = 1.0 + 0.02 * (local * 3.1).sin();

        let mut particles = Vec::with_capacity(n_dots);
        let scale_factor = size * 0.9;

        let mut seg = 0;
        let mut acc = 0.0;
        for k2 in 0..n_dots {
            let target = (k2 as f32 / n_dots as f32) * total;
            while acc + lengths[seg] < target && seg < m_samples - 1 {
                acc += lengths[seg];
                seg += 1;
            }
            let a = pts[seg];
            let b = pts[(seg + 1) % m_samples];
            let f = if lengths[seg] > 0.0 { ((target - acc) / lengths[seg]).min(1.0) } else { 0.0 };

            let x = (a.0 + (b.0 - a.0) * f) * pulse * scale_factor;
            let y = (a.1 + (b.1 - a.1) * f) * pulse * scale_factor;

            particles.push(Particle3D {
                x,
                y,
                z: 0.0,
                r: r_dot,
                white: 0.1,
                alpha: 0.95,
            });
        }

        particles
    }
}
