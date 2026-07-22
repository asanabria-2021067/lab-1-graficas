use crate::framebuffer::{Color, Framebuffer};
use crate::line::Vertex;

impl Framebuffer {
    pub fn draw_polygon(&mut self, points: &[Vertex]) {
        if points.len() < 2 { return; }
        for i in 0..points.len() {
            self.line(points[i], points[(i + 1) % points.len()]);
        }
    }
    // Scanline + regla par-impar (even-odd). contours[0] = exterior, el resto = agujeros.
    pub fn fill_polygon(&mut self, contours: &[&[Vertex]], fill_color: Color) {
        let mut y_min = i32::MAX;
        let mut y_max = i32::MIN;
        for c in contours { for v in *c { if v.y < y_min { y_min = v.y; } if v.y > y_max { y_max = v.y; } } }
        if y_min > y_max { return; }
        y_min = y_min.max(0);
        y_max = y_max.min(self.height as i32 - 1);
        self.set_foreground_color(fill_color);
        for y in y_min..=y_max {
            let mut xs: Vec<f32> = Vec::new();
            for c in contours {
                let n = c.len();
                for i in 0..n {
                    let a = c[i];
                    let b = c[(i + 1) % n];
                    // regla semiabierta: cuenta cada vértice una sola vez, ignora horizontales
                    if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                        let t = (y - a.y) as f32 / (b.y - a.y) as f32;
                        xs.push(a.x as f32 + t * (b.x - a.x) as f32);
                    }
                }
            }
            xs.sort_by(|p, q| p.partial_cmp(q).unwrap());
            let mut i = 0;
            while i + 1 < xs.len() {
                let x0 = xs[i].round() as i32;
                let x1 = xs[i + 1].round() as i32;
                for x in x0..=x1 { self.point(x, y); }
                i += 2;
            }
        }
    }
}
