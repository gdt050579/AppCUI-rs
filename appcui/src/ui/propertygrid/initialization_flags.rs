use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
/// Initialization flags for a [`struct@super::PropertyGrid`].
///
/// Combine values with `|`. `Flags::None` shows the properties with no extras.
pub enum Flags {
    /// Shows a vertical scroll bar while the property grid has the focus.
    ScrollBars = 1,
    /// Shows a search bar while the property grid has the focus. Typing filters the
    /// properties: only those whose name contains the text (ignoring case) stay visible.
    SearchBar = 2,
}
