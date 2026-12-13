use crate::{
    graphics::{Character, Point, Rect, Size, Surface},
    immediate::*,
};

/// A `[X]` / `[ ]` mark and a caption.
///
/// Built for [`Toggle`](crate::immediate::Toggle). On the row `height / 2` it
/// draws `[X]` when [`State::checked`](crate::immediate::State::checked) is
/// `true`, and `[ ]` otherwise. The caption starts at column 4. The mark uses
/// [`mark_attr`](Self::mark_attr); the fill and the caption use
/// [`text_attr`](Self::text_attr).
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::CheckBoxPainter;
/// use appcui::immediate::{StateAttr, Toggle};
/// use appcui::prelude::*;
///
/// let text = StateAttr::new(charattr!("white,black"));
/// let mark = StateAttr::new(charattr!("green,black"));
/// let mut toggle = Toggle::new(Rect::with_size(0, 0, 8, 1), CheckBoxPainter::new("On", text, mark), false);
/// let mut surface = Surface::new(8, 1);
/// toggle.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, '[');
/// assert_eq!(surface.char(1, 0).unwrap().code, ' ');
/// assert_eq!(surface.char(2, 0).unwrap().code, ']');
/// assert_eq!(surface.char(4, 0).unwrap().code, 'O');
///
/// toggle.set_checked(true);
/// toggle.paint(&mut surface);
/// assert_eq!(surface.char(1, 0).unwrap().code, 'X');
/// assert_eq!(surface.char(1, 0).unwrap().foreground, Color::Green);
/// ```
pub struct CheckBoxPainter {
    /// Caption drawn to the right of the mark.
    text: String,
    /// Colors for the fill and the caption.
    text_attr: StateAttr,
    /// Colors for `[X]` or `[ ]`.
    mark_attr: StateAttr,
}
impl CheckBoxPainter {
    /// Creates a check box labeled `text`.
    ///
    /// # Parameters
    /// * `text` - Caption placed at column 4. Stored as an owned string.
    /// * `text_attr` - Colors for the fill and the caption.
    /// * `mark_attr` - Colors for the `[X]` or `[ ]` mark.
    pub fn new(text: &str, text_attr: StateAttr, mark_attr: StateAttr) -> Self {
        Self {
            text: text.to_string(),
            text_attr,
            mark_attr,
        }
    }
    /// Caption drawn to the right of the mark.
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
    /// Colors for the fill and the caption.
    pub fn text_attr(&self) -> StateAttr {
        self.text_attr
    }
    /// Replaces the fill and caption colors with `text_attr`.
    ///
    /// # Parameters
    /// * `text_attr` - Colors for the fill and the caption.
    pub fn set_text_attr(&mut self, text_attr: StateAttr) {
        self.text_attr = text_attr;
    }
    /// Colors for `[X]` or `[ ]`.
    pub fn mark_attr(&self) -> StateAttr {
        self.mark_attr
    }
    /// Replaces the mark colors with `mark_attr`.
    ///
    /// # Parameters
    /// * `mark_attr` - Colors for the mark.
    pub fn set_mark_attr(&mut self, mark_attr: StateAttr) {
        self.mark_attr = mark_attr;
    }
}
impl Painter for CheckBoxPainter {
    /// Draws `[X]` or `[ ]` and the caption on the vertically centered row.
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let text_attr = self.text_attr.get(state);
        let mark_attr = self.mark_attr.get(state);
        let y = size.height as i32 / 2;

        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', text_attr));
        surface.write_string(0, y, if state.checked() { "[X]" } else { "[ ]" }, mark_attr, false);
        surface.write_string(4, y, &self.text, text_attr, false);
    }
}
