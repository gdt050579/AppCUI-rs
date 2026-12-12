use crate::{
    graphics::{CharAttribute, Character, Point, Rect, Size, Surface},
    imui::*,
};

pub struct OnOffPainter {
    text: String,
    text_attr: StateAttr,
    selected_attr: StateAttr,
    unselected_attr: StateAttr,
}
impl OnOffPainter {
    pub fn new(text: &str, text_attr: StateAttr, selected_attr: StateAttr, unselected_attr: StateAttr) -> Self {
        Self {
            text: text.to_string(),
            text_attr,
            selected_attr,
            unselected_attr,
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
    pub fn selected_attr(&self) -> StateAttr {
        self.selected_attr
    }
    pub fn set_selected_attr(&mut self, selected_attr: StateAttr) {
        self.selected_attr = selected_attr;
    }
    pub fn unselected_attr(&self) -> StateAttr {
        self.unselected_attr
    }
    pub fn set_unselected_attr(&mut self, unselected_attr: StateAttr) {
        self.unselected_attr = unselected_attr;
    }  
}
impl Painter for OnOffPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let text_attr = self.text_attr.get(state);
        let selected = self.selected_attr.get(state);
        let unselected = self.unselected_attr.get(state);
        let (on_attr, off_attr) = if state.checked() { (selected, unselected) } else { (unselected, selected) };
        let y = size.height as i32 / 2;

        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', text_attr));
        surface.write_char(0, y, Character::with_attributes('◖', text_attr));
        surface.write_string(1, y, "ON", on_attr, false);
        surface.write_string(3, y, "|", unselected, false);
        surface.write_string(4, y, "OFF", off_attr, false);
        surface.write_char(7, y, Character::with_attributes('◗', text_attr));
        surface.write_string(9, y, &self.text, text_attr, false);
    }
}
