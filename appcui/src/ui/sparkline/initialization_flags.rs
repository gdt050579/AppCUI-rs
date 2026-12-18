use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
/// Initialization flags for a [`struct@super::Sparkline`].
///
/// `Flags::None` draws only the bars.
pub enum Flags {
    /// Draws the displayed value to the right of the bars. The default is the newest value.
    ///
    /// If the control is too narrow for the text and at least one bar, the text is not drawn
    /// and the bars use the full width.
    ShowValue = 1,
}

#[derive(Copy, Clone, PartialEq, Eq)]
/// Characters used to draw the bars of a [`struct@super::Sparkline`].
///
/// `Block` is the default. `Block` and `Braille` grow from the bottom of the cell.
/// `HeatMap` uses a darker shade for a larger value.
pub enum Type {
    /// Eight block characters, from a thin bar to a full cell: `▁▂▃▄▅▆▇█`.
    Block,
    /// Four Braille characters, filling the cell from the bottom: `⣀⣤⣶⣿`.
    Braille,
    /// Four shades, from light to solid: `░▒▓█`.
    HeatMap,
}

impl Type {
    /// Number of levels this style can show in one cell.
    #[inline(always)]
    pub(super) fn levels(self) -> u32 {
        match self {
            Type::Block => 8,
            Type::Braille | Type::HeatMap => 4,
        }
    }

    /// Character for `level`, from 1 (the lowest bar) to [`levels`](Self::levels).
    pub(super) fn glyph(self, level: u32) -> char {
        const BLOCK: [char; 8] = [
            '\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}', '\u{2588}',
        ];
        // two dots, four dots, six dots, then all eight, counting from the bottom of the cell
        const BRAILLE: [char; 4] = ['\u{28C0}', '\u{28E4}', '\u{28F6}', '\u{28FF}'];
        const HEAT_MAP: [char; 4] = ['\u{2591}', '\u{2592}', '\u{2593}', '\u{2588}'];
        let glyphs: &[char] = match self {
            Type::Block => &BLOCK,
            Type::Braille => &BRAILLE,
            Type::HeatMap => &HEAT_MAP,
        };
        glyphs[(level.clamp(1, glyphs.len() as u32) - 1) as usize]
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
/// Which number [`struct@super::Sparkline`] writes next to the bars when [`Flags::ShowValue`] is set.
///
/// `Last` is the default. An average ignores gaps (NaN and infinite values).
pub enum DisplayedValue {
    /// The newest value. A gap is written as `-`.
    Last,
    /// The mean of the finite values drawn as bars.
    VisibleAverage,
    /// The mean of every finite stored value, including those that have scrolled off.
    Average,
}
