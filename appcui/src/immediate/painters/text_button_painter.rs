use crate::{
    graphics::{Character, Point, Rect, Size, Surface, TextAlignment, TextFormatBuilder}, immediate::*,
};

pub struct TextButtonPainter {
    attr: StateAttr,
    text: String,
}
impl TextButtonPainter {
    pub fn new(text: &str, attr: StateAttr) -> Self {
        Self { attr, text: text.to_string() }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    pub fn attr(&self) -> StateAttr {
        self.attr
    }
    pub fn set_attr(&mut self, attr: StateAttr) {
        self.attr = attr;
    }
}
impl Painter for TextButtonPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let attr = self.attr.get(state);
        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', attr));
        let format = TextFormatBuilder::new()
            .align(TextAlignment::Center)
            .attribute(attr)
            .position(size.width as i32 / 2, size.height as i32 / 2)
            .build();
        surface.write_text(&self.text, &format);
    }
}
