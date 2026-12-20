//! This module contains the graphics-related types and functions such as:
//! * `Color`
//! * `Point`
//! * `Rect`
//! * `Size`
//! * `Surface`
//! * `CellSize`

mod cell_size;
mod char_attribute;
mod character;
mod char_variant;
mod clip_area;
mod color;
mod cursor;
pub mod image;
mod line_format;
mod point;
mod rect;
mod size;
mod surface;
mod sprite;
mod text_format;
mod orthogonal_direction;
mod box_junction;
mod direction;

#[cfg(test)]
mod surface_tester;
#[cfg(test)]
mod tests;

pub use self::cell_size::CellSize;
pub use self::char_attribute::CharAttribute;
pub use self::char_attribute::CharFlags;
pub use self::character::Character;
pub use self::character::SpecialChar;
pub use self::char_variant::CharVariant;
pub(crate) use self::clip_area::ClipArea;
pub use self::color::Color;
pub(crate) use self::cursor::Cursor;
pub use self::image::Image;
pub use self::image::*;
pub use self::line_format::LineType;
pub use self::line_format::PolyLineFormat;
pub use self::line_format::PolyLineFormatBuilder;
pub use self::line_format::LineCap;
pub use self::point::Point;
pub use self::rect::Rect;
pub use self::rect::RectAlignment;
pub use self::size::Size;
pub use self::surface::SixelRegion;
pub use self::surface::Surface;
pub use self::sprite::Sprite;
pub use self::text_format::TextAlignment;
pub use self::text_format::TextFormat;
pub use self::text_format::TextFormatBuilder;
pub use self::text_format::WrapType;
pub use self::orthogonal_direction::OrthogonalDirection;

use self::box_junction::BOX_JUNCTION;
use self::direction::Direction;


#[cfg(test)]
pub(crate) use self::surface_tester::SurfaceTester;
