mod framebuffer;
mod line;
mod polygon;

use framebuffer::{Color, Framebuffer};
use line::Vertex;

fn main() {
    let mut fb = Framebuffer::new(800, 600);
    fb.set_background_color(Color::new(0, 0, 0));
    fb.clear();

    let poly1 = [
        Vertex::new(165, 380), Vertex::new(185, 360), Vertex::new(180, 330),
        Vertex::new(207, 345), Vertex::new(233, 330), Vertex::new(230, 360),
        Vertex::new(250, 380), Vertex::new(220, 385), Vertex::new(205, 410),
        Vertex::new(193, 383),
    ];

    let yellow = Color::new(255, 255, 0);
    let white = Color::new(255, 255, 255);

    fb.fill_polygon(&[&poly1], yellow);

    fb.set_foreground_color(white);
    fb.draw_polygon(&poly1);

    fb.render_buffer("out.png");
    fb.render_buffer("out.bmp");
}
