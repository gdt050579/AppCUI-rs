use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
/// Initialization flags for a [`struct@super::Rating`].
///
/// Combine values with `|`. `Flags::None` draws the glyph row without extras.
pub enum Flags {
    /// Draws the value as ` 3/5` after the glyph row. If the control is too narrow
    /// for the text, the glyphs are drawn and the text is dropped.
    ShowValue = 1,
    /// Draws one space between glyphs, so `★★★☆☆` becomes `★ ★ ★ ☆ ☆`.
    Spaced = 2,
    /// Display only: the control is not focusable and ignores keys and mouse.
    ReadOnly = 4,
}

#[derive(Copy, Clone, PartialEq, Eq)]
/// Visual style of a [`super::Rating`]: the glyphs used for the filled and the empty points.
///
/// `Asterix` is plain ASCII, for terminals without good Unicode fonts.
pub enum Type {
    /// Stars: `★★★☆☆`.
    Stars,
    /// Circles: `●●●○○`.
    Circles,
    /// Asterisks and dashes: `***--`.
    Asterix,
    /// Hearts: `♥♥♥♡♡`.
    Hearts,
}

impl Type {
    #[inline(always)]
    pub(super) fn filled(&self) -> char {
        match self {
            Type::Stars => '★',
            Type::Circles => '●',
            Type::Asterix => '*',
            Type::Hearts => '♥',
        }
    }
    #[inline(always)]
    pub(super) fn empty(&self) -> char {
        match self {
            Type::Stars => '☆',
            Type::Circles => '○',
            Type::Asterix => '-',
            Type::Hearts => '♡',
        }
    }
}
