use image::{ImageBuffer, Rgb};

#[derive(Clone, Copy, PartialEq)]
pub struct Color { pub r: u8, pub g: u8, pub b: u8 }
impl Color { pub fn new(r: u8, g: u8, b: u8) -> Self { Color { r, g, b } } }

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    buffer: Vec<Color>,
    background_color: Color,
    foreground_color: Color,
}
impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let bg = Color::new(0, 0, 0);
        Framebuffer { width, height, buffer: vec![bg; width * height], background_color: bg, foreground_color: Color::new(255,255,255) }
    }
    pub fn set_background_color(&mut self, c: Color) { self.background_color = c; }
    pub fn set_foreground_color(&mut self, c: Color) { self.foreground_color = c; }
    pub fn clear(&mut self) { for p in self.buffer.iter_mut() { *p = self.background_color; } }
    pub fn point(&mut self, x: i32, y: i32) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let i = (y as usize) * self.width + (x as usize);
            self.buffer[i] = self.foreground_color;
        }
    }
    pub fn render_buffer(&self, path: &str) {
        let mut img = ImageBuffer::new(self.width as u32, self.height as u32);
        for (i, p) in self.buffer.iter().enumerate() {
            img.put_pixel((i % self.width) as u32, (i / self.width) as u32, Rgb([p.r, p.g, p.b]));
        }
        img.save(path).expect("no se pudo guardar la imagen");
    }
}
