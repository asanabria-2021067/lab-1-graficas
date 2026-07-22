mod framebuffer;
mod line;
mod polygon;

use framebuffer::{Color, Framebuffer};
use line::Vertex;

fn main() {
    let mut fb = Framebuffer::new(800, 600);
    fb.set_background_color(Color::new(0, 0, 0));
    fb.clear();

    let poly2 = [
        Vertex::new(321, 335), Vertex::new(288, 286), Vertex::new(339, 251),
        Vertex::new(374, 302),
    ];

    let blue = Color::new(0, 90, 255);
    let white = Color::new(255, 255, 255);

    fb.fill_polygon(&[&poly2], blue);

    fb.set_foreground_color(white);
    fb.draw_polygon(&poly2);

    fb.render_buffer("out.png");
    fb.render_buffer("out.bmp");
}
