use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
pub enum Flags {
    ScrollBars = 0x0001,
    CheckBoxes = 0x0002,
    HighlightSelectedItemWhenInactive = 0x0004,
}
