//! A property grid UI control that shows the properties of an object and lets the user edit them.
//!
//! The [`PropertyGrid`] control lists the properties of an object as name / value rows, sorted by
//! name and organized in collapsible groups. Each value is edited in place, with an editor that
//! matches its kind: a text field for strings and numbers, a list for enumerations, a palette for
//! colors, a set of fields for rectangles, and so on.
//!
//! The grid does not own the object. It reads the properties through the [`Properties`] trait
//! (usually implemented with `#[derive(Properties)]`) and, when the user changes a value, raises
//! [`on_property_changed`](events::PropertyGridEvents::on_property_changed). The handler writes
//! the value back with [`PropertyGrid::apply_change`].
//!
//! The other public items describe the properties:
//! * [`PropertyDescriptor`], [`PropertyId`] and [`PropertyKind`] - the name, group and type of a property
//! * [`PropertyValueBuilder`], [`PropertyValue`] and [`ValueRef`] - how values are passed between the object and the grid
//! * [`PropertyEnum`] and [`PropertyFlags`] - how enum and bit-flag types are shown as lists of names
//! * [`Flags`] - the initialization flags of the control
//!
//! # Example
//! ```rust, no_run
//! use appcui::prelude::*;
//!
//! #[derive(Properties)]
//! struct Settings {
//!     #[Property(group: "General")]
//!     name: String,
//!     #[Property(group: "General", min: 1, max: 10)]
//!     speed: u32,
//!     #[Property(group: "Look")]
//!     color: Option<Color>,
//! }
//!
//! #[Window(events = PropertyGridEvents)]
//! struct MyWin {
//!     settings: Settings,
//! }
//!
//! impl MyWin {
//!     fn new() -> Self {
//!         let mut w = Self {
//!             base: window!("Settings,a:c,w:40,h:12"),
//!             settings: Settings { name: String::from("demo"), speed: 5, color: None },
//!         };
//!         let mut grid = propertygrid!("d:f,flags:ScrollBars+SearchBar");
//!         grid.set_object(&w.settings);
//!         w.add(grid);
//!         w
//!     }
//! }
//!
//! impl PropertyGridEvents for MyWin {
//!     fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: propertygrid::PropertyId) -> EventProcessStatus {
//!         let _ = Window::update_control_with(handle, &mut self.settings, |grid, settings| grid.apply_change(id, settings));
//!         EventProcessStatus::Processed
//!     }
//! }
//! ```

mod arena;
mod value;
mod editors;
pub mod events;
mod initialization_flags;
mod properties;
mod propertygrid;
#[cfg(test)]
mod tests;

pub use self::initialization_flags::Flags;
pub use self::properties::{Properties, PropertyDescriptor, PropertyEnum, PropertyFlags, PropertyId, PropertyKind, PropertySetResult, PropertyText, PropertyValue};
pub use self::propertygrid::PropertyGrid;
pub use self::value::{ValueRef, PropertyValueBuilder};
use self::value::StoredValue;
use self::arena::Arena;

