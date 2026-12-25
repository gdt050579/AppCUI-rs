use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
/// Initialization flags for a [`struct@super::PropertyGrid`].
///
/// Combine values with `|`. `Flags::None` creates a property grid with the default behavior.
pub enum Flags {
    /// Shows a vertical scroll bar when the properties do not fit in the control.
    ScrollBars = 1,
}
