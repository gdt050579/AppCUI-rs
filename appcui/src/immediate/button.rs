use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

/// Outcome of [`Button::process`].
///
/// The flags describe that one event.
#[derive(Copy, Clone, Debug)]
pub struct ButtonProcessResult {
    /// `true` when the event completed a click.
    clicked: bool,
    /// `true` when the pointer is inside the button after the event.
    hovered: bool,
    /// `true` when hover or press changed.
    repaint: bool,
}
impl ButtonProcessResult {
    /// `true` when this event completed a click.
    ///
    /// A click is a press inside the button followed by a release inside it.
    /// [`MouseEvent::DoubleClick`](crate::input::MouseEvent::DoubleClick) counts
    /// as a press. A release outside the button, a press cancelled by
    /// [`MouseEvent::Leave`](crate::input::MouseEvent::Leave), and any event
    /// delivered to a hidden or disabled button leave this `false`.
    #[inline(always)]
    pub fn clicked(&self) -> bool {
        self.clicked
    }
    /// `true` when the pointer is inside the button after this event.
    ///
    /// A key leaves the pointer where it was, so this reports the current hover.
    /// A hidden or disabled button reports `false`.
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    /// `true` when this event changed hover or press.
    ///
    /// The next [`Button::paint`] would draw a different face. An input
    /// application can skip painting when this is `false`.
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}

/// A clickable rectangle drawn by `P`.
///
/// `P` implements [`Painter`](super::Painter). The button dereferences to that
/// painter, so caption and color methods are called on the button.
///
/// Mouse handling is described on [`process`](Self::process). Keys leave a
/// button unchanged. The button starts visible and enabled.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextButtonPainter;
/// use appcui::immediate::{Button, StateAttr};
/// use appcui::prelude::*;
///
/// fn event(kind: &str, x: i32, y: i32) -> MouseEvent {
///     let data = MouseEventData {
///         x,
///         y,
///         button: MouseButton::Left,
///         modifier: KeyModifier::None,
///     };
///     match kind {
///         "down" => MouseEvent::Pressed(data),
///         "up" => MouseEvent::Released(data),
///         _ => MouseEvent::Over(Point::new(x, y)),
///     }
/// }
///
/// let mut button = Button::new(
///     Rect::with_size(2, 1, 8, 1),
///     TextButtonPainter::new("OK", StateAttr::new(charattr!("white,blue"))),
/// );
/// assert!(button.is_visible());
/// assert!(button.is_enabled());
///
/// let over = button.process(event("over", 3, 1));
/// assert!(over.hovered());
/// assert!(over.should_repaint());
/// assert!(!button.process(event("over", 3, 1)).should_repaint());
///
/// assert!(!button.process(event("down", 3, 1)).clicked());
/// assert!(button.process(event("up", 3, 1)).clicked());
///
/// assert!(!button.process(event("down", 3, 1)).clicked());
/// assert!(!button.process(event("up", 20, 1)).clicked());
///
/// button.set_enabled(false);
/// assert!(!button.process(event("up", 3, 1)).clicked());
/// button.set_text("Go");
/// assert_eq!(button.text(), "Go");
/// ```
pub struct Button<P> {
    /// Rectangle, visibility, hover, and press.
    base: WidgetBase,
    /// Value that draws this button.
    painter: P,
}
impl<P: Painter> Button<P> {
    /// Creates a visible, enabled button at `rect`, drawn by `painter`.
    ///
    /// # Parameters
    /// * `rect` - Hit area and paint area. Mouse events use the same coordinates.
    /// * `painter` - Draws the button. Stored by value.
    pub fn new(rect: Rect, painter: P) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
        }
    }
    /// Applies one input event.
    ///
    /// # Parameters
    /// * `input` - A [`Key`](crate::input::Key), a `(Key, char)` pair, or a
    ///   [`MouseEvent`](crate::input::MouseEvent).
    ///
    /// Keys, [`MouseEvent::Enter`](crate::input::MouseEvent::Enter), and
    /// [`MouseEvent::Wheel`](crate::input::MouseEvent::Wheel) leave the button unchanged.
    ///
    /// * `Over` sets hover from whether the point lies inside [`rect`](Self::rect).
    /// * `Pressed` and `DoubleClick` set press and hover when the point is inside, and clear both when it is outside.
    /// * `Drag` updates hover while a press is in progress, including after the pointer leaves the rectangle. A drag that did not start on this button changes nothing.
    /// * `Released` reports a click when a press is in progress and the point is inside, then clears the press. Hover follows the release point.
    /// * `Leave` clears hover and press. The press does not become a click.
    ///
    /// A hidden or disabled button ignores the event. The result's `clicked`,
    /// `hovered`, and `should_repaint` are then `false`.
    pub fn process(&mut self, input: impl Into<Input>) -> ButtonProcessResult {
        let r = self.base.process_input(input.into());
        ButtonProcessResult {
            clicked: r.clicked,
            hovered: r.hovered,
            repaint: r.repaint,
        }
    }
    /// Draws the button when it is visible.
    ///
    /// The painter uses local coordinates: `(0, 0)` is the top-left of [`rect`](Self::rect).
    /// Origin and clip are then reset to the surface's base values, not to an origin or clip set before the call. A hidden button draws nothing.
    ///
    /// # Parameters
    /// * `surface` - The surface to draw on.
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, None);
    }

    impl_widget_methods!(base);
}

/// The painter passed to [`Button::new`].
///
/// Painter methods, such as `set_text` and `set_attr` on the painters in
/// [`painters`](super::painters), can be called on the button.
impl<P> Deref for Button<P> {
    /// The painter stored in this button.
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
/// Mutable access to the painter passed to [`Button::new`].
impl<P> DerefMut for Button<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
