use crate::{
    graphics::{CharAttribute, Character, Point, Rect, Size, Surface},
    immediate::*,
};

pub struct TextPainter {
    text: String,
    attr: CharAttribute,
}
impl TextPainter {
    pub fn new(text: &str, attr: CharAttribute) -> Self {
        Self {
            text: text.to_string(),
            attr,
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    pub fn attr(&self) -> CharAttribute {
        self.attr
    }
    pub fn set_attr(&mut self, attr: CharAttribute) {
        self.attr = attr;
    }
}
impl Painter for TextPainter {
    fn paint(&self, surface: &mut Surface, size: Size, _state: State) {
        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', self.attr));
        surface.write_string(0, 0, &self.text, self.attr, true);
    }
}
