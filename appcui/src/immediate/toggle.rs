use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

/// Outcome of [`Toggle::process`].
///
/// The flags describe that one event. [`checked`](Self::checked) is the state
/// after the event, including a flip that happened during it.
#[derive(Copy, Clone, Debug)]
pub struct ToggleProcessResult {
    /// `true` when the event flipped the checked state.
    changed: bool,
    /// Checked state after the event.
    checked: bool,
    /// `true` when the pointer is inside the toggle after the event.
    hovered: bool,
    /// `true` when the event changed something paint should show.
    repaint: bool,
}
impl ToggleProcessResult {
    /// Checked state after this event.
    #[inline(always)]
    pub fn checked(&self) -> bool {
        self.checked
    }
    /// `true` when this event flipped the checked state.
    ///
    /// A click toggles the flag. Keys, a release outside the toggle, and a
    /// cancelled press leave it unchanged, so this is `false`.
    #[inline(always)]
    pub fn changed(&self) -> bool {
        self.changed
    }
    /// `true` when the pointer is inside the toggle after this event.
    ///
    /// A key leaves the pointer where it was. A hidden or disabled toggle reports `false`.
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    /// `true` when this event changed hover, press, or the checked state.
    ///
    /// The next [`Toggle::paint`] would look different. An input application
    /// can skip painting when this is `false`.
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}

/// A check that flips each time it is clicked, drawn by `P`.
///
/// `P` implements [`Painter`](super::Painter). The toggle dereferences to that
/// painter. [`CheckBoxPainter`](super::painters::CheckBoxPainter) and
/// [`OnOffPainter`](super::painters::OnOffPainter) read the checked flag from
/// [`State::checked`](super::State::checked).
///
/// Mouse handling matches [`Button::process`](super::Button::process). A click
/// inverts [`is_checked`](Self::is_checked). The toggle starts visible and enabled.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::CheckBoxPainter;
/// use appcui::immediate::{StateAttr, Toggle};
/// use appcui::prelude::*;
///
/// fn button(x: i32, y: i32, release: bool) -> MouseEvent {
///     let data = MouseEventData {
///         x,
///         y,
///         button: MouseButton::Left,
///         modifier: KeyModifier::None,
///     };
///     if release {
///         MouseEvent::Released(data)
///     } else {
///         MouseEvent::Pressed(data)
///     }
/// }
///
/// let mark = StateAttr::new(charattr!("white,black"));
/// let mut power = Toggle::new(
///     Rect::with_size(0, 0, 8, 1),
///     CheckBoxPainter::new("On", mark, mark),
///     false,
/// );
/// assert!(!power.is_checked());
/// power.process(button(1, 0, false));
/// let on = power.process(button(1, 0, true));
/// assert!(on.changed() && on.checked());
/// power.process(button(1, 0, false));
/// let off = power.process(button(1, 0, true));
/// assert!(off.changed() && !off.checked());
/// ```
pub struct Toggle<P> {
    /// Rectangle, visibility, hover, press, and the checked flag.
    base: WidgetBase,
    /// Value that draws this toggle.
    painter: P,
}
impl<P: Painter> Toggle<P> {
    /// Creates a visible, enabled toggle at `rect`, drawn by `painter`.
    ///
    /// # Parameters
    /// * `rect` - Hit area and paint area. Mouse events use the same coordinates.
    /// * `painter` - Draws the toggle. Stored by value.
    /// * `checked` - Initial checked state.
    pub fn new(rect: Rect, painter: P, checked: bool) -> Self {
        let mut me = Self {
            base: WidgetBase::new(rect),
            painter,
        };
        if checked {
            me.set_checked(true);
        }
        me
    }
    /// Sets the checked state.
    ///
    /// This does not go through [`process`](Self::process). The next
    /// [`paint`](Self::paint) shows the new state.
    ///
    /// # Parameters
    /// * `checked` - `true` to check the toggle, `false` to clear it.
    pub fn set_checked(&mut self, checked: bool) {
        if checked {
            self.base.state.set(WidgetState::Checked);
        } else {
            self.base.state.remove(WidgetState::Checked);
        }
    }
    /// `true` when the toggle is checked.
    pub fn is_checked(&self) -> bool {
        self.base.state.contains(WidgetState::Checked)
    }
    /// Applies one input event.
    ///
    /// Mouse handling matches [`Button::process`](super::Button::process).
    /// A completed click inverts the checked state and sets
    /// [`ToggleProcessResult::changed`] and [`ToggleProcessResult::should_repaint`].
    /// Keys leave the checked state unchanged.
    ///
    /// # Parameters
    /// * `input` - A [`Key`](crate::input::Key), a `(Key, char)` pair, or a
    ///   [`MouseEvent`](crate::input::MouseEvent).
    pub fn process(&mut self, input: impl Into<Input>) -> ToggleProcessResult {
        let r = self.base.process_input(input.into());
        let checked = self.is_checked();
        if r.clicked {
            self.set_checked(!checked);
            ToggleProcessResult {
                changed: true,
                checked: !checked,
                hovered: r.hovered,
                repaint: true,
            }
        } else {
            ToggleProcessResult {
                changed: false,
                checked,
                hovered: r.hovered,
                repaint: r.repaint,
            }
        }
    }
    /// Draws the toggle when it is visible.
    ///
    /// The painter uses local coordinates: `(0, 0)` is the top-left of [`rect`](Self::rect).
    /// [`State::checked`](super::State::checked) follows [`is_checked`](Self::is_checked).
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

/// The painter passed to [`Toggle::new`].
///
/// Painter methods, such as `set_text` and `set_text_attr`, can be called on the toggle.
impl<P> Deref for Toggle<P> {
    /// The painter stored in this toggle.
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
/// Mutable access to the painter passed to [`Toggle::new`].
impl<P> DerefMut for Toggle<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
