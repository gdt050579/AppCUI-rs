use crate::{
    graphics::{Character, Point, Rect, Size, Surface},
    immediate::*,
};

/// An ON/OFF switch followed by a caption.
///
/// Built for [`Toggle`](crate::immediate::Toggle). On the row `height / 2` it
/// draws `◖ON|OFF◗` and then the caption at column 9:
///
/// | Column | Glyph |
/// | --- | --- |
/// | 0 | `◖` |
/// | 1–2 | `ON` |
/// | 3 | vertical bar |
/// | 4–6 | `OFF` |
/// | 7 | `◗` |
/// | 9 onward | the caption |
///
/// Column 8 stays the background fill. When [`State::checked`](crate::immediate::State::checked)
/// is `true`, `ON` uses [`selected_attr`](Self::selected_attr) and `OFF` uses
/// [`unselected_attr`](Self::unselected_attr). When it is `false`, those two
/// colors are swapped. The bar always uses `unselected_attr`. The brackets and
/// the caption use [`text_attr`](Self::text_attr). Each color goes through
/// [`StateAttr::get`](crate::immediate::StateAttr::get).
///
/// A width of `9` plus the caption length fits the whole switch.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::OnOffPainter;
/// use appcui::immediate::{StateAttr, Toggle};
/// use appcui::prelude::*;
///
/// let text = StateAttr::new(charattr!("white,black"));
/// let on = StateAttr::new(charattr!("black,green"));
/// let off = StateAttr::new(charattr!("silver,gray"));
/// let mut power = Toggle::new(Rect::with_size(0, 0, 14, 1), OnOffPainter::new("Power", text, on, off), true);
/// let mut surface = Surface::new(14, 1);
/// power.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, '◖');
/// assert_eq!(surface.char(1, 0).unwrap().code, 'O');
/// assert_eq!(surface.char(3, 0).unwrap().code, '|');
/// assert_eq!(surface.char(4, 0).unwrap().code, 'O');
/// assert_eq!(surface.char(9, 0).unwrap().code, 'P');
/// assert_eq!(surface.char(1, 0).unwrap().background, Color::Green);
/// assert_eq!(surface.char(4, 0).unwrap().background, Color::Gray);
/// ```
pub struct OnOffPainter {
    /// Caption drawn to the right of the switch.
    text: String,
    /// Colors for the brackets and the caption.
    text_attr: StateAttr,
    /// Colors for the side that is currently active (`ON` when checked, `OFF` when clear).
    selected_attr: StateAttr,
    /// Colors for the side that is currently inactive, and for the `|` between them.
    unselected_attr: StateAttr,
}
impl OnOffPainter {
    /// Creates a switch labeled `text`.
    ///
    /// # Parameters
    /// * `text` - Caption placed at column 9. Stored as an owned string.
    /// * `text_attr` - Colors for the brackets and the caption.
    /// * `selected_attr` - Colors for the active side.
    /// * `unselected_attr` - Colors for the inactive side and the separator.
    pub fn new(text: &str, text_attr: StateAttr, selected_attr: StateAttr, unselected_attr: StateAttr) -> Self {
        Self {
            text: text.to_string(),
            text_attr,
            selected_attr,
            unselected_attr,
        }
    }
    /// Caption drawn to the right of the switch.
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
    /// Colors for the brackets and the caption.
    pub fn text_attr(&self) -> StateAttr {
        self.text_attr
    }
    /// Replaces the bracket and caption colors with `text_attr`.
    ///
    /// # Parameters
    /// * `text_attr` - Colors for the brackets and the caption.
    pub fn set_text_attr(&mut self, text_attr: StateAttr) {
        self.text_attr = text_attr;
    }
    /// Colors for the side that matches the checked state.
    pub fn selected_attr(&self) -> StateAttr {
        self.selected_attr
    }
    /// Replaces the active-side colors with `selected_attr`.
    ///
    /// # Parameters
    /// * `selected_attr` - Colors for the active side.
    pub fn set_selected_attr(&mut self, selected_attr: StateAttr) {
        self.selected_attr = selected_attr;
    }
    /// Colors for the side that does not match the checked state, and for `|`.
    pub fn unselected_attr(&self) -> StateAttr {
        self.unselected_attr
    }
    /// Replaces the inactive-side colors with `unselected_attr`.
    ///
    /// # Parameters
    /// * `unselected_attr` - Colors for the inactive side and the separator.
    pub fn set_unselected_attr(&mut self, unselected_attr: StateAttr) {
        self.unselected_attr = unselected_attr;
    }
}
impl Painter for OnOffPainter {
    /// Draws `◖ON|OFF◗` and the caption on the vertically centered row.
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
