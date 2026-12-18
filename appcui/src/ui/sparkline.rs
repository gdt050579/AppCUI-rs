//! A compact chart that shows the trend of a numeric series in a single row.
//!
//! [`Sparkline`] draws the most recent values of a series as one character per value, optionally
//! followed by the newest value. The default style is a row of block characters (`▂▃▂▅▇█▆▃`);
//! [`Type::Braille`] uses Braille characters instead (`⣀⣤⣶⣿`). Use it next to
//! a label, in a status panel, or in a dashboard tile, where a
//! [`LineChart`](crate::ui::linechart::LineChart) does not fit.
//!
//! The control is display only: it has no axes, receives no input, and raises no events.

mod initialization_flags;
mod sparkline;
#[cfg(test)]
mod tests;

pub use self::initialization_flags::Flags;
pub use self::initialization_flags::Type;
pub use self::sparkline::Sparkline;

pub use super::components::BarScale;

/// Invalid uses of `sparkline!` do not compile. Every error is checked next to the valid form of
/// the same code, so that a test can not pass because of an unrelated error.
///
/// The type is mandatory:
/// ```rust,no_run
/// use appcui::prelude::*;
/// let s = sparkline!("i32,x:1,y:1,w:20");
/// ```
/// ```rust,compile_fail
/// use appcui::prelude::*;
/// let s = sparkline!("x:1,y:1,w:20");
/// ```
/// The scale must be valid:
/// ```rust,no_run
/// use appcui::prelude::*;
/// let s = sparkline!("i32,scale:Fixed(0,100),x:1,y:1,w:20");
/// ```
/// ```rust,compile_fail
/// use appcui::prelude::*;
/// let s = sparkline!("i32,scale:Percentage,x:1,y:1,w:20");
/// ```
/// The capacity must be at least 1:
/// ```rust,no_run
/// use appcui::prelude::*;
/// let s = sparkline!("i32,capacity:1,x:1,y:1,w:20");
/// ```
/// ```rust,compile_fail
/// use appcui::prelude::*;
/// let s = sparkline!("i32,capacity:0,x:1,y:1,w:20");
/// ```
/// The style must be `Block` or `Braille`:
/// ```rust,no_run
/// use appcui::prelude::*;
/// let s = sparkline!("i32,style:Braille,x:1,y:1,w:20");
/// ```
/// ```rust,compile_fail
/// use appcui::prelude::*;
/// let s = sparkline!("i32,style:Dots,x:1,y:1,w:20");
/// ```
#[cfg(doctest)]
mod macro_errors {}
