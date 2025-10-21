// Sistema de audio - placeholder para ahora
// Raylib maneja audio, pero estos placeholders permiten compilar sin archivos de audio

#[allow(dead_code)]
pub struct AudioSystem {
    pub ambient_enabled: bool,
    pub random_timer: f32,
}

impl AudioSystem {
    pub fn new() -> Self {
        AudioSystem {
            ambient_enabled: true,
            random_timer: 0.0,
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.random_timer += delta;

        // Reproducir sonidos aleatorios cada X segundos
        if self.random_timer > 5.0 {
            self.play_random_ambient();
            self.random_timer = 0.0;
        }
    }

    pub fn play_footstep(&self) {
        // Placeholder: reproducir sonido de pasos
    }

    pub fn play_wall_hit(&self) {
        // Placeholder: reproducir sonido de golpe contra pared
    }

    pub fn play_random_ambient(&self) {
        // Placeholder: reproducir sonidos aleatorios inquietantes
    }

    pub fn set_ambient_volume(&mut self, _volume: f32) {
        // Placeholder: ajustar volumen
    }
}
