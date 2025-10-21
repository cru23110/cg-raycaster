use raylib::prelude::*;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<Color>,
    pub post_fx_buffer: Vec<Color>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let total_pixels = width * height;
        Framebuffer {
            width,
            height,
            buffer: vec![Color::BLACK; total_pixels],
            post_fx_buffer: vec![Color::BLACK; total_pixels],
        }
    }

    pub fn clear(&mut self, color: Color) {
        for pixel in &mut self.buffer {
            *pixel = color;
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            if index < self.buffer.len() {
                self.buffer[index] = color;
            }
        }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> Color {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            if index < self.buffer.len() {
                return self.buffer[index];
            }
        }
        Color::BLACK
    }

    pub fn render(&self, draw: &mut RaylibDrawHandle, _thread: &RaylibThread) {
        // Renderizar usando rectángulos (más rápido que píxeles individuales)
        let pixel_size = 1; // Tamaño de cada "pixel" renderizado

        for y in (0..self.height).step_by(pixel_size) {
            for x in (0..self.width).step_by(pixel_size) {
                let index = y * self.width + x;
                if index < self.buffer.len() {
                    draw.draw_rectangle(
                        (x as i32),
                        (y as i32),
                        pixel_size as i32,
                        pixel_size as i32,
                        self.buffer[index]
                    );
                }
            }
        }
    }
}
