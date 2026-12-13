use crate::{
    graphics::{Character, Point, Rect, Size, Surface, TextAlignment, TextFormatBuilder}, immediate::*,
};

/// Centered caption on a solid background.
///
/// Built for [`Button`](crate::immediate::Button). The rectangle is filled with
/// spaces in the color from [`attr`](Self::attr), then `text` is centered on
/// the cell `(width / 2, height / 2)`.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextButtonPainter;
/// use appcui::immediate::{Button, StateAttr};
/// use appcui::prelude::*;
///
/// let mut button = Button::new(
///     Rect::with_size(0, 0, 7, 1),
///     TextButtonPainter::new("OK", StateAttr::new(charattr!("white,blue"))),
/// );
/// let mut surface = Surface::new(7, 1);
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, ' ');
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Blue);
/// assert_eq!(surface.char(2, 0).unwrap().code, 'O');
/// assert_eq!(surface.char(3, 0).unwrap().code, 'K');
/// ```
pub struct TextButtonPainter {
    /// Colors for the normal, hovered, pressed, and inactive states.
    attr: StateAttr,
    /// Caption centered in the rectangle.
    text: String,
}
impl TextButtonPainter {
    /// Creates a painter with `text` drawn in `attr`.
    ///
    /// # Parameters
    /// * `text` - Caption. Stored as an owned string.
    /// * `attr` - Colors selected with [`StateAttr::get`](crate::immediate::StateAttr::get).
    pub fn new(text: &str, attr: StateAttr) -> Self {
        Self { attr, text: text.to_string() }
    }
    /// Caption centered in the button.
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
    /// Colors for the normal, hovered, pressed, and inactive states.
    pub fn attr(&self) -> StateAttr {
        self.attr
    }
    /// Replaces the colors with `attr`.
    ///
    /// # Parameters
    /// * `attr` - Colors for every state.
    pub fn set_attr(&mut self, attr: StateAttr) {
        self.attr = attr;
    }
}
impl Painter for TextButtonPainter {
    /// Fills the rectangle and draws the caption in the center.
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
