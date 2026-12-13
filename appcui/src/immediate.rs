//! Immediate-mode widgets for applications that paint the terminal themselves.
//!
//! [`App::scene_app`](crate::system::App::scene_app), [`App::frame_app`](crate::system::App::frame_app),
//! and [`App::input_app`](crate::system::App::input_app) hand the application the surface
//! and the input events. A widget here is a value the application stores: give it a
//! [`Rect`](crate::graphics::Rect), pass each event to `process`, and draw it with `paint`.
//!
//! Controls under [`ui`](crate::ui) that share these names, such as
//! [`button::Button`](crate::ui::button::Button), are a separate API. An immediate
//! widget remains a field of the scene, frame, or input application.
//!
//! | Item | Role |
//! | --- | --- |
//! | [`Button`] | Reports a click through [`ButtonProcessResult`]. |
//! | [`Toggle`] | Flips checked state on each click. [`ToggleProcessResult`] reports the new state. |
//! | [`Radio`] | Becomes selected on click. The application clears the other radios. |
//! | [`Edit`] | Single-line text. The application chooses which edit is focused. |
//! | [`Display`] | Paints a value. |
//! | [`Painter`] | Draws one widget. A closure with the same arguments implements it. |
//! | [`State`] | Flags passed to the painter, plus the edit text when the widget is an [`Edit`]. |
//! | [`StateAttr`] | Colors for the normal, hovered, pressed, and inactive states. |
//! | [`Input`] | A key, a key with a character, or a mouse event. |
//! | [`painters`] | Painters for captions, frames, switches, check boxes, radios, and text fields. |
//!
//! # Coordinates
//!
//! The rectangle and the mouse positions use one coordinate space. When a scene
//! is smaller than the terminal, that space is the scene.
//!
//! # Painting
//!
//! `paint` returns at once while the widget is hidden. Otherwise it clips the
//! surface to the rectangle, moves the origin to the rectangle's top-left, and
//! calls the painter with the widget's [`Size`](crate::graphics::Size). The painter
//! draws in those local coordinates. Origin and clip are then reset to the surface's
//! base values (the scene, or the whole screen), not to an origin or clip set before
//! the call.
//!
//! A widget dereferences to its painter, so caption and color methods are called
//! on the widget (`button.set_text("Save")`).
//!
//! Every widget is created with a painter. The painter supplies the colors.
//!
//! # Input
//!
//! `process` accepts a [`Key`](crate::input::Key), a `(Key, char)` pair, or a
//! [`MouseEvent`](crate::input::MouseEvent). Each of those converts into [`Input`].
//! Pass the pair from a key callback when an [`Edit`] should receive letters:
//! the character on a bare [`Key`](crate::input::Key) is `'\0'`.
//!
//! A hidden or disabled widget leaves its flags unchanged. The result then reports
//! no click, change, selection, submit, or repaint.
//!
//! A click is a press inside the rectangle followed by a release inside it.
//! [`MouseEvent::DoubleClick`](crate::input::MouseEvent::DoubleClick) arms the
//! widget the same way a press does. [`MouseEvent::Leave`](crate::input::MouseEvent::Leave)
//! clears hover and cancels a press (for example when a dialog opens on top).
//!
//! `should_repaint` is `true` when that call changed something the next paint
//! should show. An [`InputApp`](crate::system::InputApp) can skip a frame when
//! it is `false`. [`Scene`](crate::scene::Scene) and [`FrameApp`](crate::system::FrameApp)
//! paint on their own schedule; call `repaint` on the context or the frame app
//! when a mouse move should show up before the next tick.
//!
//! The application keeps focus and radio groups. [`Edit::process`] reports
//! `focus_requested` and leaves the focused flag unchanged. [`Radio::process`]
//! reports `selected` for the radio that was clicked and leaves the others unchanged.
//!
//! # Examples
//!
//! ```rust, no_run
//! use appcui::immediate::painters::TextButtonPainter;
//! use appcui::immediate::{Button, StateAttr};
//! use appcui::prelude::*;
//!
//! #[derive(SharedData)]
//! struct Data;
//!
//! #[derive(SceneType, Copy, Clone)]
//! enum Screens {
//!     Main,
//! }
//!
//! struct Main {
//!     button: Button<TextButtonPainter>,
//! }
//!
//! impl Scene<Data, Screens> for Main {
//!     fn on_mouse_event(&mut self, _ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
//!         if self.button.process(*ev).clicked() {
//!             self.button.set_text("Saved");
//!         }
//!     }
//!
//!     fn on_paint(&self, _ctx: &Context<Data, Screens>, surface: &mut Surface) {
//!         self.button.paint(surface);
//!     }
//! }
//!
//! fn main() -> Result<(), Error> {
//!     let attr = StateAttr::new(charattr!("white,blue"))
//!         .with_hovered(charattr!("black,yellow"))
//!         .with_pressed(charattr!("white,red"));
//!     App::scene_app(Data)
//!         .scene(
//!             Screens::Main,
//!             Main {
//!                 button: Button::new(Rect::with_size(1, 1, 10, 3), TextButtonPainter::new("Save", attr)),
//!             },
//!         )
//!         .start_scene(Screens::Main)
//!         .run()
//! }
//! ```

mod common;
mod button;
mod display;
mod toggle;
mod radio;
mod edit;
pub mod painters;

pub use common::State;
pub use common::StateAttr;
pub use common::Painter;
pub use common::Input;
pub use button::Button;
pub use button::ButtonProcessResult;
pub use display::Display;
pub use toggle::Toggle;
pub use toggle::ToggleProcessResult;
pub use radio::Radio;
pub use radio::RadioProcessResult;
pub use edit::Edit;
pub use edit::EditProcessResult;
