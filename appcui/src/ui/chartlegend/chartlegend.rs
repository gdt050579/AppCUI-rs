use super::{Arrangement, Entry};
use crate::prelude::*;
use crate::utils::IsWideChar;

const SPACE_BETWEEN_COLUMNS: i32 = 3;

#[CustomControl(overwrite = OnPaint + OnMouseEvent, internal = true)]
/// A display-only control that explains the colors or the symbols used in a chart.
///
/// Each [`Entry`] is drawn as a marker followed by a label. [`Arrangement`] selects if the
/// entries are placed on one row, on one column or in a grid. Entries that do not fit in the
/// control are clipped.
///
/// A legend does not receive the focus and raises no events. Hovering an entry that has a
/// description shows that description in a tooltip.
pub struct ChartLegend {
    pub(super) entries: Vec<Entry>,
    arrangement: Arrangement,
    text_attr: Option<CharAttribute>,
    // the position of each column, computed when the entries or the arrangement change
    columns: Vec<i32>,
    pub(super) hovered: Option<usize>,
}

impl ChartLegend {
    /// Creates an empty legend.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut legend = ChartLegend::new(layout!("x:1,y:1,w:40,h:2"), chartlegend::Arrangement::Grid(3));
    /// legend.add_entries(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    /// ```
    pub fn new(layout: Layout, arrangement: Arrangement) -> Self {
        Self {
            base: ControlBase::with_status_flags(
                layout,
                StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptMouseOver,
            ),
            entries: Vec::new(),
            arrangement,
            text_attr: None,
            columns: Vec::new(),
            hovered: None,
        }
    }
    /// Adds one entry. `entry` can be a label or the result of [`EntryBuilder::build`](super::EntryBuilder::build).
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut legend = ChartLegend::new(layout!("x:1,y:1,w:40,h:1"), chartlegend::Arrangement::Row);
    /// legend.add_entry("CPU");
    /// legend.add_entry(chartlegend::EntryBuilder::new("Duck").marker("🦆").build());
    /// ```
    pub fn add_entry<E>(&mut self, entry: E)
    where
        E: Into<Entry>,
    {
        self.add_entries([entry]);
    }
    /// Adds several entries.
    pub fn add_entries<E>(&mut self, entries: impl IntoIterator<Item = E>)
    where
        E: Into<Entry>,
    {
        self.entries.extend(entries.into_iter().map(|entry| entry.into()));
        self.update_columns();
    }
    /// Removes all the entries.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.update_columns();
    }
    /// Returns the number of entries.
    #[inline(always)]
    pub fn entries_count(&self) -> usize {
        self.entries.len()
    }
    /// Returns how the entries are placed.
    #[inline(always)]
    pub fn arrangement(&self) -> Arrangement {
        self.arrangement
    }
    /// Sets how the entries are placed.
    pub fn set_arrangement(&mut self, arrangement: Arrangement) {
        self.arrangement = arrangement;
        self.update_columns();
    }
    /// Returns the attribute of the labels, or `None` if the theme text color is used.
    #[inline(always)]
    pub fn text_attr(&self) -> Option<CharAttribute> {
        self.text_attr
    }
    /// Sets the attribute of the labels. `None` (the default) uses the theme text color.
    pub fn set_text_attr(&mut self, attr: Option<CharAttribute>) {
        self.text_attr = attr;
    }

    fn update_columns(&mut self) {
        let count = self.arrangement.columns(self.entries.len());
        self.columns.clear();
        let mut x = 0;
        for column in 0..count.min(self.entries.len()) {
            self.columns.push(x);
            let width = self.entries.iter().skip(column).step_by(count).map(Entry::width).max();
            x += width.unwrap_or(0) + SPACE_BETWEEN_COLUMNS;
        }
        // the entry under the mouse may have been moved or removed
        if self.hovered.take().is_some() {
            self.hide_tooltip();
        }
    }
    fn entry_position(&self, index: usize) -> Point {
        let count = self.columns.len();
        Point::new(self.columns[index % count], (index / count) as i32)
    }
    fn entry_index_at(&self, x: i32, y: i32) -> Option<usize> {
        self.entries.iter().enumerate().position(|(index, entry)| {
            let pos = self.entry_position(index);
            (y == pos.y) && (x >= pos.x) && (x < pos.x + entry.width())
        })
    }
    fn write_text(&self, surface: &mut Surface, mut x: i32, y: i32, text: &str, attr: CharAttribute) {
        let right = self.size().width as i32;
        for ch in text.chars() {
            let width = if ch.is_wide_char() { 2 } else { 1 };
            // half of a wide character would be drawn over the next control
            if x + width > right {
                return;
            }
            surface.write_char(x, y, Character::with_attributes(ch, attr));
            if width == 2 {
                surface.write_char(x + 1, y, Character::with_attributes(' ', attr));
            }
            x += width;
        }
    }
}

impl OnPaint for ChartLegend {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let enabled = self.is_enabled();
        let text_attr = if enabled {
            self.text_attr.unwrap_or(theme.text.normal)
        } else {
            theme.text.inactive
        };
        for (index, entry) in self.entries.iter().enumerate() {
            let pos = self.entry_position(index);
            let marker_attr = if enabled {
                entry
                    .attr
                    .unwrap_or_else(|| CharAttribute::with_fore_color(theme.chart.bar[index % 4].foreground))
            } else {
                theme.text.inactive
            };
            self.write_text(surface, pos.x, pos.y, &entry.marker, marker_attr);
            self.write_text(surface, pos.x + entry.label_offset(), pos.y, &entry.label, text_attr);
        }
    }
}

impl OnMouseEvent for ChartLegend {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        let index = match event {
            MouseEvent::Enter | MouseEvent::Leave => None,
            MouseEvent::Over(pos) => self.entry_index_at(pos.x, pos.y),
            _ => return EventProcessStatus::Ignored,
        };
        if index == self.hovered {
            return EventProcessStatus::Ignored;
        }
        self.hovered = index;
        match index {
            Some(index) if !self.entries[index].description.is_empty() => {
                let entry = &self.entries[index];
                let pos = self.entry_position(index);
                let right = (pos.x + entry.width()).min(self.size().width as i32) - 1;
                self.show_tooltip_on_rect(&entry.description, &Rect::new(pos.x, pos.y, right, pos.y));
            }
            _ => self.hide_tooltip(),
        }
        EventProcessStatus::Processed
    }
}
