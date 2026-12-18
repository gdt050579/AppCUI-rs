//! A compact chart that shows the trend of a numeric series in a single row.
//!
//! [`Sparkline`] draws the most recent values of a series as one character per value, optionally
//! followed by the newest value. The default style is a row of block characters (`▂▃▂▅▇█▆▃`).
//! [`Type::Braille`] uses Braille characters (`⣀⣤⣶⣿`) and [`Type::HeatMap`] uses shades
//! (`░▒▓█`). Use it next to
//! a label, in a status panel, or in a dashboard tile, where a
//! [`LineChart`](crate::ui::linechart::LineChart) does not fit.
//!
//! The control is display only: it has no axes, receives no input, and raises no events.

mod initialization_flags;
mod sparkline;
#[cfg(test)]
mod tests;

pub use self::initialization_flags::Flags;
pub use self::initialization_flags::DisplayedValue;
pub use self::initialization_flags::Type;
pub use self::sparkline::Sparkline;

pub use super::components::BarScale;

