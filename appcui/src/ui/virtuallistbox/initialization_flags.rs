use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
pub enum Flags {
    ScrollBars = 0x0001,
    CheckBoxes = 0x0002,
    HighlightSelectedItemWhenInactive = 0x0004,
    WordWrap = 0x0008,
    MultiLine = 0x0010,
    SmallIcons = 0x0020,
    LargeIcons = 0x0040,
    AutoScroll = 0x0080,
}
