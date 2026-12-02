//! A horizontal stacked bar chart UI control.
//!
//! `HStackedBarChart` draws one row per [`BarsStack`] of type `T`
//! (any [`Number`](crate::ui::common::Number)). Positive segments stack to the right of zero
//! and negative segments stack to the left.

mod hstackedbarchart;
mod initialization_flags;
pub mod events;
#[cfg(test)]
mod tests;

use self::initialization_flags::YAxisLabelFormat;

pub use self::hstackedbarchart::HStackedBarChart;
pub use self::initialization_flags::Flags;
pub use self::initialization_flags::YAxisLabelMode;
pub use super::components::StackBar;
pub use super::components::StackBarBuilder;
pub use super::components::StackBarDrawMode;
pub use super::components::StackBarScale;
pub use super::components::BarsStack;
pub use super::components::BarsStackBuilder;
pub use super::components::BarFillType;
pub use super::components::BarSpan;
