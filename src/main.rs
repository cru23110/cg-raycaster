mod framebuffer;
mod maze;
mod player;
mod line;
mod cast_ray;
mod post_fx;
mod audio;
mod entity;

use raylib::prelude::*;
use std::f32::consts::PI;

use framebuffer::Framebuffer;
use maze::Maze;
use player::Player;
use post_fx::PostFX;
use audio::AudioSystem;
use entity::Entity;

const SCREEN_WIDTH: i32 = 640;
const SCREEN_HEIGHT: i32 = 480;
const MAX_RAY_DISTANCE: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum GameState {
    Menu,
    Playing,
    Win,
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("Raycaster - Analog Horror")
        .build();

    rl.set_target_fps(60);

    let maze = match Maze::load_from_file("maze.txt") {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error loading maze: {}", e);
            create_test_maze()
        }
    };

    let (start_x, start_y) = find_start_position(&maze);
    let mut player = Player::new(start_x, start_y, 0.0);

    let (entity_x, entity_y) = find_entity_position(&maze, start_x, start_y);
    let mut entity = Entity::new(entity_x, entity_y);

    let mut framebuffer = Framebuffer::new(SCREEN_WIDTH as usize, SCREEN_HEIGHT as usize);
    let mut post_fx = PostFX::new();
    let mut audio_system = AudioSystem::new();

    let mut game_state = GameState::Menu;
    let mut win_timer = 0.0;
    let mut music_started = false;

    while !rl.window_should_close() {
        let delta = rl.get_frame_time();

        match game_state {
            GameState::Menu => {
                if rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
                    game_state = GameState::Playing;
                    if !music_started {
                        audio_system.start_music();
                        music_started = true;
                    }
                }
            }
            GameState::Playing => {
                player.update(&maze, &rl, delta);
                entity.update(&maze, delta);

                let distance = entity.distance_to(player.pos);

                let time = rl.get_time() as f32;
                audio_system.update(delta, distance, time);
                post_fx.update(delta);
                post_fx.set_entity_distance(distance);

                if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    game_state = GameState::Win;
                    win_timer = 0.0;
                }
            }
            GameState::Win => {
                win_timer += delta;
                if rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                    || win_timer > 3.0
                    || rl.is_key_pressed(KeyboardKey::KEY_ESCAPE)
                {
                    game_state = GameState::Menu;
                    player = Player::new(start_x, start_y, 0.0);
                }
            }
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        match game_state {
            GameState::Menu => {
                draw_menu(&mut d);
            }
            GameState::Playing => {
                render_3d_view(&player, &maze, &mut framebuffer);
                render_entity(&player, &entity, &mut framebuffer, &maze);
                post_fx::apply_effects(&mut framebuffer, &post_fx);
                framebuffer.render(&mut d, &thread);
                draw_hud(&mut d, &player, &maze, &entity);
            }
            GameState::Win => {
                draw_win_screen(&mut d, win_timer);
            }
        }

        // Dibujar FPS
        d.draw_text(
            &format!("FPS: {}", d.get_fps()),
            10,
            10,
            20,
            Color::GREEN,
        );
    }
}

fn render_3d_view(player: &Player, maze: &Maze, framebuffer: &mut Framebuffer) {
    framebuffer.clear(Color::new(20, 20, 25, 255));

    let fov = player.fov;
    let start_angle = player.angle - fov / 2.0;

    for x in 0..framebuffer.width {
        let ray_angle = start_angle + (x as f32 / framebuffer.width as f32) * fov;
        let hit = cast_ray::cast_ray(player.pos, ray_angle, maze, MAX_RAY_DISTANCE);

        if hit.hit {
            let corrected_distance = hit.distance * (ray_angle - player.angle).cos();

            let wall_height = if corrected_distance > 0.1 {
                (framebuffer.height as f32 / corrected_distance) as i32
            } else {
                framebuffer.height as i32
            };

            let color = get_wall_color(hit.wall_type);
            let distance_factor = (MAX_RAY_DISTANCE - corrected_distance.min(MAX_RAY_DISTANCE))
                / MAX_RAY_DISTANCE;
            let lit_color = apply_distance_lighting(color, distance_factor);

            let start_y = ((framebuffer.height as i32 - wall_height) / 2).max(0);
            let end_y = (start_y + wall_height).min(framebuffer.height as i32);

            for y in start_y..end_y {
                if y >= 0 && y < framebuffer.height as i32 {
                    framebuffer.set_pixel(x, y as usize, lit_color);
                }
            }

            for y in 0..start_y {
                if y >= 0 {
                    framebuffer.set_pixel(x, y as usize, Color::new(10, 10, 15, 255));
                }
            }

            for y in end_y..framebuffer.height as i32 {
                if y >= 0 && y < framebuffer.height as i32 {
                    framebuffer.set_pixel(x, y as usize, Color::new(15, 15, 20, 255));
                }
            }
        }
    }
}

fn get_wall_color(wall_type: maze::Cell) -> Color {
    use maze::Cell;
    match wall_type {
        Cell::WallP => Color::new(139, 69, 69, 255), // Marrón oscuro
        Cell::WallG => Color::new(85, 107, 47, 255), // Verde oscuro
        Cell::WallPipe => Color::new(70, 130, 180, 255), // Azul acero
        Cell::WallPlus => Color::new(128, 128, 0, 255), // Olivio
        Cell::WallMinus => Color::new(101, 67, 33, 255), // Marrón rojizo
        Cell::Empty => Color::BLACK,
    }
}

fn apply_distance_lighting(color: Color, factor: f32) -> Color {
    let factor = factor.clamp(0.2, 1.0); // Mínimo 20% de brillo
    Color::new(
        ((color.r as f32) * factor) as u8,
        ((color.g as f32) * factor) as u8,
        ((color.b as f32) * factor) as u8,
        color.a,
    )
}

fn find_start_position(maze: &Maze) -> (f32, f32) {
    for y in 0..maze.height {
        for x in 0..maze.width {
            if let Some(maze::Cell::Empty) = maze.get_cell(x as i32, y as i32) {
                return (x as f32 + 0.5, y as f32 + 0.5);
            }
        }
    }
    (1.5, 1.5)
}

fn create_test_maze() -> Maze {
    let data = vec![
        vec![
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
        ],
        vec![
            maze::Cell::WallP,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::WallG,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::WallP,
        ],
        vec![
            maze::Cell::WallP,
            maze::Cell::Empty,
            maze::Cell::WallPipe,
            maze::Cell::Empty,
            maze::Cell::WallG,
            maze::Cell::Empty,
            maze::Cell::WallPlus,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::WallP,
        ],
        vec![
            maze::Cell::WallP,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::WallP,
        ],
        vec![
            maze::Cell::WallP,
            maze::Cell::Empty,
            maze::Cell::WallMinus,
            maze::Cell::Empty,
            maze::Cell::Empty,
            maze::Cell::WallG,
            maze::Cell::Empty,
            maze::Cell::WallPipe,
            maze::Cell::Empty,
            maze::Cell::WallP,
        ],
        vec![
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
            maze::Cell::WallP,
        ],
    ];

    Maze {
        width: 10,
        height: 6,
        data,
    }
}

fn draw_menu(d: &mut RaylibDrawHandle) {
    d.clear_background(Color::BLACK);

    let time = d.get_time() as f32;

    // Efecto de parpadeo sinusoidal
    let flicker = ((time * 4.0).sin() * 0.5 + 0.5) > 0.5;
    let title_color = if flicker {
        Color::new(0, 255, 0, 255)
    } else {
        Color::new(0, 180, 0, 200)
    };

    // Dibujar título con efecto glitch ocasional
    let glitch_offset = if ((time * 10.0) as i32 % 50) > 40 {
        (((time * 200.0) as i32) % 5) - 2
    } else {
        0
    };

    let title = "RAYCASTER";
    let title_width = title.len() as i32 * 20;
    let title_x = (SCREEN_WIDTH - title_width) / 2;
    let title_y = SCREEN_HEIGHT / 2 - 100;

    // Dibujar título principal
    d.draw_text(title, title_x, title_y, 40, title_color);

    // Dibujar glitch del título
    if glitch_offset != 0 {
        d.draw_text(
            title,
            title_x + glitch_offset,
            title_y + 2,
            40,
            Color::new(255, 0, 0, 100),
        );
    }

    // Línea de escaneo horizontal
    for y in (0..SCREEN_HEIGHT).step_by(3) {
        d.draw_line(0, y, SCREEN_WIDTH, y, Color::new(0, 0, 0, 50));
    }

    // Subtítulo con timestamp corrupto
    let subtitle = "FOUND FOOTAGE - DATE: [█ ██ ██]";
    let subtitle_width = subtitle.len() as i32 * 8;
    d.draw_text(
        subtitle,
        (SCREEN_WIDTH - subtitle_width) / 2,
        SCREEN_HEIGHT / 2 - 20,
        16,
        Color::new(100, 100, 100, 200),
    );

    // Instrucción con parpadeo
    let instruction = "PRESS ENTER TO START";
    let instruction_width = instruction.len() as i32 * 10;
    let instr_color = if flicker {
        Color::new(0, 255, 0, 255)
    } else {
        Color::new(0, 150, 0, 150)
    };
    d.draw_text(
        instruction,
        (SCREEN_WIDTH - instruction_width) / 2,
        SCREEN_HEIGHT / 2 + 40,
        20,
        instr_color,
    );

    // Texto adicional
    let warning = "WARNING: ANALOG HORROR CONTENT";
    let warning_width = warning.len() as i32 * 6;
    d.draw_text(
        warning,
        (SCREEN_WIDTH - warning_width) / 2,
        SCREEN_HEIGHT / 2 + 100,
        12,
        Color::new(200, 50, 50, 150),
    );

    // Ruido VHS - barras de estática
    for i in 0..50 {
        let noise_y = (((time * 50.0 + i as f32) as i32) % SCREEN_HEIGHT);
        let noise_x = (i * 20) % SCREEN_WIDTH;
        let noise_width = 30 + ((time as i32 + i as i32) % 20);
        d.draw_rectangle(
            noise_x,
            noise_y,
            noise_width,
            2,
            Color::new(255, 255, 255, ((100.0 * (time * 5.0).sin()) as u8).saturating_add(50)),
        );
    }

    // Puntos de interferencia aleatoria
    for i in 0..30 {
        let x = ((i as i32 * 137 + (time as i32 * 17)) % SCREEN_WIDTH);
        let y = ((i as i32 * 211 + (time as i32 * 23)) % SCREEN_HEIGHT);
        let alpha = ((200.0 + 55.0 * (time * 3.0 + i as f32).sin()) as u8);
        d.draw_pixel(x, y, Color::new(255, 255, 255, alpha));
    }
}

fn draw_win_screen(d: &mut RaylibDrawHandle, timer: f32) {
    let time = d.get_time() as f32;
    let intensity = (timer * 2.0).min(1.0); // Fade in

    d.clear_background(Color::BLACK);

    // Efecto de estática incrementando
    let static_intensity = 0.5 + timer * 0.3;
    for i in 0..(50 + (timer as i32 * 20).max(0)) {
        let x = ((i as i32 * 37 + (time as i32 * 50)) % SCREEN_WIDTH);
        let y = ((i as i32 * 73 + (time as i32 * 73)) % SCREEN_HEIGHT);
        let alpha = ((200.0 * static_intensity).min(255.0) as u8);
        d.draw_pixel(x, y, Color::new(255, 255, 255, alpha));
    }

    // Líneas de escaneo
    for y in (0..SCREEN_HEIGHT).step_by(2) {
        d.draw_line(
            0,
            y,
            SCREEN_WIDTH,
            y,
            Color::new(0, 0, 0, ((100.0 * intensity) as u8)),
        );
    }

    let title = "FOOTAGE ENDS";
    let title_width = title.len() as i32 * 16;
    d.draw_text(
        title,
        (SCREEN_WIDTH - title_width) / 2,
        SCREEN_HEIGHT / 2 - 80,
        40,
        Color::new(
            255,
            ((100.0 * intensity) as u8),
            ((100.0 * intensity) as u8),
            255,
        ),
    );

    let subtitle = "YOU ESCAPED";
    let subtitle_width = subtitle.len() as i32 * 12;
    d.draw_text(
        subtitle,
        (SCREEN_WIDTH - subtitle_width) / 2,
        SCREEN_HEIGHT / 2 - 20,
        32,
        Color::new(0, 255, 0, ((255.0 * intensity) as u8)),
    );

    // Timestamp corrupto
    let timestamp = "TIME: [████] RECORDING: ENDED";
    let ts_width = timestamp.len() as i32 * 6;
    d.draw_text(
        timestamp,
        (SCREEN_WIDTH - ts_width) / 2,
        SCREEN_HEIGHT / 2 + 30,
        12,
        Color::new(100, 100, 100, ((150.0 * intensity) as u8)),
    );

    let instruction = "PRESS ENTER TO RETURN";
    let instruction_width = instruction.len() as i32 * 8;
    d.draw_text(
        instruction,
        (SCREEN_WIDTH - instruction_width) / 2,
        SCREEN_HEIGHT / 2 + 80,
        16,
        Color::new(0, 200, 0, ((200.0 * intensity) as u8)),
    );

    // Fundido a blanco en los últimos segundos
    if timer > 2.0 {
        let fade = ((timer - 2.0) * 0.5).min(1.0);
        d.draw_rectangle(
            0,
            0,
            SCREEN_WIDTH,
            SCREEN_HEIGHT,
            Color::new(255, 255, 255, (fade * 100.0) as u8),
        );
    }
}

fn draw_hud(d: &mut RaylibDrawHandle, player: &Player, maze: &Maze, entity: &Entity) {
    // Minimap en esquina superior derecha
    let minimap_size = 150;
    let minimap_x = SCREEN_WIDTH - minimap_size - 10;
    let minimap_y = 40; // Debajo del FPS
    let cell_size = minimap_size / maze.width.max(maze.height) as i32;

    // Fondo semi-transparente
    d.draw_rectangle(
        minimap_x - 5,
        minimap_y - 5,
        minimap_size + 10,
        minimap_size + 10,
        Color::new(0, 0, 0, 180),
    );

    // Dibujar borde
    d.draw_rectangle_lines(
        minimap_x - 5,
        minimap_y - 5,
        minimap_size + 10,
        minimap_size + 10,
        Color::new(0, 150, 0, 255),
    );

    // Dibujar celdas del laberinto
    for y in 0..maze.height {
        for x in 0..maze.width {
            let px = minimap_x + (x as i32) * cell_size;
            let py = minimap_y + (y as i32) * cell_size;

            let color = match maze.get_cell(x as i32, y as i32) {
                Some(maze::Cell::Empty) => Color::new(20, 20, 20, 255),
                Some(_) => Color::new(60, 60, 60, 255), // Paredes en gris
                None => Color::BLACK,
            };

            d.draw_rectangle(px, py, cell_size, cell_size, color);
        }
    }

    // Dibujar entidad (punto rojo)
    let entity_x = minimap_x + (entity.pos.x * cell_size as f32) as i32;
    let entity_y = minimap_y + (entity.pos.y * cell_size as f32) as i32;
    d.draw_circle(entity_x, entity_y, 3.0, Color::new(200, 50, 50, 255));

    // Dibujar jugador (punto verde con dirección)
    let player_x = minimap_x + (player.pos.x * cell_size as f32) as i32;
    let player_y = minimap_y + (player.pos.y * cell_size as f32) as i32;
    d.draw_circle(player_x, player_y, 4.0, Color::new(0, 255, 0, 255));

    // Línea de dirección del jugador
    let dir_length = 8.0;
    let end_x = player_x + (player.angle.cos() * dir_length) as i32;
    let end_y = player_y + (player.angle.sin() * dir_length) as i32;
    d.draw_line(player_x, player_y, end_x, end_y, Color::new(0, 255, 0, 255));

    // Etiqueta
    d.draw_text("MAP", minimap_x, minimap_y - 20, 16, Color::new(0, 200, 0, 255));
}

fn find_entity_position(maze: &Maze, player_x: f32, player_y: f32) -> (f32, f32) {
    use std::time::{SystemTime, UNIX_EPOCH};

    // Recopilar todas las posiciones válidas alejadas del jugador
    let mut valid_positions = Vec::new();

    for y in 0..maze.height {
        for x in 0..maze.width {
            if let Some(maze::Cell::Empty) = maze.get_cell(x as i32, y as i32) {
                let entity_x = x as f32 + 0.5;
                let entity_y = y as f32 + 0.5;

                // Verificar que esté lejos del jugador (mínimo 5 unidades)
                let dx = entity_x - player_x;
                let dy = entity_y - player_y;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance > 5.0 {
                    valid_positions.push((entity_x, entity_y));
                }
            }
        }
    }

    // Elegir una posición aleatoria de las válidas
    if !valid_positions.is_empty() {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as usize;
        let index = seed % valid_positions.len();
        valid_positions[index]
    } else {
        // Fallback si no hay posiciones válidas
        (player_x + 5.0, player_y + 5.0)
    }
}

fn render_entity(player: &Player, entity: &Entity, framebuffer: &mut Framebuffer, maze: &Maze) {
    // Calcular vector desde jugador a entidad
    let dx = entity.pos.x - player.pos.x;
    let dy = entity.pos.y - player.pos.y;
    let distance = (dx * dx + dy * dy).sqrt();

    // No renderizar si está muy lejos o muy cerca
    if distance > MAX_RAY_DISTANCE || distance < 0.5 {
        return;
    }

    // Calcular ángulo de la entidad respecto al jugador
    let entity_angle = dy.atan2(dx);
    let mut relative_angle = entity_angle - player.angle;

    // Normalizar ángulo a [-PI, PI]
    while relative_angle > PI {
        relative_angle -= 2.0 * PI;
    }
    while relative_angle < -PI {
        relative_angle += 2.0 * PI;
    }

    // Solo renderizar si está en el FOV
    let half_fov = player.fov / 2.0;
    if relative_angle < -half_fov || relative_angle > half_fov {
        return;
    }

    // OCLUSIÓN: Verificar si hay una pared entre el jugador y la entidad
    let hit = cast_ray::cast_ray(player.pos, entity_angle, maze, MAX_RAY_DISTANCE);

    // Si el rayo choca con una pared ANTES de llegar a la entidad, no renderizarla
    if hit.hit && hit.distance < distance - 0.3 {
        // Hay una pared bloqueando la vista
        return;
    }

    // Calcular posición en pantalla
    let screen_x = ((relative_angle + half_fov) / player.fov * framebuffer.width as f32) as i32;

    // Calcular tamaño del sprite basado en distancia
    let sprite_height = ((framebuffer.height as f32 / distance) * 1.5) as i32;
    let sprite_width = sprite_height / 2;

    let start_y = (framebuffer.height as i32 - sprite_height) / 2;
    let start_x = screen_x - sprite_width / 2;

    // Color rojo más oscuro y menos transparente para mejor visibilidad
    let base_alpha = 200;
    let entity_color = Color::new(200, 50, 50, base_alpha);

    // Dibujar círculo/esfera simple
    for y in 0..sprite_height {
        for x in 0..sprite_width {
            let px = start_x + x;
            let py = start_y + y;

            if px >= 0 && px < framebuffer.width as i32 && py >= 0 && py < framebuffer.height as i32 {
                // Dibujar forma circular
                let cx = x as f32 - sprite_width as f32 / 2.0;
                let cy = y as f32 - sprite_height as f32 / 2.0;
                let circle_dist = (cx * cx / (sprite_width as f32 / 2.0).powi(2)
                    + cy * cy / (sprite_height as f32 / 2.0).powi(2))
                    .sqrt();

                if circle_dist <= 1.0 {
                    framebuffer.set_pixel(px as usize, py as usize, entity_color);
                }
            }
        }
    }
}
