use eframe::egui;

#[derive(Debug, Clone)]
pub struct Dot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: f32,
    pub white: f32,
    pub alpha: f32,
}

pub type Projector = Box<dyn Fn(f32, f32, f32) -> (f32, f32, f32)>;

/// Hash determinista en [0, 1)
pub fn hash_d(a: f32, b: f32) -> f32 {
    let h = (a * 12.9898 + b * 78.233).sin() * 43758.5453;
    h - h.floor()
}

/// Direcciones estables sobre esfera unitaria (Lattice de Fibonacci)
pub fn fib_dir(i: usize, n: usize) -> (f32, f32, f32) {
    let golden = std::f32::consts::PI * (3.0 - (5.0_f32).sqrt());
    let i_f = i as f32;
    let n_f = n as f32;
    let y = 1.0 - (2.0 * (i_f + 0.5)) / n_f;
    let rad = (1.0 - y * y).max(0.0).sqrt();
    let a = i_f * golden;
    (rad * a.cos(), y, rad * a.sin())
}

/// Distancia angular firmada más corta recortada a (-π, π]
pub fn angle_delta(a: f32, b: f32) -> f32 {
    (a - b).sin().atan2((a - b).cos())
}

/// Proyección ortográfica 3D con giro (yaw) e inclinación (tilt)
pub fn make_proj(yaw: f32, tilt: f32, cx: f32, cy: f32, scale: f32) -> Projector {
    let st = tilt.sin();
    let ct = tilt.cos();
    let sy = yaw.sin();
    let cyw = yaw.cos();

    Box::new(move |x: f32, y: f32, z: f32| {
        let x1 = x * cyw + z * sy;
        let z1 = -x * sy + z * cyw;
        let y1 = y * ct - z1 * st;
        let z2 = y * st + z1 * ct;
        (cx + x1 * scale, cy - y1 * scale, z2)
    })
}

/// Escalado sub-lineal de radios de puntos según el tamaño del contenedor
pub fn radius_scale(size: f32, pow: f32) -> f32 {
    (size / 300.0).powf(pow)
}

/// Pinta la lista de puntos z-sorted en el Painter de egui con efecto neón
pub fn paint_dots(painter: &egui::Painter, mut dots: Vec<Dot>, color_accent: egui::Color32, r_min: f32) {
    // Ordenar por profundidad Z (lejano -> cercano)
    dots.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap_or(std::cmp::Ordering::Equal));

    for d in dots {
        if d.alpha < 0.02 {
            continue;
        }

        let radius = d.r.max(r_min);
        let depth_factor = (d.z / 100.0).clamp(-1.0, 1.0);
        let alpha = (d.alpha * (0.6 + 0.4 * depth_factor)).clamp(0.05, 1.0);

        // Inversión de valor para tema oscuro (estilo thinking-orbs)
        let w = d.white.clamp(0.0, 1.0);
        let inv_w = 1.0 - w;

        let r = (color_accent.r() as f32 * inv_w + 255.0 * w) as u8;
        let g = (color_accent.g() as f32 * inv_w + 255.0 * w) as u8;
        let b = (color_accent.b() as f32 * inv_w + 255.0 * w) as u8;

        let color = egui::Color32::from_rgba_unmultiplied(r, g, b, (alpha * 255.0) as u8);
        painter.circle_filled(egui::pos2(d.x, d.y), radius, color);
    }
}
