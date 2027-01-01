use EnumBitFlags::EnumBitFlags;

/// Initialization flags for a [`VirtualListBox`](super::VirtualListBox).
#[EnumBitFlags(bits = 8)]
pub enum Flags {
    /// Shows a vertical and a horizontal scroll bar when the list has the focus
    ScrollBars = 0x0001,
    /// Adds a check box in front of every item (checked with `Space`, `Insert`, `Shift+Up/Down`, `Ctrl+A` or the mouse)
    CheckBoxes = 0x0002,
    /// The current item is highlighted even when the list does not have the focus
    HighlightSelectedItemWhenInactive = 0x0004,
    /// Lines longer than the width of the list are wrapped (at word boundaries when possible)
    WordWrap = 0x0008,
    /// New line characters (`\n`, `\r\n`) split an item into several lines. Without it, a new line is shown as `↵`
    MultiLine = 0x0010,
    /// Shows a one character icon in front of every item
    SmallIcons = 0x0020,
    /// Shows a two character icon (or one wide character, such as an emoji) in front of every item
    LargeIcons = 0x0040,
    /// The last item becomes the current item when the list is created and whenever the count grows (useful for logs)
    AutoScroll = 0x0080,
}
