use crate::{
    graphics::{Character, Point, Rect, Size, Surface},
    immediate::*,
};

/// Single-line text from an [`Edit`](crate::immediate::Edit), with a caret while it is focused.
///
/// The characters come from [`State::text`](crate::immediate::State::text), not
/// from this painter. On the row `height / 2` the field keeps one blank column
/// on the left and one on the right (`width - 2` columns of content). When the
/// edit is focused and enabled and the width is at least 3, the caret occupies
/// the last of those columns and the visible text is the trailing part that fits
/// before it. The caret is the terminal cursor, placed after that text. While
/// the edit is not focused, the caret is hidden and one more character fits.
///
/// The whole rectangle is filled with the color from [`attr`](Self::attr), chosen
/// with [`StateAttr::get`](crate::immediate::StateAttr::get).
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextEditPainter;
/// use appcui::immediate::{Edit, StateAttr};
/// use appcui::prelude::*;
///
/// let mut edit = Edit::new(
///     Rect::with_size(0, 0, 6, 1),
///     TextEditPainter::new(StateAttr::new(charattr!("green,black"))),
///     "ab",
/// );
/// let mut surface = Surface::new(6, 1);
/// edit.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, ' ');
/// assert_eq!(surface.char(1, 0).unwrap().code, 'a');
/// assert_eq!(surface.char(2, 0).unwrap().code, 'b');
/// assert_eq!(surface.char(1, 0).unwrap().foreground, Color::Green);
/// ```
pub struct TextEditPainter {
    /// Colors for the field in the normal, hovered, pressed, and inactive states.
    attr: StateAttr,
}
impl TextEditPainter {
    /// Creates a field painted with `attr`.
    ///
    /// # Parameters
    /// * `attr` - Colors selected with [`StateAttr::get`](crate::immediate::StateAttr::get).
    pub fn new(attr: StateAttr) -> Self {
        Self { attr }
    }
    /// Colors for the field.
    pub fn attr(&self) -> StateAttr {
        self.attr
    }
    /// Replaces the field colors with `attr`.
    ///
    /// # Parameters
    /// * `attr` - Colors for every state.
    pub fn set_attr(&mut self, attr: StateAttr) {
        self.attr = attr;
    }
}
impl Painter for TextEditPainter {
    /// Fills the field, draws the tail of the edit text that fits, and shows a caret when focused.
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
