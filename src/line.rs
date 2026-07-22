use crate::framebuffer::Framebuffer;

#[derive(Clone, Copy)]
pub struct Vertex { pub x: i32, pub y: i32 }
impl Vertex { pub fn new(x: i32, y: i32) -> Self { Vertex { x, y } } }

impl Framebuffer {
    pub fn line(&mut self, start: Vertex, end: Vertex) {
        let (mut x0, mut y0) = (start.x, start.y);
        let (x1, y1) = (end.x, end.y);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.point(x0, y0);
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
}
