use crate::{
    graphics::{Character, LineType, Point, Rect, Size, Surface, TextAlignment, TextFormatBuilder},
    immediate::*,
};

pub struct FrameButtonPainter {
    frame_attr: StateAttr,
    text_attr: StateAttr,
    frame_type: LineType,
    text: String,
}
impl FrameButtonPainter {
    pub fn new(text: &str, text_attr: StateAttr, frame_attr: StateAttr, frame_type: LineType) -> Self {
        Self {
            text_attr,
            frame_attr,
            frame_type,
            text: text.to_string(),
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
    pub fn frame_attr(&self) -> StateAttr {
        self.frame_attr
    }
    pub fn set_frame_attr(&mut self, frame_attr: StateAttr) {
        self.frame_attr = frame_attr;
    }
    pub fn frame_type(&self) -> LineType {
        self.frame_type
    }
    pub fn set_frame_type(&mut self, line_type: LineType) {
        self.frame_type = line_type;
    }
}
impl Painter for FrameButtonPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let text_attr = self.text_attr.get(state);
        let frame_attr = self.frame_attr.get(state);
        let frame_rect = Rect::with_point_and_size(Point::ORIGIN, size);
        surface.fill_rect(frame_rect, Character::with_attributes(' ', frame_attr));
        let format = TextFormatBuilder::new()
            .align(TextAlignment::Center)
            .attribute(text_attr)
            .position(size.width as i32 / 2, size.height as i32 / 2)
            .build();
        surface.write_text(&self.text, &format);
        surface.draw_rect(frame_rect, self.frame_type, frame_attr);
    }
}
