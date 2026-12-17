use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
/// Initialization flags for a [`struct@super::Sparkline`].
///
/// `Flags::None` draws only the bars.
pub enum Flags {
    /// Draws the newest value to the right of the bars.
    ///
    /// If the control is too narrow for the text and at least one bar, the text is not drawn
    /// and the bars use the full width.
    ShowValue = 1,
}
