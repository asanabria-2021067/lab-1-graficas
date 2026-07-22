mod framebuffer;
mod line;
mod polygon;

use framebuffer::{Color, Framebuffer};
use line::Vertex;

fn main() {
    let mut fb = Framebuffer::new(800, 600);
    fb.set_background_color(Color::new(0, 0, 0));
    fb.clear();

    let poly3 = [
        Vertex::new(377, 249), Vertex::new(411, 197), Vertex::new(436, 249),
    ];

    let red = Color::new(230, 30, 45);
    let white = Color::new(255, 255, 255);

    fb.fill_polygon(&[&poly3], red);

    fb.set_foreground_color(white);
    fb.draw_polygon(&poly3);

    fb.render_buffer("out.png");
    fb.render_buffer("out.bmp");
}
