use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

/// Outcome of [`Radio::process`].
///
/// [`selected`](Self::selected) is `true` only for the click that selects this
/// radio. Read the current flag with [`Radio::is_selected`].
#[derive(Copy, Clone, Debug)]
pub struct RadioProcessResult {
    /// `true` when this event selected a radio that was clear.
    selected: bool,
    /// `true` when the pointer is inside the radio after the event.
    hovered: bool,
    /// `true` when the event changed something paint should show.
    repaint: bool,
}
impl RadioProcessResult {
    /// `true` when this event selected a radio that was not selected.
    ///
    /// A click on a radio that is already selected leaves it selected and
    /// returns `false`. Other radios are left unchanged.
    #[inline(always)]
    pub fn selected(&self) -> bool {
        self.selected
    }
    /// `true` when the pointer is inside the radio after this event.
    ///
    /// A key leaves the pointer where it was. A hidden or disabled radio reports `false`.
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    /// `true` when this event changed hover, press, or the selected state.
    ///
    /// The next [`Radio::paint`] would look different.
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}

/// An option that becomes selected when it is clicked, drawn by `P`.
///
/// `P` implements [`Painter`](super::Painter). The radio dereferences to that
/// painter. [`RadioBoxPainter`](super::painters::RadioBoxPainter) reads the
/// selected flag from [`State::checked`](super::State::checked).
///
/// When [`RadioProcessResult::selected`] is `true`, call
/// [`set_selected`](Self::set_selected) with `false` on the other radios in the group.
///
/// Mouse handling matches [`Button::process`](super::Button::process). The radio
/// starts visible and enabled.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::RadioBoxPainter;
/// use appcui::immediate::{Radio, StateAttr};
/// use appcui::prelude::*;
///
/// fn click(y: i32) -> (MouseEvent, MouseEvent) {
///     let data = |y| MouseEventData {
///         x: 1,
///         y,
///         button: MouseButton::Left,
///         modifier: KeyModifier::None,
///     };
///     (MouseEvent::Pressed(data(y)), MouseEvent::Released(data(y)))
/// }
///
/// let mark = StateAttr::new(charattr!("white,black"));
/// let painter = |label| RadioBoxPainter::new(label, mark, mark);
/// let mut left = Radio::new(Rect::with_size(0, 0, 8, 1), painter("Left"), false);
/// let mut right = Radio::new(Rect::with_size(0, 1, 8, 1), painter("Right"), true);
///
/// let (down, up) = click(0);
/// assert!(!left.process(down).selected());
/// assert!(left.process(up).selected());
/// right.set_selected(false);
/// assert!(left.is_selected());
/// assert!(!right.is_selected());
///
/// let (down, up) = click(1);
/// right.process(down);
/// assert!(right.process(up).selected());
/// left.set_selected(false);
/// let (down, up) = click(1);
/// right.process(down);
/// assert!(!right.process(up).selected());
/// assert!(right.is_selected());
/// ```
pub struct Radio<P> {
    /// Rectangle, visibility, hover, press, and the selected flag.
    base: WidgetBase,
    /// Value that draws this radio.
    painter: P,
}
impl<P: Painter> Radio<P> {
    /// Creates a visible, enabled radio at `rect`, drawn by `painter`.
    ///
    /// # Parameters
    /// * `rect` - Hit area and paint area. Mouse events use the same coordinates.
    /// * `painter` - Draws the radio. Stored by value.
    /// * `selected` - Initial selected state. This does not change any other radio.
    pub fn new(rect: Rect, painter: P, selected: bool) -> Self {
        let mut me = Self {
            base: WidgetBase::new(rect),
            painter,
        };
        if selected {
            me.set_selected(true);
        }
        me
    }
    /// Sets the selected state.
    ///
    /// Pass `false` to clear a sibling after another radio reports
    /// [`RadioProcessResult::selected`]. The next [`paint`](Self::paint) shows the new state.
    ///
    /// # Parameters
    /// * `selected` - `true` to select this radio, `false` to clear it.
    pub fn set_selected(&mut self, selected: bool) {
        if selected {
            self.base.state.set(WidgetState::Checked);
        } else {
            self.base.state.remove(WidgetState::Checked);
        }
    }
    /// `true` when this radio is selected.
    pub fn is_selected(&self) -> bool {
        self.base.state.contains(WidgetState::Checked)
    }
    /// Applies one input event.
    ///
    /// Mouse handling matches [`Button::process`](super::Button::process).
    /// A completed click selects this radio when it was clear.
    /// [`RadioProcessResult::selected`] is `true` only in that case.
    /// A click on an already selected radio leaves it selected.
    ///
    /// # Parameters
    /// * `input` - A [`Key`](crate::input::Key), a `(Key, char)` pair, or a
    ///   [`MouseEvent`](crate::input::MouseEvent).
    pub fn process(&mut self, input: impl Into<Input>) -> RadioProcessResult {
        let r = self.base.process_input(input.into());
        let selected = r.clicked && !self.is_selected();
        if selected {
            self.set_selected(true);
        }
        RadioProcessResult {
            selected,
            hovered: r.hovered,
            repaint: r.repaint || selected,
        }
    }
    /// Draws the radio when it is visible.
    ///
    /// The painter uses local coordinates: `(0, 0)` is the top-left of [`rect`](Self::rect).
    /// [`State::checked`](super::State::checked) follows [`is_selected`](Self::is_selected).
    /// Origin and clip are then reset to the surface's base values, not to an origin or clip set before the call.
    ///
    /// # Parameters
    /// * `surface` - The surface to draw on.
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, None);
    }
    impl_widget_methods!(base);
}

/// The painter passed to [`Radio::new`].
///
/// Painter methods, such as `set_text` and `set_mark_attr`, can be called on the radio.
impl<P> Deref for Radio<P> {
    /// The painter stored in this radio.
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
/// Mutable access to the painter passed to [`Radio::new`].
impl<P> DerefMut for Radio<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
