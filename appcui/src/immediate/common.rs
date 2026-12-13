use crate::{
    graphics::*,
    input::{Key, MouseEvent},
};
use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
pub(super) enum WidgetState {
    Visible = 1,
    Enabled = 2,
    Hovered = 4,
    Pressed = 8,
    Focused = 16,
    Checked = 32,
}

/// Flags a painter reads while drawing a widget, plus the edit text when there is some.
///
/// [`Button`](crate::immediate::Button), [`Toggle`](crate::immediate::Toggle),
/// [`Radio`](crate::immediate::Radio), [`Display`](crate::immediate::Display), and
/// [`Edit`](crate::immediate::Edit) build this value inside `paint` and pass it to
/// [`Painter::paint`](crate::immediate::Painter::paint). A hidden widget does not call
/// the painter, so [`visible`](Self::visible) is `true` on that path.
///
/// [`StateAttr::get`] uses [`enabled`](Self::enabled), [`hovered`](Self::hovered),
/// and [`pressed`](Self::pressed) to pick a color. Checked and focused are separate:
/// checkbox, switch, and radio painters read [`checked`](Self::checked), and
/// [`TextEditPainter`](crate::immediate::painters::TextEditPainter) reads
/// [`focused`](Self::focused) to place the caret.
#[derive(Copy, Clone, Debug)]
pub struct State<'a> {
    /// Visibility, enablement, hover, press, focus, and the checked flag.
    pub(super) flags: WidgetState,
    /// Characters of an [`Edit`](crate::immediate::Edit), borrowed for this paint.
    ///
    /// `None` when the widget has no text.
    pub(super) text: Option<&'a str>,
}
impl<'a> State<'a> {
    /// `true` when the widget is shown.
    ///
    /// A widget's `paint` method calls the painter only in this case.
    pub fn visible(&self) -> bool {
        self.flags.contains(WidgetState::Visible)
    }
    /// `true` when the widget accepts input.
    ///
    /// [`StateAttr::get`] returns the inactive color while this is `false`.
    pub fn enabled(&self) -> bool {
        self.flags.contains(WidgetState::Enabled)
    }
    /// `true` when the pointer is inside the widget rectangle.
    pub fn hovered(&self) -> bool {
        self.flags.contains(WidgetState::Hovered)
    }
    /// `true` while a press that started inside the widget is still held.
    ///
    /// This stays `true` when the pointer drags outside the rectangle.
    /// [`hovered`](Self::hovered) follows the pointer, so a drag outside is
    /// pressed and not hovered. [`StateAttr::get`] uses the normal color then.
    pub fn pressed(&self) -> bool {
        self.flags.contains(WidgetState::Pressed)
    }
    /// `true` when the application has focused this widget.
    ///
    /// [`Edit::set_focused`](crate::immediate::Edit::set_focused) is what sets the flag.
    /// The other widgets leave it clear.
    pub fn focused(&self) -> bool {
        self.flags.contains(WidgetState::Focused)
    }
    /// `true` when a [`Toggle`](crate::immediate::Toggle) is checked or a
    /// [`Radio`](crate::immediate::Radio) is selected.
    ///
    /// Both widgets store that flag here. A button, display, or edit leaves it clear.
    pub fn checked(&self) -> bool {
        self.flags.contains(WidgetState::Checked)
    }
    /// Text borrowed from an [`Edit`](crate::immediate::Edit) for this paint.
    ///
    /// `Some("")` is an empty edit. `None` is any other widget.
    pub fn text(&self) -> Option<&'a str> {
        self.text
    }
}

/// Colors for the normal, hovered, pressed, and inactive states of a widget.
///
/// [`get`](Self::get) picks one color from a [`State`]:
///
/// * inactive, when the widget is disabled
/// * pressed, when the widget is hovered and pressed
/// * hovered, when the widget is hovered
/// * normal, otherwise (including a press whose pointer has left the rectangle)
///
/// Focus and the checked flag do not select a color. Painters that draw a check
/// mark or an ON/OFF switch take a second [`StateAttr`] for that part.
///
/// [`new`](Self::new) copies one [`CharAttribute`](crate::graphics::CharAttribute)
/// into all four slots. The `with_*` methods replace one slot.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextButtonPainter;
/// use appcui::immediate::{Button, StateAttr};
/// use appcui::prelude::*;
///
/// fn press(x: i32, y: i32) -> MouseEvent {
///     MouseEvent::Pressed(MouseEventData {
///         x,
///         y,
///         button: MouseButton::Left,
///         modifier: KeyModifier::None,
///     })
/// }
///
/// let attr = StateAttr::new(charattr!("white,blue"))
///     .with_hovered(charattr!("black,yellow"))
///     .with_pressed(charattr!("white,red"))
///     .with_inactive(charattr!("gray,black"));
/// let mut button = Button::new(Rect::with_size(0, 0, 7, 1), TextButtonPainter::new("OK", attr));
/// let mut surface = Surface::new(7, 1);
///
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Blue);
///
/// button.process(MouseEvent::Over(Point::new(1, 0)));
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Yellow);
///
/// button.process(press(1, 0));
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Red);
///
/// // The pointer left the button while the button is still held: normal color.
/// button.process(MouseEvent::Drag(MouseEventData {
///     x: 30,
///     y: 0,
///     button: MouseButton::Left,
///     modifier: KeyModifier::None,
/// }));
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Blue);
///
/// button.set_enabled(false);
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().background, Color::Black);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StateAttr {
    /// Color used while the widget is enabled, the pointer is inside it, and the button is up.
    hovered: CharAttribute,
    /// Color used while the widget is disabled.
    inactive: CharAttribute,
    /// Color used while the widget is enabled, the pointer is inside it, and the button is held.
    pressed: CharAttribute,
    /// Color used while the widget is enabled and the pointer is outside it.
    normal: CharAttribute,
}
impl StateAttr {
    /// Creates a set of colors that all start as `attr`.
    ///
    /// # Parameters
    /// * `attr` - Foreground, background, and flags copied into every state.
    pub const fn new(attr: CharAttribute) -> Self {
        Self {
            hovered: attr,
            inactive: attr,
            pressed: attr,
            normal: attr,
        }
    }
    /// Replaces the color used when the pointer is inside the widget and the button is up.
    ///
    /// # Parameters
    /// * `attr` - Color for the hovered state.
    pub const fn with_hovered(mut self, attr: CharAttribute) -> Self {
        self.hovered = attr;
        self
    }
    /// Replaces the color used when the widget is disabled.
    ///
    /// # Parameters
    /// * `attr` - Color for the inactive state.
    pub const fn with_inactive(mut self, attr: CharAttribute) -> Self {
        self.inactive = attr;
        self
    }
    /// Replaces the color used when the pointer is inside the widget and the button is held.
    ///
    /// # Parameters
    /// * `attr` - Color for the pressed state.
    pub const fn with_pressed(mut self, attr: CharAttribute) -> Self {
        self.pressed = attr;
        self
    }
    /// Returns the color for `state`.
    ///
    /// Disabled wins over hover and press. A press whose pointer is outside the
    /// widget uses the normal color. Focus and the checked flag are ignored.
    ///
    /// # Parameters
    /// * `state` - Flags from the widget being painted.
    pub fn get(&self, state: State) -> CharAttribute {
        if !state.enabled() { return self.inactive; }
        if state.hovered() {
            if state.pressed() { self.pressed } else { self.hovered }
        } else {
            self.normal
        }
    }
}

macro_rules! impl_widget_methods {
    () => {
        impl_widget_methods!(@emit);
    };
    ($($base:ident).+) => {
        impl_widget_methods!(@emit $($base).+ .);
    };
    (@emit $($prefix:tt)*) => {
        /// Rectangle of this widget, in the same coordinates as the mouse events
        /// the application forwards.
        ///
        /// [`paint`](Self::paint) clips to this rectangle, and hit-testing uses it.
        pub fn rect(&self) -> $crate::graphics::Rect {
            self.$($prefix)*rect
        }
        /// Moves this widget to `r`.
        ///
        /// The next [`paint`](Self::paint) and the next mouse event use `r`.
        /// Hover and press stay as they are until a mouse event updates them.
        ///
        /// # Parameters
        /// * `r` - The new rectangle.
        pub fn set_rect(&mut self, r: $crate::graphics::Rect) {
            self.$($prefix)*rect = r;
        }
        /// `true` when this widget is shown.
        ///
        /// While this is `false`, [`paint`](Self::paint) draws nothing. A widget
        /// that takes input ignores it. Checked, selected, focused, and text
        /// values stay as they are.
        pub fn is_visible(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Visible)
        }
        /// Shows this widget when `v` is `true`, and hides it when `v` is `false`.
        ///
        /// Hiding clears hover and press. Showing leaves them clear until a later
        /// mouse event sets them. Checked, selected, focused, and text values stay
        /// as they are.
        ///
        /// # Parameters
        /// * `v` - `true` to show the widget, `false` to hide it.
        pub fn set_visible(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Visible);
            } else {
                self.$($prefix)*state.remove(WidgetState::Visible);
                self.$($prefix)*state.remove(WidgetState::Pressed | WidgetState::Hovered);
            }
        }
        /// `true` when this widget accepts input.
        ///
        /// A painter that reads [`StateAttr`] draws a disabled widget with the inactive color.
        pub fn is_enabled(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Enabled)
        }
        /// Enables this widget when `v` is `true`, and disables it when `v` is `false`.
        ///
        /// A disabled widget ignores input. Disabling clears hover and press.
        /// Checked, selected, focused, and text values stay as they are.
        ///
        /// # Parameters
        /// * `v` - `true` to enable the widget, `false` to disable it.
        pub fn set_enabled(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Enabled);
            } else {
                self.$($prefix)*state.remove(WidgetState::Enabled);
                self.$($prefix)*state.remove(WidgetState::Pressed | WidgetState::Hovered);
            }
        }
    };
}
pub(super) use impl_widget_methods;

pub(super) struct ProcessInputResult {
    pub(super) clicked: bool,
    pub(super) hovered: bool,
    pub(super) repaint: bool,
}

/// Rectangle and flags shared by the immediate widgets.
///
/// [`Button`](crate::immediate::Button), [`Toggle`](crate::immediate::Toggle),
/// [`Radio`](crate::immediate::Radio), [`Display`](crate::immediate::Display), and
/// [`Edit`](crate::immediate::Edit) own one of these and expose it through
/// `rect`, `set_visible`, `set_enabled`, and `paint`.
pub struct WidgetBase {
    /// Area that receives hits and is painted, in the caller's coordinates.
    pub(super) rect: Rect,
    /// Visibility, enablement, hover, press, focus, and the checked flag.
    pub(super) state: WidgetState,
}
impl WidgetBase {
    pub(super) fn new(rect: Rect) -> Self {
        Self { rect, state: WidgetState::Visible | WidgetState::Enabled }
    }
    pub(super) fn set_hovered(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Hovered);
        } else {
            self.state.remove(WidgetState::Hovered);
        }
    }
    pub(super) fn set_pressed(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Pressed);
        } else {
            self.state.remove(WidgetState::Pressed);
        }
    }
    pub(super) fn process_input(&mut self, input: Input) -> ProcessInputResult {
        if !self.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ProcessInputResult {
                clicked: false,
                hovered: false,
                repaint: false,
            };
        }
        let old_state = self.state;
        let clicked = self.process_mouse_input(input);
        ProcessInputResult {
            clicked,
            hovered: self.state.contains(WidgetState::Hovered),
            repaint: old_state != self.state,
        }
    }
    fn process_mouse_input(&mut self, input: Input) -> bool {
        let mut clicked = false;
        if let Input::Mouse(event) = input {
            let r = self.rect;
            match event {
                MouseEvent::Over(p) => self.set_hovered(r.contains(p)),
                MouseEvent::Pressed(md) | MouseEvent::DoubleClick(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    self.set_pressed(inside);
                    self.set_hovered(inside);
                }
                MouseEvent::Drag(md) => {
                    if self.state.contains(WidgetState::Pressed) {
                        self.set_hovered(r.contains(Point::new(md.x, md.y)));
                    }
                }
                MouseEvent::Released(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    clicked = self.state.contains(WidgetState::Pressed) && inside;
                    self.set_pressed(false);
                    self.set_hovered(inside);
                }
                MouseEvent::Leave => {
                    // the pointer left the app (for example, a dialog opened on top of it):
                    // nothing is hovered any more, and a press in progress will not become a click
                    self.set_hovered(false);
                    self.set_pressed(false);
                }
                _ => {}
            }
        }
        clicked
    }
    pub(super) fn paint<P: Painter>(&self, surface: &mut Surface, painter: &P, text: Option<&str>) {
        if !self.state.contains(WidgetState::Visible) {
            return;
        }
        surface.set_relative_clip(self.rect.left(), self.rect.top(), self.rect.right(), self.rect.bottom());
        surface.set_origin(self.rect.left(), self.rect.top());
        painter.paint(surface, self.rect.size(), State { flags: self.state, text });
        surface.reset_clip();
        surface.reset_origin();
    }
}

/// One event accepted by `process` on [`Button`](crate::immediate::Button),
/// [`Toggle`](crate::immediate::Toggle), [`Radio`](crate::immediate::Radio), and
/// [`Edit`](crate::immediate::Edit).
///
/// Those methods take `impl Into<Input>`. A [`Key`](crate::input::Key), a
/// [`MouseEvent`](crate::input::MouseEvent), and a `(Key, char)` pair convert
/// into the matching variant, so callers usually pass the event directly.
#[derive(Copy, Clone, Debug)]
pub enum Input {
    /// A key with no character, such as an arrow, Escape, or a function key.
    ///
    /// Backspace and Enter are read from [`Key::code`](crate::input::Key::code).
    /// The character is treated as `'\0'`, so this variant inserts no text.
    Key(Key),
    /// A key together with the character it produced.
    ///
    /// This is the value an [`Edit`](crate::immediate::Edit) uses to insert text.
    /// Pass the `key` and `ch` arguments of the application's key callback.
    KeyAndChar(Key, char),
    /// A mouse event in the same coordinates as the widget rectangle.
    Mouse(MouseEvent),
}
impl From<Key> for Input {
    /// Wraps a key. The character available to an edit is `'\0'`.
    fn from(key: Key) -> Self {
        Input::Key(key)
    }
}
impl From<MouseEvent> for Input {
    /// Wraps a mouse event.
    fn from(event: MouseEvent) -> Self {
        Input::Mouse(event)
    }
}
impl From<(Key, char)> for Input {
    /// Wraps a key and the character it produced.
    fn from((key, char): (Key, char)) -> Self {
        Input::KeyAndChar(key, char)
    }
}

/// Draws one immediate widget into a rectangle.
///
/// [`Button`](crate::immediate::Button), [`Toggle`](crate::immediate::Toggle),
/// [`Radio`](crate::immediate::Radio), [`Display`](crate::immediate::Display), and
/// [`Edit`](crate::immediate::Edit) are generic over this trait. The widget clips
/// the surface, moves the origin, calls [`paint`](Self::paint), then resets both to
/// the surface's base values.
///
/// A function or closure with the same signature implements this trait and can
/// be passed to `new` in place of a painter struct.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::{Button, Painter, State};
/// use appcui::prelude::*;
///
/// let mut button = Button::new(
///     Rect::with_size(0, 0, 3, 1),
///     |surface: &mut Surface, _: Size, state: State| {
///         let ch = if state.pressed() { '#' } else { '.' };
///         surface.write_char(0, 0, Character::with_char(ch));
///     },
/// );
/// let mut surface = Surface::new(3, 1);
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, '.');
///
/// button.process(MouseEvent::Pressed(MouseEventData {
///     x: 0,
///     y: 0,
///     button: MouseButton::Left,
///     modifier: KeyModifier::None,
/// }));
/// button.paint(&mut surface);
/// assert_eq!(surface.char(0, 0).unwrap().code, '#');
/// ```
pub trait Painter {
    /// Draws the widget.
    ///
    /// The widget has already clipped `surface` to its rectangle and moved the
    /// origin to that rectangle's top-left, so `(0, 0)` is the top-left cell.
    /// After this returns, the widget resets the origin and the clip to the surface's
    /// base values.
    ///
    /// # Parameters
    /// * `surface` - Drawing target, in local coordinates.
    /// * `size` - Width and height of the widget, in cells.
    /// * `state` - Flags and, for an edit, the current text.
    fn paint(&self, surface: &mut Surface, size: Size, state: State);
}

/// A function or closure with the [`Painter::paint`] signature is a painter.
///
/// The closure is stored by value inside the widget. It may capture its environment.
impl<T> Painter for T
where
    T: Fn(&mut Surface, Size, State),
{
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        self(surface, size, state);
    }
}
