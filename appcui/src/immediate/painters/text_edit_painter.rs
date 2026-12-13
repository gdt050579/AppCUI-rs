use crate::{
    graphics::{Character, Point, Rect, Size, Surface},
    immediate::*,
};

pub struct TextEditPainter {
    attr: StateAttr,
}
impl TextEditPainter {
    pub fn new(attr: StateAttr) -> Self {
        Self { attr }
    }
    pub fn attr(&self) -> StateAttr {
        self.attr
    }
    pub fn set_attr(&mut self, attr: StateAttr) {
        self.attr = attr;
    }
}
impl Painter for TextEditPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let attr = self.attr.get(state);
        let y = size.height as i32 / 2;
        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', attr));

        let text = state.text().unwrap_or("");
        let available = size.width.saturating_sub(2) as usize;
        let show_cursor = state.focused() && state.enabled() && available > 0;
        let room = if show_cursor { available - 1 } else { available };
        let count = text.chars().count();
        let skip = count.saturating_sub(room);
        let start = text.char_indices().nth(skip).map(|(index, _)| index).unwrap_or(text.len());
        surface.write_string(1, y, &text[start..], attr, false);
        if show_cursor {
            surface.set_cursor(1 + (count - skip) as i32, y);
        }
    }
}
