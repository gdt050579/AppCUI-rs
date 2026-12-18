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

#[derive(Copy, Clone, PartialEq, Eq)]
/// Characters used to draw the bars of a [`struct@super::Sparkline`].
///
/// `Block` is the default. Both styles grow from the bottom of the cell.
pub enum Type {
    /// Eight block characters, from a thin bar to a full cell: `▁▂▃▄▅▆▇█`.
    Block,
    /// Four Braille characters, filling the cell from the bottom: `⣀⣤⣶⣿`.
    Braille,
}

impl Type {
    /// Number of levels this style can show in one cell.
    #[inline(always)]
    pub(super) fn levels(self) -> u32 {
        match self {
            Type::Block => 8,
            Type::Braille => 4,
        }
    }

    /// Character for `level`, from 1 (the lowest bar) to [`levels`](Self::levels).
    pub(super) fn glyph(self, level: u32) -> char {
        const BLOCK: [char; 8] = [
            '\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}', '\u{2588}',
        ];
        // two dots, four dots, six dots, then all eight, counting from the bottom of the cell
        const BRAILLE: [char; 4] = ['\u{28C0}', '\u{28E4}', '\u{28F6}', '\u{28FF}'];
        let glyphs: &[char] = match self {
            Type::Block => &BLOCK,
            Type::Braille => &BRAILLE,
        };
        glyphs[(level.clamp(1, glyphs.len() as u32) - 1) as usize]
    }
}
