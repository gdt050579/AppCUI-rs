//! A list box for very large lists (millions of items) that does not own its items.
//!
//! A [`VirtualListBox`] only knows how many items there are. When items become visible it asks
//! for them through the `on_items_requested` event (see [`events::VirtualListBoxEvents`]), and
//! the application answers with [`VirtualListBox::update_item`]. Only the visible items and the
//! ones around them (256 by default) are kept in memory. Check boxes are stored for the whole list
//! (one bit per item).
//!
//! # Example
//! ```rust,no_run
//! use appcui::prelude::*;
//!
//! #[Window(events = VirtualListBoxEvents)]
//! struct MyWin {}
//! impl MyWin {
//!     fn new() -> Self {
//!         let mut w = Self { base: window!("Numbers,a:c,w:40,h:10") };
//!         w.add(virtuallistbox!("count: 1000000, d:f, flags: ScrollBars"));
//!         w
//!     }
//! }
//! impl VirtualListBoxEvents for MyWin {
//!     fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: std::ops::Range<usize>) {
//!         if let Some(list) = self.control_mut(handle) {
//!             for index in interval {
//!                 list.update_item(index, &format!("Number {index}"));
//!             }
//!         }
//!     }
//! }
//! ```

mod virtuallistbox;
mod initialization_flags;
mod string_data;
pub mod events;
#[cfg(test)]
mod tests;

pub use self::virtuallistbox::VirtualListBox;
pub use self::initialization_flags::Flags;
