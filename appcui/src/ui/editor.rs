//! A minimal editor UI control scaffold.
//!
//! This control currently provides baseline event hooks for keyboard, mouse,
//! and paint handling.

mod editor;
mod line;
mod view_port;
mod document;
mod char_class;
mod selection;
mod fold;
mod shortcuts;
mod popup;
mod initialization_flags;
pub mod events;
#[cfg(test)]
mod tests;

use self::document::Document;
use self::char_class::CharClass;
use self::selection::Selection;
use self::line::Line;
use self::line::LineCharIndex;
use self::line::VisualPos;
use self::view_port::ViewPort;
use self::view_port::VisualRowRef;
use self::fold::Folds;
use self::fold::Fold;
pub use self::editor::Editor;
pub use self::shortcuts::Command;
pub use self::editor::Caret;
pub use self::initialization_flags::Flags;