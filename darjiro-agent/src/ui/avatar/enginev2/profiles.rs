use std::collections::HashMap;

pub type ModeOpts = HashMap<String, f32>;

pub fn get_base_profiles() -> HashMap<String, ModeOpts> {
    let mut profiles = HashMap::new();

    // Globe (Searching)
    let mut globe = HashMap::new();
    globe.insert("latRings".to_string(), 17.0);
    globe.insert("lonDensity".to_string(), 44.0);
    globe.insert("rBase".to_string(), 0.6);
    globe.insert("rDepth".to_string(), 1.7);
    globe.insert("rBoost".to_string(), 1.0);
    globe.insert("inkFar".to_string(), 0.62);
    globe.insert("inkSpan".to_string(), 0.54);
    globe.insert("rsPow".to_string(), 0.6);
    globe.insert("rMin".to_string(), 0.3);
    profiles.insert("globe".to_string(), globe);

    // Orbits (Working)
    let mut orbits = HashMap::new();
    orbits.insert("orbitN".to_string(), 12.0);
    orbits.insert("ghostN".to_string(), 40.0);
    orbits.insert("ghostR".to_string(), 0.9);
    orbits.insert("ghostA".to_string(), 0.5);
    orbits.insert("particles".to_string(), 3.0);
    orbits.insert("partR".to_string(), 1.2);
    orbits.insert("partRDepth".to_string(), 1.6);
    orbits.insert("rsPow".to_string(), 0.6);
    orbits.insert("rMin".to_string(), 0.3);
    profiles.insert("orbits".to_string(), orbits);

    // Rubik (Solving)
    let mut rubik = HashMap::new();
    rubik.insert("latRings".to_string(), 15.0);
    rubik.insert("lonDensity".to_string(), 40.0);
    rubik.insert("moveCount".to_string(), 14.0);
    rubik.insert("rBase".to_string(), 0.6);
    rubik.insert("rDepth".to_string(), 1.7);
    rubik.insert("rActive".to_string(), 0.3);
    rubik.insert("inkFar".to_string(), 0.62);
    rubik.insert("inkSpan".to_string(), 0.54);
    rubik.insert("rsPow".to_string(), 0.6);
    rubik.insert("rMin".to_string(), 0.3);
    profiles.insert("rubik".to_string(), rubik);

    // Wave (Listening)
    let mut wave = HashMap::new();
    wave.insert("rings".to_string(), 15.0);
    wave.insert("lonDensity".to_string(), 40.0);
    wave.insert("rBase".to_string(), 0.6);
    wave.insert("rDepth".to_string(), 1.7);
    wave.insert("rsPow".to_string(), 0.6);
    wave.insert("rMin".to_string(), 0.3);
    profiles.insert("wave".to_string(), wave);

    // Ribbon (Composing)
    let mut ribbon = HashMap::new();
    ribbon.insert("lanes".to_string(), 5.0);
    ribbon.insert("segs".to_string(), 88.0);
    ribbon.insert("ghostN".to_string(), 150.0);
    ribbon.insert("rBase".to_string(), 1.1);
    ribbon.insert("rDepth".to_string(), 1.7);
    ribbon.insert("rsPow".to_string(), 0.6);
    ribbon.insert("rMin".to_string(), 0.3);
    profiles.insert("ribbon".to_string(), ribbon);

    // Morph (Shaping)
    let mut morph = HashMap::new();
    morph.insert("rDot".to_string(), 0.021);
    morph.insert("iconD".to_string(), 1.0);
    morph.insert("rMin".to_string(), 0.25);
    profiles.insert("morph".to_string(), morph);

    profiles
}
