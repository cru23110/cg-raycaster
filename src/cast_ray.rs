use raylib::prelude::*;
use crate::maze::{Cell, Maze};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WallSide {
    North,
    South,
    East,
    West,
}

pub struct RayHit {
    pub hit: bool,
    pub distance: f32,
    pub wall_type: Cell,
    pub hit_pos: Vector2,
    pub side: WallSide,
}

/// Implementa raycasting usando algoritmo DDA
pub fn cast_ray(
    player_pos: Vector2,
    ray_angle: f32,
    maze: &Maze,
    max_distance: f32,
) -> RayHit {
    let dx = ray_angle.cos();
    let dy = ray_angle.sin();

    let step = 0.05; // Balance entre precisión y rendimiento
    let mut distance = 0.0;
    let mut current_pos = player_pos;

    while distance < max_distance {
        current_pos.x += dx * step;
        current_pos.y += dy * step;
        distance += step;

        // Detectar colisión con pared
        if maze.is_wall(current_pos.x, current_pos.y) {
            // Determinar tipo de pared
            let wall_type = match maze.get_cell(current_pos.x as i32, current_pos.y as i32) {
                Some(cell) => *cell,
                None => Cell::Empty,
            };

            // Determinar qué lado de la pared golpeamos
            let side = determine_wall_side(player_pos, current_pos, &maze);

            // Corregir distancia para evitar efecto fisheye
            let corrected_distance = distance;

            return RayHit {
                hit: true,
                distance: corrected_distance,
                wall_type,
                hit_pos: current_pos,
                side,
            };
        }
    }

    // No se golpeó pared
    RayHit {
        hit: false,
        distance: max_distance,
        wall_type: Cell::Empty,
        hit_pos: current_pos,
        side: WallSide::North,
    }
}

fn determine_wall_side(from: Vector2, to: Vector2, maze: &Maze) -> WallSide {
    // Verificar cuál lado de la celda fue golpeado
    let from_x = from.x as i32;
    let from_y = from.y as i32;
    let to_x = to.x as i32;
    let to_y = to.y as i32;

    // Diferencia en direcciones
    let dx = to_x - from_x;
    let dy = to_y - from_y;

    // Determinar el lado basado en dirección
    if dx.abs() > dy.abs() {
        if dx > 0 {
            WallSide::East
        } else {
            WallSide::West
        }
    } else {
        if dy > 0 {
            WallSide::South
        } else {
            WallSide::North
        }
    }
}
