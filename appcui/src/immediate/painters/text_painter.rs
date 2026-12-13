use crate::{
    graphics::{CharAttribute, Character, Point, Rect, Size, Surface},
    immediate::*,
};

/// Text in a single color, written from the top-left of the rectangle.
///
/// Built for [`Display`](crate::immediate::Display). The rectangle is filled
/// with spaces in [`attr`](Self::attr), then [`text`](Self::text) is written
/// at `(0, 0)`. A newline (`'\n'` or `'\r'`) starts the following row at column 0.
/// Cells outside the widget are clipped.
///
/// [`State`](crate::immediate::State) is ignored, so hover, press, and the
/// inactive flag do not change the color. Call [`set_attr`](Self::set_attr)
/// when a disabled display should fade.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextPainter;
/// use appcui::immediate::Display;
/// use appcui::prelude::*;
///
/// let mut label = Display::new(Rect::with_size(0, 0, 6, 2), TextPainter::new("Ab\nC", charattr!("yellow,black")));
/// let mut surface = Surface::new(6, 2);
/// label.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, 'A');
/// assert_eq!(surface.char(1, 0).unwrap().code, 'b');
/// assert_eq!(surface.char(0, 1).unwrap().code, 'C');
/// assert_eq!(surface.char(0, 0).unwrap().foreground, Color::Yellow);
/// ```
pub struct TextPainter {
    /// Characters written from the top-left. Newlines start a new row.
    text: String,
    /// Foreground, background, and flags for the fill and the text.
    attr: CharAttribute,
}
impl TextPainter {
    /// Creates a painter that draws `text` with `attr`.
    ///
    /// # Parameters
    /// * `text` - Characters to draw. Stored as an owned string.
    /// * `attr` - The only color this painter uses.
    pub fn new(text: &str, attr: CharAttribute) -> Self {
        Self {
            text: text.to_string(),
            attr,
        }
    }
    /// Characters written from the top-left.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Replaces the text with `text`.
    ///
    /// # Parameters
    /// * `text` - The new characters.
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    /// The color of the fill and the text.
    pub fn attr(&self) -> CharAttribute {
        self.attr
    }
    /// Replaces the color with `attr`.
    ///
    /// # Parameters
    /// * `attr` - Foreground, background, and flags.
    pub fn set_attr(&mut self, attr: CharAttribute) {
        self.attr = attr;
    }
}
impl Painter for TextPainter {
    /// Fills the rectangle and writes the text from `(0, 0)`.
    fn paint(&self, surface: &mut Surface, size: Size, _state: State) {
        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', self.attr));
        surface.write_string(0, 0, &self.text, self.attr, true);
    }
}
