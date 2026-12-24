//! A display-only legend: a list of markers and labels that explains the colors of a chart.
//!
//! [`ChartLegend`] stores [`Entry`] items (a marker, a label, an optional color and an
//! optional description that is shown when the entry is hovered). [`Arrangement`] selects
//! if the entries are placed on one row, on one column or in a grid.

mod arrangement;
mod chartlegend;
mod entry;
#[cfg(test)]
mod tests;

pub use self::arrangement::Arrangement;
pub use self::chartlegend::ChartLegend;
pub use self::entry::{Entry, EntryBuilder};
