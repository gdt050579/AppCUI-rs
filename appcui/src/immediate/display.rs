use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

/// A rectangle drawn by `P`, with no input handling.
///
/// Use this for titles, values, and other text the application updates by
/// calling the painter (`display.set_text("12")`). `P` implements
/// [`Painter`](super::Painter), and the display dereferences to it.
///
/// The display starts visible and enabled. [`set_enabled`](Self::set_enabled)
/// still changes [`State::enabled`](super::State::enabled), so a painter that
/// reads [`StateAttr`](super::StateAttr) can draw an inactive color.
/// [`TextPainter`](super::painters::TextPainter) ignores that flag and keeps
/// the single color it was given.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextPainter;
/// use appcui::immediate::Display;
/// use appcui::prelude::*;
///
/// let mut title = Display::new(Rect::with_size(0, 0, 5, 1), TextPainter::new("Hi", charattr!("white,black")));
/// let mut surface = Surface::new(5, 1);
/// title.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, 'H');
/// assert_eq!(surface.char(1, 0).unwrap().code, 'i');
///
/// surface.write_char(0, 0, Character::with_char('Z'));
/// title.set_visible(false);
/// title.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, 'Z');
/// ```
pub struct Display<P> {
    /// Rectangle and visibility.
    base: WidgetBase,
    /// Value that draws this display.
    painter: P,
}
impl<P: Painter> Display<P> {
    /// Creates a visible, enabled display at `rect`, drawn by `painter`.
    ///
    /// # Parameters
    /// * `rect` - Paint area. Coordinates match the surface the application paints.
    /// * `painter` - Draws the display. Stored by value.
    pub fn new(rect: Rect, painter: P) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
        }
    }
    /// Draws the display when it is visible.
    ///
    /// The painter uses local coordinates: `(0, 0)` is the top-left of [`rect`](Self::rect).
    /// Origin and clip are then reset to the surface's base values, not to an origin or clip set before the call. A hidden display draws nothing.
    ///
    /// # Parameters
    /// * `surface` - The surface to draw on.
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, None);
    }
    impl_widget_methods!(base);
}

/// The painter passed to [`Display::new`].
///
/// Painter methods, such as `set_text` and `set_attr`, can be called on the display.
impl<P> Deref for Display<P> {
    /// The painter stored in this display.
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
/// Mutable access to the painter passed to [`Display::new`].
impl<P> DerefMut for Display<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
