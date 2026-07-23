use super::super::core::{hash_d, radius_scale, Particle3D};
use super::super::traits::ParticleGenerator;
use crate::ui::avatar::enginev2::profiles::ModeOpts;


pub struct RubikGenerator;

struct Move {
    axis: usize,
    lo: f32,
    hi: f32,
    ang: f32,
}

struct SolveCycle {
    amount: Vec<f32>,
    active: i32,
}

fn solve_cycle(time: f32, count: usize, slot_dur: f32, rest: f32) -> SolveCycle {
    let count_f = count as f32;
    let cyc = 2.0 * count_f * slot_dur + rest;
    let tc = time % cyc;
    let mut amount = vec![0.0; count];
    let mut active = -1;

    if tc < 2.0 * count_f * slot_dur {
        let slot = (tc / slot_dur).floor() as usize;
        let p = (tc - slot as f32 * slot_dur) / slot_dur;
        let cl = 1.0_f32.min(p / 0.7);
        let ep = 1.0 - (1.0 - cl).powi(3);

        if slot < count {
            for i in 0..slot {
                amount[i] = 1.0;
            }
            amount[slot] = ep;
            active = slot as i32;
        } else {
            let u = 2 * count - 1 - slot;
            for i in 0..u {
                amount[i] = 1.0;
            }
            amount[u] = 1.0 - ep;
            active = u as i32;
        }
    }

    SolveCycle { amount, active }
}

fn make_moves(count: usize) -> Vec<Move> {
    let mut moves = Vec::with_capacity(count);
    for i in 0..count {
        let i_f = i as f32;
        let axis = (hash_d(i_f, 2.3) * 3.0).floor().min(2.0) as usize;
        let lo = -1.0 + 0.5 * (hash_d(i_f, 5.9) * 4.0).floor().min(3.0);
        let dir = if hash_d(i_f, 7.7) < 0.5 { 1.0 } else { -1.0 };
        moves.push(Move {
            axis,
            lo,
            hi: lo + 0.5,
            ang: (dir * std::f32::consts::PI) / 2.0,
        });
    }
    moves
}

fn apply_moves(pt3: (f32, f32, f32), moves: &[Move], sc: &SolveCycle) -> (f32, f32, f32, bool) {
    let (mut x, mut y, mut z) = pt3;
    let mut in_active = false;

    for (i, mv) in moves.iter().enumerate() {
        if sc.amount[i] <= 0.0 {
            continue;
        }
        let coord = match mv.axis {
            0 => x,
            1 => y,
            _ => z,
        };

        if coord < mv.lo || coord >= mv.hi {
            continue;
        }
        if i as i32 == sc.active {
            in_active = true;
        }

        let a = mv.ang * sc.amount[i];
        let ca = a.cos();
        let sa = a.sin();

        if mv.axis == 0 {
            let y2 = y * ca - z * sa;
            z = y * sa + z * ca;
            y = y2;
        } else if mv.axis == 1 {
            let x2 = x * ca + z * sa;
            z = -x * sa + z * ca;
            x = x2;
        } else {
            let x2 = x * ca - y * sa;
            y = x * sa + y * ca;
            x = x2;
        }
    }

    (x, y, z, in_active)
}

impl ParticleGenerator for RubikGenerator {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, _audio_level: f32) -> Vec<Particle3D> {

        let r_base_sphere = (size / 2.0) * 0.82;
        let rs = radius_scale(size, opts.get("rsPow").cloned().unwrap_or(0.6));
        let move_count = opts.get("moveCount").cloned().unwrap_or(14.0) as usize;
        let moves = make_moves(move_count);
        let sc = solve_cycle(time, move_count, 0.42, 1.2);

        let lat_rings = opts.get("latRings").cloned().unwrap_or(15.0) as usize;
        let lon_density = opts.get("lonDensity").cloned().unwrap_or(40.0) as usize;

        let yaw = time * 0.55;
        let tilt = 0.35 + 0.1 * (time * 0.9).sin();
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

        let r_base = opts.get("rBase").cloned().unwrap_or(0.6);
        let r_depth = opts.get("rDepth").cloned().unwrap_or(1.7);
        let r_active = opts.get("rActive").cloned().unwrap_or(0.3);
        let ink_far = opts.get("inkFar").cloned().unwrap_or(0.62);
        let ink_span = opts.get("inkSpan").cloned().unwrap_or(0.54);

        let mut particles = Vec::new();

        for li in 0..=lat_rings {
            let lat = -std::f32::consts::FRAC_PI_2 + (li as f32 / lat_rings as f32) * std::f32::consts::PI;
            let cos_lat = lat.cos();
            let sin_lat = lat.sin();
            let lon_count = 1.max((cos_lat.abs() * lon_density as f32).round() as usize);

            for lj in 0..lon_count {
                let lon = (lj as f32 / lon_count as f32) * 2.0 * std::f32::consts::PI;
                let (rx, ry, rz, in_active) = apply_moves((cos_lat * lon.cos(), sin_lat, cos_lat * lon.sin()), &moves, &sc);

                let (x, y, z) = transform_3d(rx * r_base_sphere, ry * r_base_sphere, rz * r_base_sphere);
                let depth = (z / r_base_sphere + 1.0) / 2.0;

                particles.push(Particle3D {
                    x,
                    y,
                    z,
                    r: (r_base + r_depth * depth + if in_active { r_active } else { 0.0 }) * rs,
                    white: ink_far - ink_span * depth - if in_active { 0.14 } else { 0.0 },
                    alpha: 0.9,
                });
            }
        }

        particles
    }
}
