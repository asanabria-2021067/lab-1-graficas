mod framebuffer;
mod line;
mod polygon;

use framebuffer::{Color, Framebuffer};
use line::Vertex;

fn main() {
    let mut fb = Framebuffer::new(800, 600);
    fb.set_background_color(Color::new(0, 0, 0));
    fb.clear();

    let poly4 = [
        Vertex::new(413, 177), Vertex::new(448, 159), Vertex::new(502, 88),
        Vertex::new(553, 53), Vertex::new(535, 36), Vertex::new(676, 37),
        Vertex::new(660, 52), Vertex::new(750, 145), Vertex::new(761, 179),
        Vertex::new(672, 192), Vertex::new(659, 214), Vertex::new(615, 214),
        Vertex::new(632, 230), Vertex::new(580, 230), Vertex::new(597, 215),
        Vertex::new(552, 214), Vertex::new(517, 144), Vertex::new(466, 180),
    ];
    let poly5 = [
        Vertex::new(682, 175), Vertex::new(708, 120), Vertex::new(735, 148),
        Vertex::new(739, 170),
    ];

    let green = Color::new(46, 204, 113);
    let white = Color::new(255, 255, 255);

    fb.fill_polygon(&[&poly4, &poly5], green);

    fb.set_foreground_color(white);
    fb.draw_polygon(&poly4);
    fb.draw_polygon(&poly5);

    fb.render_buffer("out.png");
    fb.render_buffer("out.bmp");
}
