//! Painters for the widgets in [`immediate`](crate::immediate).
//!
//! A painter stores the caption and the colors. The widget stores the behavior
//! (click, check, selection, text, focus) and [dereferences](std::ops::Deref) to
//! the painter, so `button.set_text("Save")` updates the caption.
//!
//! Pass a painter to [`Button::new`](crate::immediate::Button::new),
//! [`Toggle::new`](crate::immediate::Toggle::new),
//! [`Radio::new`](crate::immediate::Radio::new),
//! [`Edit::new`](crate::immediate::Edit::new), or
//! [`Display::new`](crate::immediate::Display::new).
//! A function or closure with the [`Painter::paint`](crate::immediate::Painter::paint)
//! signature is a painter as well.
//!
//! | Painter | Usual widget | Drawing |
//! | --- | --- | --- |
//! | [`TextButtonPainter`] | [`Button`](crate::immediate::Button) | Centered caption on a solid background. |
//! | [`FrameButtonPainter`] | [`Button`](crate::immediate::Button) | Centered caption inside a border. |
//! | [`OnOffPainter`] | [`Toggle`](crate::immediate::Toggle) | An ON/OFF switch and a caption. |
//! | [`CheckBoxPainter`] | [`Toggle`](crate::immediate::Toggle) | `[X]` or `[ ]`, then a caption. |
//! | [`RadioBoxPainter`] | [`Radio`](crate::immediate::Radio) | `(•)` or `( )`, then a caption. |
//! | [`TextPainter`] | [`Display`](crate::immediate::Display) | Text from the top-left, in one color. |
//! | [`TextEditPainter`] | [`Edit`](crate::immediate::Edit) | The edit text, and a caret while it is focused. |
//!
//! Hover, press, and the inactive state select a color through
//! [`StateAttr`](crate::immediate::StateAttr). [`TextPainter`] stores one
//! [`CharAttribute`](crate::graphics::CharAttribute) and ignores those flags.
//! [`TextEditPainter`] reads the characters from [`State::text`](crate::immediate::State::text),
//! which an [`Edit`](crate::immediate::Edit) fills in. The other widgets pass `None`.

mod text_button_painter;
mod frame_button_painter;
mod on_off_painter;
mod text_painter;
mod check_box_painter;
mod radio_box_painter;
mod text_edit_painter;

#[cfg(test)]
mod tests;

pub use text_button_painter::TextButtonPainter;
pub use frame_button_painter::FrameButtonPainter;
pub use on_off_painter::OnOffPainter;
pub use text_painter::TextPainter;
pub use check_box_painter::CheckBoxPainter;
pub use radio_box_painter::RadioBoxPainter;
pub use text_edit_painter::TextEditPainter;
