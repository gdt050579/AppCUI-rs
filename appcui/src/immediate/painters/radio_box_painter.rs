use crate::{
    graphics::{Character, Point, Rect, Size, Surface},
    immediate::*,
};

pub struct RadioBoxPainter {
    text: String,
    text_attr: StateAttr,
    mark_attr: StateAttr,
}
impl RadioBoxPainter {
    pub fn new(text: &str, text_attr: StateAttr, mark_attr: StateAttr) -> Self {
        Self {
            text: text.to_string(),
            text_attr,
            mark_attr,
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    pub fn text_attr(&self) -> StateAttr {
        self.text_attr
    }
    pub fn set_text_attr(&mut self, text_attr: StateAttr) {
        self.text_attr = text_attr;
    }
    pub fn mark_attr(&self) -> StateAttr {
        self.mark_attr
    }
    pub fn set_mark_attr(&mut self, mark_attr: StateAttr) {
        self.mark_attr = mark_attr;
    }
}
impl Painter for RadioBoxPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let text_attr = self.text_attr.get(state);
        let mark_attr = self.mark_attr.get(state);
        let y = size.height as i32 / 2;

        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', text_attr));
        surface.write_string(0, y, if state.checked() { "(•)" } else { "( )" }, mark_attr, false);
        surface.write_string(4, y, &self.text, text_attr, false);
    }
}
