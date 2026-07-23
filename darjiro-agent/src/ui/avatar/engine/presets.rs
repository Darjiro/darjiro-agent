use super::profiles::{get_base_profiles, ModeOpts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrbState {
    Working,   // Orbits
    Searching, // Globe
    Solving,   // Rubik
    Listening, // Wave
    Composing, // Ribbon
    Shaping,   // Morph 2D
    Shaping3D, // Morph 3D
}

pub struct ResolvedPreset {
    pub mode: &'static str,
    pub speed: f32,
    pub opts: ModeOpts,
}

pub fn resolve_preset(state: OrbState) -> ResolvedPreset {
    let base_profiles = get_base_profiles();

    match state {
        OrbState::Working => {
            let opts = base_profiles.get("orbits").cloned().unwrap_or_default();
            ResolvedPreset {
                mode: "orbits",
                speed: 1.885,
                opts,
            }
        }
        OrbState::Searching => {
            let mut opts = base_profiles.get("globe").cloned().unwrap_or_default();
            opts.insert("scanMul".to_string(), 4.08);
            opts.insert("dimBase".to_string(), 0.45);
            ResolvedPreset {
                mode: "globe",
                speed: 2.015,
                opts,
            }
        }
        OrbState::Solving => {
            let mut opts = base_profiles.get("rubik").cloned().unwrap_or_default();
            opts.insert("moveCount".to_string(), 14.0);
            ResolvedPreset {
                mode: "rubik",
                speed: 1.82,
                opts,
            }
        }
        OrbState::Listening => {
            let opts = base_profiles.get("wave").cloned().unwrap_or_default();
            ResolvedPreset {
                mode: "wave",
                speed: 4.388,
                opts,
            }
        }
        OrbState::Composing => {
            let mut opts = base_profiles.get("ribbon").cloned().unwrap_or_default();
            opts.insert("spin".to_string(), 0.0);
            opts.insert("bandMul".to_string(), 3.9);
            opts.insert("wobMul".to_string(), 1.0);
            ResolvedPreset {
                mode: "ribbon",
                speed: 2.34,
                opts,
            }
        }
        OrbState::Shaping => {
            let mut opts = base_profiles.get("morph").cloned().unwrap_or_default();
            opts.insert("spread".to_string(), 1.45);
            ResolvedPreset {
                mode: "morph",
                speed: 2.405,
                opts,
            }
        }
        OrbState::Shaping3D => {
            let mut opts = base_profiles.get("globe").cloned().unwrap_or_default();
            opts.insert("spin".to_string(), 0.45);
            ResolvedPreset {
                mode: "morph_3d",
                speed: 1.8,
                opts,
            }
        }
    }
}
