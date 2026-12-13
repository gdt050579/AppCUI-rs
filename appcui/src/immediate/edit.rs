use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};
use crate::input::{KeyCode, KeyModifier};

/// Outcome of [`Edit::process`].
///
/// The flags describe that one event. [`Edit::text`] and [`Edit::is_focused`]
/// are the stored values; this result does not borrow them.
#[derive(Copy, Clone, Debug)]
pub struct EditProcessResult {
    /// `true` when the event inserted or deleted a character.
    changed: bool,
    /// `true` when Enter was accepted.
    submitted: bool,
    /// `true` when a click asked for focus.
    focus_requested: bool,
    /// `true` when the pointer is inside the edit after the event.
    hovered: bool,
    /// `true` when hover, press, or the text changed.
    repaint: bool,
}
impl EditProcessResult {
    /// `true` when this event inserted or deleted a character.
    #[inline(always)]
    pub fn changed(&self) -> bool {
        self.changed
    }
    /// `true` when Enter was pressed on a focused, visible, enabled edit.
    ///
    /// The text and the focused flag stay as they are. Enter on its own does
    /// not set [`should_repaint`](Self::should_repaint).
    #[inline(always)]
    pub fn submitted(&self) -> bool {
        self.submitted
    }
    /// `true` when a click landed on this edit and it was not focused.
    ///
    /// The focused flag is unchanged. Call [`Edit::set_focused`] to move focus,
    /// and clear it on the edit that had it.
    #[inline(always)]
    pub fn focus_requested(&self) -> bool {
        self.focus_requested
    }
    /// `true` when the pointer is inside the edit after this event.
    ///
    /// A key leaves the pointer where it was. A hidden or disabled edit reports `false`.
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    /// `true` when this event changed hover, press, or the text.
    ///
    /// Submitting with Enter leaves this `false` when the text is unchanged.
    /// The next [`Edit::paint`] would look different when this is `true`.
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}

fn accept_any(ch: char) -> bool {
    !ch.is_control()
}

/// A single-line text field drawn by `P`.
///
/// `P` implements [`Painter`](super::Painter). The edit dereferences to that
/// painter, so color methods are called on the edit. The characters themselves
/// live on the edit: [`text`](Self::text) and [`set_text`](Self::set_text).
/// [`TextEditPainter`](super::painters::TextEditPainter) reads them from
/// [`State::text`](super::State::text) and draws a caret while the edit is focused.
///
/// The application decides which edit is focused. [`process`](Self::process)
/// reports [`EditProcessResult::focus_requested`] on a click and does not change
/// the flag. Keys are applied only while [`is_focused`](Self::is_focused) is
/// `true` and the edit is visible and enabled, so the same key can be offered
/// to every edit.
///
/// The field starts visible, enabled, and unfocused. There is no caret movement:
/// characters are inserted and deleted at the end.
///
/// # Examples
///
/// ```rust
/// use appcui::immediate::painters::TextEditPainter;
/// use appcui::immediate::{Edit, StateAttr};
/// use appcui::prelude::*;
///
/// let mut edit = Edit::new(
///     Rect::with_size(0, 0, 8, 1),
///     TextEditPainter::new(StateAttr::new(charattr!("white,black"))),
///     "12",
/// )
/// .with_max_len(4)
/// .with_filter(|c| c.is_ascii_digit());
///
/// let digit = |ch| (Key::new(KeyCode::N1, KeyModifier::None), ch);
/// assert!(!edit.process(digit('3')).changed());
/// edit.set_focused(true);
/// assert!(edit.process(digit('3')).changed());
/// assert!(!edit.process(digit('a')).changed());
/// assert_eq!(edit.text(), "123");
/// edit.process(digit('4'));
/// assert!(!edit.process(digit('5')).changed());
/// assert_eq!(edit.text(), "1234");
///
/// assert!(edit.process(Key::new(KeyCode::Backspace, KeyModifier::None)).changed());
/// assert_eq!(edit.text(), "123");
/// let submitted = edit.process(Key::new(KeyCode::Enter, KeyModifier::None));
/// assert!(submitted.submitted());
/// assert!(!submitted.should_repaint());
/// assert_eq!(edit.text(), "123");
/// ```
pub struct Edit<P> {
    /// Rectangle, visibility, hover, press, and focus.
    base: WidgetBase,
    /// Value that draws this edit.
    painter: P,
    /// Characters stored in the field, after the length limit has been applied.
    text: String,
    /// Maximum number of Unicode scalar values, or `None` when the length is unbounded.
    max_len: Option<usize>,
    /// Predicate consulted for each typed character.
    filter: fn(char) -> bool,
}
impl<P: Painter> Edit<P> {
    /// Creates a visible, enabled, unfocused edit at `rect`.
    ///
    /// `text` is stored as given. Chain [`with_max_len`](Self::with_max_len) to
    /// truncate it, and [`with_filter`](Self::with_filter) to limit later keystrokes.
    ///
    /// # Parameters
    /// * `rect` - Hit area and paint area. Mouse events use the same coordinates.
    /// * `painter` - Draws the edit. Stored by value.
    /// * `text` - Initial contents.
    pub fn new(rect: Rect, painter: P, text: &str) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
            text: text.to_string(),
            max_len: None,
            filter: accept_any,
        }
    }
    /// Limits the field to `max_len` Unicode scalar values.
    ///
    /// The current text is truncated to that prefix immediately, including text
    /// passed to [`new`](Self::new). [`set_text`](Self::set_text) truncates the
    /// same way. Further characters are refused once the field is full. Backspace
    /// still deletes. `0` leaves the field empty and refuses every character.
    ///
    /// # Parameters
    /// * `max_len` - Maximum number of scalars to keep.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use appcui::immediate::painters::TextEditPainter;
    /// use appcui::immediate::{Edit, StateAttr};
    /// use appcui::prelude::*;
    ///
    /// let edit = Edit::new(
    ///     Rect::with_size(0, 0, 8, 1),
    ///     TextEditPainter::new(StateAttr::new(charattr!("white,black"))),
    ///     "áéí",
    /// )
    /// .with_max_len(2);
    /// assert_eq!(edit.text(), "áé");
    /// ```
    pub fn with_max_len(mut self, max_len: usize) -> Self {
        self.max_len = Some(max_len);
        self.truncate_to_max_len();
        self
    }
    /// Accepts a typed character only when `filter` returns `true`.
    ///
    /// `filter` is a function pointer. A closure that captures nothing coerces
    /// to one; a closure that captures a variable does not. Control characters
    /// are refused before the filter runs. The default filter accepts every
    /// non-control character.
    ///
    /// Text already stored, and text passed to [`set_text`](Self::set_text), is
    /// kept as given. Only keystrokes go through the filter.
    ///
    /// # Parameters
    /// * `filter` - Predicate for one typed character.
    pub fn with_filter(mut self, filter: fn(char) -> bool) -> Self {
        self.filter = filter;
        self
    }
    /// Characters stored in this edit.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Replaces the contents with `text`.
    ///
    /// When [`with_max_len`](Self::with_max_len) was used, the stored value is
    /// the first that many Unicode scalar values. The filter is not applied.
    ///
    /// # Parameters
    /// * `text` - The new contents.
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
        self.truncate_to_max_len();
    }
    /// Removes every character.
    ///
    /// Focus, the length limit, and the filter stay as they are.
    pub fn clear(&mut self) {
        self.text.clear();
    }
    /// `true` when the application has focused this edit.
    ///
    /// Keys are applied only while this is `true` and the edit is visible and
    /// enabled. [`TextEditPainter`](super::painters::TextEditPainter) draws a
    /// caret in that case.
    pub fn is_focused(&self) -> bool {
        self.base.state.contains(WidgetState::Focused)
    }
    /// Sets the focused flag.
    ///
    /// [`process`](Self::process) does not call this. On
    /// [`EditProcessResult::focus_requested`], focus this edit and clear focus
    /// on the others.
    ///
    /// # Parameters
    /// * `focused` - `true` to focus this edit, `false` to clear focus.
    pub fn set_focused(&mut self, focused: bool) {
        if focused {
            self.base.state.set(WidgetState::Focused);
        } else {
            self.base.state.remove(WidgetState::Focused);
        }
    }
    /// Applies one input event.
    ///
    /// Mouse handling matches [`Button::process`](super::Button::process).
    /// The release that completes a click sets
    /// [`EditProcessResult::focus_requested`] when the edit is not focused.
    /// The click does not insert a character.
    ///
    /// When the edit is focused, visible, and enabled, the key is then handled:
    ///
    /// * A [`KeyModifier::Ctrl`](crate::input::KeyModifier::Ctrl) or
    ///   [`KeyModifier::Alt`](crate::input::KeyModifier::Alt) chord is ignored.
    ///   Shift is allowed.
    /// * Backspace deletes one Unicode scalar value.
    /// * Enter sets [`EditProcessResult::submitted`]. The character that arrived
    ///   with Enter is not inserted, and the text is left as it is.
    /// * Any other key inserts `ch` when it is not a control character, the
    ///   filter accepts it, and the field is below its maximum length.
    ///
    /// Pass `(key, ch)` from the key callback. A bare [`Key`](crate::input::Key)
    /// still handles Backspace and Enter, and inserts nothing.
    ///
    /// # Parameters
    /// * `input` - A [`Key`](crate::input::Key), a `(Key, char)` pair, or a
    ///   [`MouseEvent`](crate::input::MouseEvent).
    pub fn process(&mut self, input: impl Into<Input>) -> EditProcessResult {
        let input = input.into();
        let r = self.base.process_input(input);
        let mut result = EditProcessResult {
            changed: false,
            submitted: false,
            focus_requested: r.clicked && !self.is_focused(),
            hovered: r.hovered,
            repaint: r.repaint,
        };
        if !self.is_focused() || !self.base.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return result;
        }
        let (key, ch) = match input {
            Input::Key(key) => (key, '\0'),
            Input::KeyAndChar(key, ch) => (key, ch),
            Input::Mouse(_) => return result,
        };
        if key.modifier.contains_one(KeyModifier::Ctrl | KeyModifier::Alt) {
            return result;
        }
        match key.code {
            KeyCode::Backspace => result.changed = self.text.pop().is_some(),
            KeyCode::Enter => result.submitted = true,
            _ => {
                if ch != '\0' && !ch.is_control() && (self.filter)(ch) && !self.is_full() {
                    self.text.push(ch);
                    result.changed = true;
                }
            }
        }
        result.repaint |= result.changed;
        result
    }
    /// Draws the edit when it is visible.
    ///
    /// The painter uses local coordinates: `(0, 0)` is the top-left of [`rect`](Self::rect).
    /// [`State::text`](super::State::text) is `Some` and borrows [`text`](Self::text),
    /// including `Some("")` when the field is empty.
    /// [`State::focused`](super::State::focused) follows [`is_focused`](Self::is_focused).
    /// Origin and clip are then reset to the surface's base values, not to an origin or clip set before the call.
    ///
    /// # Parameters
    /// * `surface` - The surface to draw on.
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, Some(&self.text));
    }
    impl_widget_methods!(base);

    fn is_full(&self) -> bool {
        self.max_len.is_some_and(|max| self.text.chars().count() >= max)
    }
    fn truncate_to_max_len(&mut self) {
        if let Some(max) = self.max_len {
            if let Some((index, _)) = self.text.char_indices().nth(max) {
                self.text.truncate(index);
            }
        }
    }
}

/// The painter passed to [`Edit::new`].
///
/// Painter methods, such as `set_attr` on [`TextEditPainter`](super::painters::TextEditPainter),
/// can be called on the edit. The field text is [`Edit::text`].
impl<P> Deref for Edit<P> {
    /// The painter stored in this edit.
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
/// Mutable access to the painter passed to [`Edit::new`].
impl<P> DerefMut for Edit<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
