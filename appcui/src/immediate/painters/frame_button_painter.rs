use crate::{
    graphics::{Character, LineType, Point, Rect, Size, Surface, TextAlignment, TextFormatBuilder},
    immediate::*,
};

/// Centered caption inside a rectangular border.
///
/// Built for [`Button`](crate::immediate::Button). The rectangle is filled in
/// [`frame_attr`](Self::frame_attr), the caption is centered in
/// [`text_attr`](Self::text_attr), and then [`frame_type`](Self::frame_type)
/// is drawn along the edges in the frame color. The border overwrites the outer
/// cells, so the caption needs an interior cell: a width and height of at least 3.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::FrameButtonPainter;
/// use appcui::immediate::{Button, StateAttr};
/// use appcui::prelude::*;
///
/// let text = StateAttr::new(charattr!("white,black"));
/// let frame = StateAttr::new(charattr!("aqua,black"));
/// let mut button = Button::new(
///     Rect::with_size(0, 0, 5, 3),
///     FrameButtonPainter::new("OK", text, frame, LineType::Single),
/// );
/// let mut surface = Surface::new(5, 3);
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, '\u{250C}');
/// assert_eq!(surface.char(1, 1).unwrap().code, 'O');
/// assert_eq!(surface.char(2, 1).unwrap().code, 'K');
/// ```
pub struct FrameButtonPainter {
    /// Border colors for the normal, hovered, pressed, and inactive states.
    frame_attr: StateAttr,
    /// Caption colors for the normal, hovered, pressed, and inactive states.
    text_attr: StateAttr,
    /// Border glyph set drawn on the edges of the rectangle.
    frame_type: LineType,
    /// Caption centered inside the border.
    text: String,
}
impl FrameButtonPainter {
    /// Creates a painter with `text` inside a border of `frame_type`.
    ///
    /// # Parameters
    /// * `text` - Caption. Stored as an owned string.
    /// * `text_attr` - Colors for the caption.
    /// * `frame_attr` - Colors for the fill and the border.
    /// * `frame_type` - Border glyph set, such as [`LineType::Single`](crate::graphics::LineType::Single).
    pub fn new(text: &str, text_attr: StateAttr, frame_attr: StateAttr, frame_type: LineType) -> Self {
        Self {
            text_attr,
            frame_attr,
            frame_type,
            text: text.to_string(),
        }
    }
    /// Caption centered inside the border.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Replaces the caption with `text`.
    ///
    /// # Parameters
    /// * `text` - The new caption.
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    /// Colors for the caption.
    pub fn text_attr(&self) -> StateAttr {
        self.text_attr
    }
    /// Replaces the caption colors with `text_attr`.
    ///
    /// # Parameters
    /// * `text_attr` - Colors for the caption.
    pub fn set_text_attr(&mut self, text_attr: StateAttr) {
        self.text_attr = text_attr;
    }
    /// Colors for the fill and the border.
    pub fn frame_attr(&self) -> StateAttr {
        self.frame_attr
    }
    /// Replaces the fill and border colors with `frame_attr`.
    ///
    /// # Parameters
    /// * `frame_attr` - Colors for the fill and the border.
    pub fn set_frame_attr(&mut self, frame_attr: StateAttr) {
        self.frame_attr = frame_attr;
    }
    /// Border glyph set drawn on the edges.
    pub fn frame_type(&self) -> LineType {
        self.frame_type
    }
    /// Replaces the border glyph set with `line_type`.
    ///
    /// # Parameters
    /// * `line_type` - Border glyph set.
    pub fn set_frame_type(&mut self, line_type: LineType) {
        self.frame_type = line_type;
    }
}
impl Painter for FrameButtonPainter {
    /// Fills the rectangle, centers the caption, and draws the border on top of the edges.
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
