use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub struct PostFX {
    pub vhs_enabled: bool,
    pub scanlines_enabled: bool,
    pub chromatic_aberration: f32,
    pub noise_intensity: f32,
    pub vignette_strength: f32,
    pub time: f32,
}

impl PostFX {
    pub fn new() -> Self {
        PostFX {
            vhs_enabled: true,
            scanlines_enabled: true,
            chromatic_aberration: 1.0,
            noise_intensity: 0.05,
            vignette_strength: 0.3,
            time: 0.0,
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.time += delta;
    }
}

pub fn apply_effects(framebuffer: &mut Framebuffer, effects: &PostFX) {
    if effects.vhs_enabled {
        apply_scanlines(framebuffer, effects);
        apply_noise(framebuffer, effects);
        apply_vignette(framebuffer, effects);
    }
}

fn apply_scanlines(framebuffer: &mut Framebuffer, effects: &PostFX) {
    if !effects.scanlines_enabled {
        return;
    }

    for y in 0..framebuffer.height {
        // Cada N píxeles, oscurecer la línea
        if (y as i32 % 3) == 0 {
            for x in 0..framebuffer.width {
                let idx = y * framebuffer.width + x;
                let current = framebuffer.buffer[idx];
                framebuffer.buffer[idx] = Color::new(
                    (current.r as f32 * 0.7) as u8,
                    (current.g as f32 * 0.7) as u8,
                    (current.b as f32 * 0.7) as u8,
                    current.a,
                );
            }
        }
    }
}

fn apply_noise(framebuffer: &mut Framebuffer, effects: &PostFX) {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    for y in 0..framebuffer.height {
        for x in 0..framebuffer.width {
            // Generar ruido pseudo-aleatorio
            let seed = ((x as f32 + effects.time * 100.0) * (y as f32 + effects.time * 50.0)) as u64;
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u64(seed);
            let hash = hasher.finish();
            let noise = ((hash % 256) as f32 / 256.0 - 0.5) * effects.noise_intensity;

            let idx = y * framebuffer.width + x;
            let current = framebuffer.buffer[idx];

            let r = ((current.r as f32) + (noise * 255.0)).clamp(0.0, 255.0) as u8;
            let g = ((current.g as f32) + (noise * 255.0)).clamp(0.0, 255.0) as u8;
            let b = ((current.b as f32) + (noise * 255.0)).clamp(0.0, 255.0) as u8;

            framebuffer.buffer[idx] = Color::new(r, g, b, current.a);
        }
    }
}

fn apply_vignette(framebuffer: &mut Framebuffer, effects: &PostFX) {
    let center_x = framebuffer.width as f32 / 2.0;
    let center_y = framebuffer.height as f32 / 2.0;
    let max_dist = ((center_x * center_x) + (center_y * center_y)).sqrt();

    for y in 0..framebuffer.height {
        for x in 0..framebuffer.width {
            let dist = (((x as f32 - center_x) * (x as f32 - center_x)
                + (y as f32 - center_y) * (y as f32 - center_y))
                .sqrt())
                / max_dist;
            let vignette = 1.0 - (dist * effects.vignette_strength);

            let idx = y * framebuffer.width + x;
            let current = framebuffer.buffer[idx];

            let r = ((current.r as f32) * vignette) as u8;
            let g = ((current.g as f32) * vignette) as u8;
            let b = ((current.b as f32) * vignette) as u8;

            framebuffer.buffer[idx] = Color::new(r, g, b, current.a);
        }
    }
}
