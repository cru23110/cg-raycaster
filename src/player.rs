use raylib::prelude::*;
use std::f32::consts::PI;
use crate::maze::Maze;

pub struct Player {
    pub pos: Vector2,
    pub angle: f32,
    pub fov: f32,
    pub move_speed: f32,
    pub rot_speed: f32,
    pub collision_radius: f32,
}

impl Player {
    pub fn new(x: f32, y: f32, angle: f32) -> Self {
        Player {
            pos: Vector2::new(x, y),
            angle,
            fov: PI / 3.0, // 60 grados
            move_speed: 2.5,  // Unidades por segundo
            rot_speed: 2.5,   // Radianes por segundo
            collision_radius: 0.3,
        }
    }

    pub fn update(&mut self, maze: &Maze, handle: &RaylibHandle, delta: f32) {
        // Movimiento adelante/atrás
        if handle.is_key_down(KeyboardKey::KEY_W) || handle.is_key_down(KeyboardKey::KEY_UP) {
            self.move_forward(maze, delta);
        }
        if handle.is_key_down(KeyboardKey::KEY_S) || handle.is_key_down(KeyboardKey::KEY_DOWN) {
            self.move_backward(maze, delta);
        }

        // Rotación (estrafing)
        if handle.is_key_down(KeyboardKey::KEY_A) || handle.is_key_down(KeyboardKey::KEY_LEFT) {
            self.rotate_left(delta);
        }
        if handle.is_key_down(KeyboardKey::KEY_D) || handle.is_key_down(KeyboardKey::KEY_RIGHT) {
            self.rotate_right(delta);
        }

        // Movimiento lateral con Q/E
        if handle.is_key_down(KeyboardKey::KEY_Q) {
            let strafe_angle = self.angle - PI / 2.0;
            self.move_in_direction(maze, strafe_angle, delta);
        }
        if handle.is_key_down(KeyboardKey::KEY_E) {
            let strafe_angle = self.angle + PI / 2.0;
            self.move_in_direction(maze, strafe_angle, delta);
        }
    }

    pub fn move_forward(&mut self, maze: &Maze, delta: f32) {
        let move_amount = self.move_speed * delta;
        let new_x = self.pos.x + self.angle.cos() * move_amount;
        let new_y = self.pos.y + self.angle.sin() * move_amount;

        if !maze.is_wall(new_x, new_y) {
            self.pos.x = new_x;
            self.pos.y = new_y;
        }
    }

    pub fn move_backward(&mut self, maze: &Maze, delta: f32) {
        let move_amount = self.move_speed * delta;
        let new_x = self.pos.x - self.angle.cos() * move_amount;
        let new_y = self.pos.y - self.angle.sin() * move_amount;

        if !maze.is_wall(new_x, new_y) {
            self.pos.x = new_x;
            self.pos.y = new_y;
        }
    }

    pub fn move_in_direction(&mut self, maze: &Maze, direction: f32, delta: f32) {
        let move_amount = self.move_speed * delta;
        let new_x = self.pos.x + direction.cos() * move_amount;
        let new_y = self.pos.y + direction.sin() * move_amount;

        if !maze.is_wall(new_x, new_y) {
            self.pos.x = new_x;
            self.pos.y = new_y;
        }
    }

    pub fn rotate_left(&mut self, delta: f32) {
        self.angle -= self.rot_speed * delta;
    }

    pub fn rotate_right(&mut self, delta: f32) {
        self.angle += self.rot_speed * delta;
    }
}
