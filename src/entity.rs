use raylib::prelude::*;
use crate::maze::Maze;

pub struct Entity {
    pub pos: Vector2,
    pub move_speed: f32,
    pub move_timer: f32,
    pub target_direction: f32, // Ángulo de dirección actual
    pub change_direction_time: f32, // Tiempo para cambiar dirección
}

impl Entity {
    pub fn new(x: f32, y: f32) -> Self {
        Entity {
            pos: Vector2::new(x, y),
            move_speed: 1.0, // Lento, errático
            move_timer: 0.0,
            target_direction: 0.0,
            change_direction_time: 2.0, // Cambia dirección cada 2 segundos
        }
    }

    pub fn update(&mut self, maze: &Maze, delta: f32) {
        self.move_timer += delta;

        // Cambiar dirección aleatoriamente
        if self.move_timer >= self.change_direction_time {
            self.target_direction = (self.move_timer * 3.7) % (std::f32::consts::PI * 2.0);
            self.move_timer = 0.0;
        }

        // Moverse en la dirección actual
        let move_amount = self.move_speed * delta;
        let new_x = self.pos.x + self.target_direction.cos() * move_amount;
        let new_y = self.pos.y + self.target_direction.sin() * move_amount;

        // Solo moverse si no hay pared
        if !maze.is_wall(new_x, new_y) {
            self.pos.x = new_x;
            self.pos.y = new_y;
        } else {
            // Si choca con pared, cambiar dirección inmediatamente
            self.target_direction += std::f32::consts::PI / 2.0;
            self.move_timer = 0.0;
        }
    }

    pub fn distance_to(&self, other_pos: Vector2) -> f32 {
        let dx = self.pos.x - other_pos.x;
        let dy = self.pos.y - other_pos.y;
        (dx * dx + dy * dy).sqrt()
    }
}
