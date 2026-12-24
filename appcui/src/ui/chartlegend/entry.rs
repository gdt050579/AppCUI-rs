use crate::graphics::CharAttribute;
use crate::utils::IsWideChar;
use flat_string::FlatString;

/// One item of a [`struct@super::ChartLegend`].
///
/// An entry has a marker, a label, an optional color and an optional description.
/// Build one with [`EntryBuilder`], or convert a `&str`. A string becomes an entry with
/// that label, the default marker (`■`), an automatic color and no description.
pub struct Entry {
    pub(super) marker: FlatString<14>,
    pub(super) label: String,
    pub(super) attr: Option<CharAttribute>,
    pub(super) description: String,
}

impl Entry {
    /// Column (relative to the start of the entry) where the label starts.
    pub(super) fn label_offset(&self) -> i32 {
        match cells_count(&self.marker) {
            0 => 0,
            width => width + 1,
        }
    }
    /// Number of cells used by the marker, the space after it and the label.
    pub(super) fn width(&self) -> i32 {
        self.label_offset() + cells_count(&self.label)
    }
}

impl From<&str> for Entry {
    fn from(label: &str) -> Self {
        EntryBuilder::new(label).build()
    }
}

/// Number of cells used by a text. Wide characters (most emojis) use two cells.
fn cells_count(text: &str) -> i32 {
    text.chars().map(|ch| if ch.is_wide_char() { 2 } else { 1 }).sum()
}

/// Builds an [`Entry`].
///
/// # Example
/// ```rust
/// use appcui::prelude::*;
///
/// let entry = chartlegend::EntryBuilder::new("CPU")
///     .marker("▓▓")
///     .attr(CharAttribute::with_fore_color(Color::Red))
///     .description("Processor usage")
///     .build();
/// ```
pub struct EntryBuilder {
    entry: Entry,
}

impl EntryBuilder {
    /// Starts an entry with this label, the marker `■`, an automatic color and no description.
    pub fn new(label: &str) -> Self {
        Self {
            entry: Entry {
                marker: FlatString::from_str("■"),
                label: String::from(label),
                attr: None,
                description: String::new(),
            },
        }
    }
    /// Sets the text drawn before the label. It can have several characters (for example `▒▒`) or
    /// an emoji. If it is empty, only the label is drawn. Only the characters that fit in 14 bytes
    /// are kept.
    pub fn marker(mut self, marker: &str) -> Self {
        self.entry.marker = FlatString::from_str(marker);
        self
    }
    /// Sets the color of the marker. Without this, the legend uses the next theme chart color.
    pub fn attr(mut self, attr: CharAttribute) -> Self {
        self.entry.attr = Some(attr);
        self
    }
    /// Sets the text shown in a tooltip when the entry is hovered.
    pub fn description(mut self, description: &str) -> Self {
        self.entry.description = String::from(description);
        self
    }
    /// Returns the finished entry.
    pub fn build(self) -> Entry {
        self.entry
    }
}
