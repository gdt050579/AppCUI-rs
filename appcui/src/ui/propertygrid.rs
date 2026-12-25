//! A property grid control.
//!
//! [`PropertyGrid`] will show the properties of an object, grouped by category, and let the
//! user edit them. [`Flags`] sets how the property grid is created.
//! [`events`] will hold the events the property grid raises.
//!
//! This module is a skeleton: the control draws nothing and handles no input yet.

pub mod events;
mod initialization_flags;
mod propertygrid;
#[cfg(test)]
mod tests;

pub use self::initialization_flags::Flags;
pub use self::propertygrid::PropertyGrid;
