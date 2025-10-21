use raylib::prelude::*;
use crate::maze::Maze;
use std::f32::consts::PI;

pub struct Entity {
    pub pos: Vector2,
    pub move_speed: f32,
    pub move_timer: f32,
    pub target_direction: f32,
    pub change_direction_time: f32,
    pub stuck_counter: i32,
    pub random_seed: f32,
}

impl Entity {
    pub fn new(x: f32, y: f32) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as f32;

        Entity {
            pos: Vector2::new(x, y),
            move_speed: 1.0, // Lento, errático
            move_timer: 0.0,
            target_direction: (seed % 360.0) * PI / 180.0,
            change_direction_time: 2.0, // Cambia dirección cada 2 segundos
            stuck_counter: 0,
            random_seed: seed,
        }
    }

    pub fn update(&mut self, maze: &Maze, delta: f32) {
        self.move_timer += delta;
        self.random_seed += delta * 7.3;

        if self.move_timer >= self.change_direction_time {
            self.target_direction = (self.random_seed * 1.7) % (PI * 2.0);
            self.move_timer = 0.0;
            self.stuck_counter = 0;
        }

        let move_amount = self.move_speed * delta;
        let new_x = self.pos.x + self.target_direction.cos() * move_amount;
        let new_y = self.pos.y + self.target_direction.sin() * move_amount;

        if !maze.is_wall(new_x, new_y) {
            self.pos.x = new_x;
            self.pos.y = new_y;
            self.stuck_counter = 0;
        } else {
            self.stuck_counter += 1;

            if self.stuck_counter > 10 {
                let mut found_direction = false;
                for _ in 0..8 {
                    self.random_seed += 1.234;
                    let test_direction = (self.random_seed * 2.7) % (PI * 2.0);
                    let test_x = self.pos.x + test_direction.cos() * move_amount * 2.0;
                    let test_y = self.pos.y + test_direction.sin() * move_amount * 2.0;

                    if !maze.is_wall(test_x, test_y) {
                        self.target_direction = test_direction;
                        found_direction = true;
                        break;
                    }
                }

                if !found_direction {
                    self.target_direction += PI;
                }

                self.stuck_counter = 0;
                self.move_timer = 0.0;
            } else {
                let turn_angle = (PI / 3.0) + (self.random_seed % 1.0) * (PI / 3.0);
                if (self.random_seed as i32) % 2 == 0 {
                    self.target_direction += turn_angle;
                } else {
                    self.target_direction -= turn_angle;
                }
                self.move_timer = 0.0;
            }
        }

        while self.target_direction < 0.0 {
            self.target_direction += PI * 2.0;
        }
        while self.target_direction > PI * 2.0 {
            self.target_direction -= PI * 2.0;
        }
    }

    pub fn distance_to(&self, other_pos: Vector2) -> f32 {
        let dx = self.pos.x - other_pos.x;
        let dy = self.pos.y - other_pos.y;
        (dx * dx + dy * dy).sqrt()
    }
}
