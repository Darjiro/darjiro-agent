use super::core::Particle3D;
use super::profiles::ModeOpts;


pub trait ParticleGenerator: Send + Sync {
    fn generate_particles(&self, time: f32, opts: &ModeOpts, size: f32, audio_level: f32) -> Vec<Particle3D>;
}
