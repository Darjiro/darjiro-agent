use eframe::egui;
use super::core::{lerp_particle, make_proj, paint_particles, smooth_step, Particle3D};
use super::presets::{resolve_preset_v2, OrbState};

pub struct AvatarSystemV2 {
    pub current_state: OrbState,
    pub target_state: Option<OrbState>,
    pub transition_progress: f32, // 0.0 -> 1.0
    pub transition_duration: f32, // in seconds (e.g. 0.8s)
    pub last_frame_time: std::time::Instant,
}

impl AvatarSystemV2 {
    pub fn new(initial_state: OrbState) -> Self {
        Self {
            current_state: initial_state,
            target_state: None,
            transition_progress: 0.0,
            transition_duration: 0.8,
            last_frame_time: std::time::Instant::now(),
        }
    }

    pub fn set_state(&mut self, new_state: OrbState) {
        if new_state == self.current_state && self.target_state.is_none() {
            return;
        }

        if let Some(target) = self.target_state {
            if target == new_state {
                return;
            }
        }

        self.target_state = Some(new_state);
        self.transition_progress = 0.0;
    }

    pub fn update_and_draw(
        &mut self,
        painter: &egui::Painter,
        center: egui::Pos2,
        size: f32,
        time: f32,
        accent: egui::Color32,
    ) {
        self.update_and_draw_with_audio(painter, center, size, time, accent, 0.0);
    }

    pub fn update_and_draw_with_audio(
        &mut self,
        painter: &egui::Painter,
        center: egui::Pos2,
        size: f32,
        time: f32,
        accent: egui::Color32,
        audio_level: f32,
    ) {
        let now = std::time::Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        // Avanzar transición si hay un target_state
        if let Some(target) = self.target_state {
            self.transition_progress += dt / self.transition_duration.max(0.05);
            if self.transition_progress >= 1.0 {
                self.current_state = target;
                self.target_state = None;
                self.transition_progress = 0.0;
            }
        }

        let preset_a = resolve_preset_v2(self.current_state);
        let particles_a = preset_a.generator.generate_particles(
            time * preset_a.speed,
            &preset_a.opts,
            size,
            audio_level,
        );

        let final_particles: Vec<Particle3D> = if let Some(target) = self.target_state {
            let preset_b = resolve_preset_v2(target);
            let particles_b = preset_b.generator.generate_particles(
                time * preset_b.speed,
                &preset_b.opts,
                size,
                audio_level,
            );

            let t_eased = smooth_step(self.transition_progress);
            let max_len = particles_a.len().max(particles_b.len());
            let mut blended = Vec::with_capacity(max_len);

            for i in 0..max_len {
                let p_a = particles_a.get(i).copied();
                let p_b = particles_b.get(i).copied();

                let particle = match (p_a, p_b) {
                    (Some(pa), Some(pb)) => lerp_particle(&pa, &pb, t_eased),
                    (Some(pa), None) => {
                        let ghost_target = Particle3D {
                            x: pa.x,
                            y: pa.y,
                            z: pa.z,
                            r: 0.0,
                            white: pa.white,
                            alpha: 0.0,
                        };
                        lerp_particle(&pa, &ghost_target, t_eased)
                    }
                    (None, Some(pb)) => {
                        let ghost_start = Particle3D {
                            x: pb.x,
                            y: pb.y,
                            z: pb.z,
                            r: 0.0,
                            white: pb.white,
                            alpha: 0.0,
                        };
                        lerp_particle(&ghost_start, &pb, t_eased)
                    }
                    (None, None) => continue,
                };

                blended.push(particle);
            }

            blended
        } else {
            particles_a
        };

        let pt = make_proj(0.0, 0.0, center.x, center.y, 1.0);
        let r_min = preset_a.opts.get("rMin").cloned().unwrap_or(0.3);

        paint_particles(painter, &final_particles, &pt, accent, r_min);
    }
}
