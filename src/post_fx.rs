use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub struct PostFX {
    pub vhs_enabled: bool,
    pub scanlines_enabled: bool,
    pub chromatic_aberration: f32,
    pub noise_intensity: f32,
    pub vignette_strength: f32,
    pub time: f32,
    pub entity_distance: f32, // Distancia a la entidad (para efectos reactivos)
    pub glitch_intensity: f32, // Intensidad de glitches basada en distancia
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
            entity_distance: 100.0, // Lejos por defecto
            glitch_intensity: 0.0,
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.time += delta;
    }

    pub fn set_entity_distance(&mut self, distance: f32) {
        self.entity_distance = distance;

        if distance < 3.0 {
            self.glitch_intensity = 1.0;
            self.noise_intensity = 0.15;
            self.chromatic_aberration = 3.0;
        } else if distance < 8.0 {
            let factor = 1.0 - (distance - 3.0) / 5.0;
            self.glitch_intensity = factor * 0.6;
            self.noise_intensity = 0.05 + factor * 0.08;
            self.chromatic_aberration = 1.0 + factor * 2.0;
        } else {
            self.glitch_intensity = 0.1;
            self.noise_intensity = 0.05;
            self.chromatic_aberration = 1.0;
        }
    }
}

pub fn apply_effects(framebuffer: &mut Framebuffer, effects: &PostFX) {
    if effects.vhs_enabled {
        apply_chromatic_aberration(framebuffer, effects);
        apply_vhs_tracking_lines(framebuffer, effects);
        apply_horizontal_glitch(framebuffer, effects);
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

// VHS tracking lines effect
fn apply_vhs_tracking_lines(framebuffer: &mut Framebuffer, effects: &PostFX) {
    let line_speed = 50.0;
    let line_height = 2;

    let line_y = ((effects.time * line_speed) as i32 % framebuffer.height as i32) as usize;

    for offset in 0..line_height {
        let y = (line_y + offset) % framebuffer.height;
        for x in 0..framebuffer.width {
            let idx = y * framebuffer.width + x;
            let current = framebuffer.buffer[idx];

            framebuffer.buffer[idx] = Color::new(
                (current.r as f32 * 0.5) as u8,
                (current.g as f32 * 0.5) as u8,
                (current.b as f32 * 0.5) as u8,
                current.a,
            );
        }
    }

    if effects.glitch_intensity > 0.3 {
        let num_static_lines = (effects.glitch_intensity * 5.0) as usize;
        for i in 0..num_static_lines {
            let static_y = ((effects.time * 30.0 + i as f32 * 73.5) as usize) % framebuffer.height;
            for x in 0..framebuffer.width {
                let idx = static_y * framebuffer.width + x;
                let current = framebuffer.buffer[idx];

                framebuffer.buffer[idx] = Color::new(
                    (current.r as f32 * 0.6) as u8,
                    (current.g as f32 * 0.6) as u8,
                    (current.b as f32 * 0.6) as u8,
                    current.a,
                );
            }
        }
    }
}

// Horizontal line glitch effect
fn apply_horizontal_glitch(framebuffer: &mut Framebuffer, effects: &PostFX) {
    if effects.glitch_intensity < 0.1 {
        return;
    }

    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    let temp_buffer = framebuffer.buffer.clone();

    for y in 0..framebuffer.height {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64((y as f32 + effects.time * 100.0) as u64);
        let hash = hasher.finish();

        let glitch_chance = (hash % 100) as f32 / 100.0;

        if glitch_chance < effects.glitch_intensity * 0.3 {
            let shift = ((hash % 20) as i32 - 10) as i32;

            for x in 0..framebuffer.width {
                let source_x = ((x as i32 + shift).rem_euclid(framebuffer.width as i32)) as usize;
                let dest_idx = y * framebuffer.width + x;
                let source_idx = y * framebuffer.width + source_x;

                framebuffer.buffer[dest_idx] = temp_buffer[source_idx];
            }
        }
    }
}

// Chromatic aberration effect (RGB channel separation)
fn apply_chromatic_aberration(framebuffer: &mut Framebuffer, effects: &PostFX) {
    if effects.chromatic_aberration < 1.5 {
        return;
    }

    let temp_buffer = framebuffer.buffer.clone();
    let shift = (effects.chromatic_aberration as i32).min(5);

    for y in 0..framebuffer.height {
        for x in 0..framebuffer.width {
            let idx = y * framebuffer.width + x;

            let r_x = (x as i32 - shift).max(0) as usize;
            let r_idx = y * framebuffer.width + r_x.min(framebuffer.width - 1);

            let g_idx = idx;

            let b_x = (x as i32 + shift).min(framebuffer.width as i32 - 1) as usize;
            let b_idx = y * framebuffer.width + b_x;

            framebuffer.buffer[idx] = Color::new(
                temp_buffer[r_idx].r,
                temp_buffer[g_idx].g,
                temp_buffer[b_idx].b,
                255,
            );
        }
    }
}
