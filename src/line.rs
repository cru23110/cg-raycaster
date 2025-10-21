use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

/// Implementa el algoritmo de Bresenham para dibujar líneas
pub fn draw_line(
    framebuffer: &mut Framebuffer,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx as f32 - dy as f32;

    loop {
        framebuffer.set_pixel(x0 as usize, y0 as usize, color);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = 2.0 * err;
        if e2 > -1.0 * (dy as f32) {
            err -= dy as f32;
            x0 += sx;
        }
        if e2 < dx as f32 {
            err += dx as f32;
            y0 += sy;
        }
    }
}
