//! A rating UI control that lets the user pick a whole-number score.
//!
//! The [`Rating`] control draws a row of glyphs (stars by default), filled up to the value.
//! It supports several visual styles, optional spacing and value display, and raises an event
//! whenever the user changes the value.

mod initialization_flags;
mod rating;
pub mod events;
#[cfg(test)]
mod tests;
pub use self::initialization_flags::{Flags, Type};
pub use self::rating::Rating;
