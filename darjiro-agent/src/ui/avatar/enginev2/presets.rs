use super::profiles::{get_base_profiles, ModeOpts};

use super::traits::ParticleGenerator;
use super::generators::{
    globe::GlobeGenerator, morph::MorphGenerator, orbits::OrbitsGenerator,
    pulse_core::PulseCoreGenerator, ribbon::RibbonGenerator, rubik::RubikGenerator,
    wave::WaveGenerator,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrbState {
    Working,   // Orbits
    Searching, // Globe
    Solving,   // Rubik
    Listening, // Wave
    Composing, // Ribbon
    Shaping,   // Morph 2D
    PulseCore, // Voice Volcano Sphere (Speaking)
}

pub struct ResolvedPresetV2 {
    pub mode_name: &'static str,
    pub speed: f32,
    pub opts: ModeOpts,
    pub generator: Box<dyn ParticleGenerator>,
}

pub fn resolve_preset_v2(state: OrbState) -> ResolvedPresetV2 {
    let base_profiles = get_base_profiles();

    match state {
        OrbState::Working => {
            let opts = base_profiles.get("orbits").cloned().unwrap_or_default();
            ResolvedPresetV2 {
                mode_name: "orbits",
                speed: 1.885,
                opts,
                generator: Box::new(OrbitsGenerator),
            }
        }
        OrbState::Searching => {
            let mut opts = base_profiles.get("globe").cloned().unwrap_or_default();
            opts.insert("scanMul".to_string(), 4.08);
            opts.insert("dimBase".to_string(), 0.45);
            ResolvedPresetV2 {
                mode_name: "globe",
                speed: 2.015,
                opts,
                generator: Box::new(GlobeGenerator),
            }
        }
        OrbState::Solving => {
            let mut opts = base_profiles.get("rubik").cloned().unwrap_or_default();
            opts.insert("moveCount".to_string(), 14.0);
            ResolvedPresetV2 {
                mode_name: "rubik",
                speed: 1.82,
                opts,
                generator: Box::new(RubikGenerator),
            }
        }
        OrbState::Listening => {
            let opts = base_profiles.get("wave").cloned().unwrap_or_default();
            ResolvedPresetV2 {
                mode_name: "wave",
                speed: 4.388,
                opts,
                generator: Box::new(WaveGenerator),
            }
        }
        OrbState::Composing => {
            let mut opts = base_profiles.get("ribbon").cloned().unwrap_or_default();
            opts.insert("spin".to_string(), 0.0);
            opts.insert("bandMul".to_string(), 3.9);
            opts.insert("wobMul".to_string(), 1.0);
            ResolvedPresetV2 {
                mode_name: "ribbon",
                speed: 2.34,
                opts,
                generator: Box::new(RibbonGenerator),
            }
        }
        OrbState::Shaping => {
            let mut opts = base_profiles.get("morph").cloned().unwrap_or_default();
            opts.insert("spread".to_string(), 1.45);
            ResolvedPresetV2 {
                mode_name: "morph",
                speed: 2.405,
                opts,
                generator: Box::new(MorphGenerator),
            }
        }
        OrbState::PulseCore => {
            let mut opts = base_profiles.get("ribbon").cloned().unwrap_or_default();
            opts.insert("spin".to_string(), 0.0);
            opts.insert("bandMul".to_string(), 3.9);
            opts.insert("wobMul".to_string(), 1.0);
            ResolvedPresetV2 {
                mode_name: "pulse_core",
                speed: 2.34,
                opts,
                generator: Box::new(PulseCoreGenerator),
            }
        }

    }
}
