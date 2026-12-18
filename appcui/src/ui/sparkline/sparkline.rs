use std::collections::VecDeque;

use super::{BarScale, DisplayedValue, Flags, Type};
use crate::prelude::*;

const DEFAULT_CAPACITY: usize = 1024;
const DEFAULT_VALUE_WIDTH: u8 = 6;
/// Large enough for the longest number `FormatNumber` can write (including the fill characters)
const VALUE_BUFFER_SIZE: usize = 512;
/// Text drawn instead of the value when the newest value is a gap (NaN or infinite)
const GAP_TEXT: &str = "-";

/// Computes the values drawn at the lowest and at the highest level.
///
/// NaN and infinite values are ignored. Returns `None` when nothing is left to draw.
pub(super) fn compute_range<T>(scale: &BarScale<T>, values: impl Iterator<Item = f64>) -> Option<(f64, f64)>
where
    T: Number + 'static,
{
    let (smallest, largest) = values.filter(|v| v.is_finite()).fold(None, |range, v| match range {
        None => Some((v, v)),
        Some((low, high)) => Some((v.min(low), v.max(high))),
    })?;
    Some(match scale {
        BarScale::FitData => (smallest, largest),
        BarScale::FromZero => (smallest.min(0.0), largest.max(0.0)),
        BarScale::FromZeroMinRange { min, max } => (min.to_f64().min(smallest).min(0.0), max.to_f64().max(largest).max(0.0)),
        BarScale::Fixed { min, max } => (min.to_f64(), max.to_f64()),
    })
}

/// Converts a finite value into a level between 1 and `levels`.
///
/// An empty range (`low` is not smaller than `high`) gives half of the levels.
pub(super) fn value_to_level(value: f64, low: f64, high: f64, levels: u32) -> u32 {
    // a NaN limit can not be compared with anything, so it also means an empty range
    if low.partial_cmp(&high) != Some(std::cmp::Ordering::Less) {
        return levels / 2;
    }
    // `high - low` overflows for a range wider than f64::MAX; half of every term keeps the same ratio
    let (value, low, high) = if (high - low).is_finite() {
        (value, low, high)
    } else {
        (value / 2.0, low / 2.0, high / 2.0)
    };
    let ratio = (value.clamp(low, high) - low) / (high - low);
    1 + (ratio * (levels - 1) as f64).round() as u32
}

/// Number of columns left for the bars when the value text is shown (the text needs
/// `value_width` cells or more, and an empty cell before it).
///
/// Returns `None` if there is no room for the text and at least one bar.
pub(super) fn plot_width_with_text(width: u32, value_width: u8, text_width: usize) -> Option<u32> {
    let reserved = text_width.max(value_width as usize) + 1;
    let plot_width = (width as usize).checked_sub(reserved)?;
    if plot_width > 0 {
        Some(plot_width as u32)
    } else {
        None
    }
}

/// Mean of the finite values.
///
/// `None` when `values` is empty. A non-finite result means every value was a gap.
pub(super) fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut sum = 0.0;
    let mut count = 0u32;
    let mut seen = false;
    for value in values {
        seen = true;
        if value.is_finite() {
            sum += value;
            count += 1;
        }
    }
    if !seen {
        None
    } else if count == 0 {
        Some(f64::NAN)
    } else {
        Some(sum / count as f64)
    }
}

/// Columns left for the bars when the text is the mean of those columns.
///
/// The search starts from `value_width`. `text_len` is the width of the text for the mean of
/// that many columns. A longer text narrows the window and is measured again. A shorter text
/// does not widen the window. Returns `None` when the text and one bar do not fit.
pub(super) fn visible_plot_width(width: u32, value_width: u8, mut text_len: impl FnMut(u32) -> usize) -> Option<u32> {
    let mut guess = value_width as usize;
    let mut columns = plot_width_with_text(width, value_width, guess)?;
    for _ in 0..4 {
        let len = text_len(columns);
        if len <= guess {
            return Some(columns);
        }
        guess = len;
        columns = plot_width_with_text(width, value_width, guess)?;
    }
    let len = text_len(columns);
    if len <= guess { Some(columns) } else { plot_width_with_text(width, value_width, len) }
}

#[CustomControl(overwrite = OnPaint, internal = true)]
/// A compact, display-only chart that shows the most recent values of a numeric series.
///
/// Every value takes one column, with the newest value in the rightmost one. When there are more
/// values than columns only the newest ones are drawn; when there are fewer, the empty columns are
/// on the left. The control is always one row tall. [`Type::Block`] draws 8 levels in a column.
/// [`Type::Braille`] and [`Type::HeatMap`] draw 4.
///
/// The control stores up to [`capacity`](Self::capacity) values. Adding a value to a full
/// sparkline drops the oldest one, which makes live updates cheap.
///
/// The scale is computed from the visible values only, so an old spike stops flattening the chart
/// once it leaves the visible area. **The default scale is [`BarScale::FitData`]**, while the other
/// charts start with [`BarScale::FromZero`]: it makes the trend visible, but it can also make small
/// changes look large. Use [`set_scale`](Self::set_scale) to change it.
///
/// The lowest value is still drawn as a thin bar: an empty column always means that there is no
/// data. For floating-point types, NaN and infinite values are gaps: they take one column, are
/// drawn empty, and are ignored by the scale.
///
/// With [`Flags::ShowValue`], the displayed value is written to the right of the bars. The default
/// is the newest value; [`set_displayed_value`](Self::set_displayed_value) can show an average instead.
///
/// Methods that change the data or the settings do not repaint the screen by themselves. Return
/// [`EventProcessStatus::Processed`] from the event handler that calls them.
///
/// # Example
/// ```rust, no_run
/// use appcui::prelude::*;
///
/// let mut cpu = Sparkline::<u32>::new(layout!("x:1,y:1,w:32,h:1"), sparkline::Flags::ShowValue);
/// cpu.set_scale(sparkline::BarScale::FromZero);
/// cpu.set_number_format(FormatNumber::new(10).suffix("%"));
/// cpu.add_values([12, 35, 28, 61]);
/// ```
pub struct Sparkline<T>
where
    T: Number + 'static,
{
    flags: Flags,
    glyph_type: Type,
    displayed_value: DisplayedValue,
    values: VecDeque<T>,
    capacity: usize,
    scale: BarScale<T>,
    number_format: FormatNumber,
    value_width: u8,
    attr: Option<CharAttribute>,
}

impl<T> Sparkline<T>
where
    T: Number + 'static,
{
    /// Creates an empty sparkline.
    ///
    /// `layout` places the control. The height is always one row: a taller layout is clamped.
    /// `flags` selects optional behavior; see [`Flags`].
    ///
    /// A new sparkline stores up to 1024 values, uses [`BarScale::FitData`], [`Type::Block`],
    /// [`DisplayedValue::Last`] and the first bar color of the theme, and reserves 6 cells for the value
    /// text. The value is written with two
    /// decimals when `T` is a floating-point type or with thousands separators when `T` is an
    /// integer.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let s = Sparkline::<i32>::new(layout!("x:1,y:1,w:20"), sparkline::Flags::None);
    /// ```
    pub fn new(layout: Layout, flags: Flags) -> Self {
        let mut me = Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled),
            flags,
            glyph_type: Type::Block,
            displayed_value: DisplayedValue::Last,
            values: VecDeque::new(),
            capacity: DEFAULT_CAPACITY,
            scale: BarScale::FitData,
            number_format: if T::is_float() {
                FormatNumber::new(10).decimals(2)
            } else {
                FormatNumber::new(10).group(3, b',')
            },
            value_width: DEFAULT_VALUE_WIDTH,
            attr: None,
        };
        me.set_size_bounds(1, 1, u16::MAX, 1);
        me
    }

    /// Appends a value. If the sparkline is full, the oldest value is dropped.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut s = Sparkline::<f64>::new(layout!("x:1,y:1,w:20"), sparkline::Flags::None);
    /// s.add_value(1.5);
    /// s.add_value(f64::NAN); // a gap: no data for this position
    /// s.add_value(2.5);
    /// ```
    pub fn add_value(&mut self, value: T) {
        while self.values.len() >= self.capacity {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }

    /// Appends several values, in order. The oldest values are dropped if the capacity is exceeded.
    pub fn add_values(&mut self, values: impl IntoIterator<Item = T>) {
        for value in values {
            self.add_value(value);
        }
    }

    /// Replaces all values. If there are more values than the capacity, only the last ones are kept.
    pub fn set_values(&mut self, values: impl IntoIterator<Item = T>) {
        self.values.clear();
        self.add_values(values);
    }

    /// Removes all values. The settings (scale, format, color, capacity, ...) are kept.
    #[inline(always)]
    pub fn clear(&mut self) {
        self.values.clear();
    }

    /// Iterates over the stored values, from the oldest to the newest.
    #[inline(always)]
    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.values.iter()
    }

    /// Returns the newest value, or `None` if there are no values.
    #[inline(always)]
    pub fn last_value(&self) -> Option<T> {
        self.values.back().copied()
    }

    /// Returns the number of stored values.
    #[inline(always)]
    pub fn count(&self) -> usize {
        self.values.len()
    }

    /// Returns the maximum number of stored values.
    #[inline(always)]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Sets the maximum number of stored values. A capacity of 0 is treated as 1.
    ///
    /// If more values are already stored, the oldest ones are dropped.
    pub fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity.max(1);
        let extra = self.values.len().saturating_sub(self.capacity);
        self.values.drain(..extra);
    }

    /// Sets how values map to heights. The range is computed from the visible values.
    ///
    /// * [`BarScale::FitData`] stretches the smallest and largest visible values over the full
    ///   height. This is the default. Equal values are drawn at half height.
    /// * [`BarScale::FromZero`] uses a range that also includes zero.
    /// * [`BarScale::FromZeroMinRange`] does the same, and also includes `min` and `max`.
    /// * [`BarScale::Fixed`] uses the given `min` and `max`. Values outside them are drawn at the
    ///   nearest edge.
    ///
    /// A bar grows from the bottom of the cell, even when the range has negative values.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut s = Sparkline::<u32>::new(layout!("x:1,y:1,w:20"), sparkline::Flags::None);
    /// s.set_scale(sparkline::BarScale::Fixed { min: 0, max: 100 });
    /// ```
    #[inline(always)]
    pub fn set_scale(&mut self, scale: BarScale<T>) {
        self.scale = scale;
    }

    /// Sets the characters used for the bars.
    ///
    /// * [`Type::Block`] uses 8 levels (`▁▂▃▄▅▆▇█`). This is the default.
    /// * [`Type::Braille`] uses 4 levels, filling a Braille cell from the bottom (`⣀⣤⣶⣿`).
    /// * [`Type::HeatMap`] uses 4 shades, from light to solid (`░▒▓█`).
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut s = Sparkline::<u32>::new(layout!("x:1,y:1,w:20"), sparkline::Flags::None);
    /// s.set_type(sparkline::Type::Braille);
    /// ```
    #[inline(always)]
    pub fn set_type(&mut self, glyph_type: Type) {
        self.glyph_type = glyph_type;
    }

    /// Sets which number is written with [`Flags::ShowValue`].
    ///
    /// * [`DisplayedValue::Last`] is the newest value. This is the default. A gap is written as `-`.
    /// * [`DisplayedValue::VisibleAverage`] is the mean of the finite values drawn as bars.
    /// * [`DisplayedValue::Average`] is the mean of every finite stored value, including values that have
    ///   scrolled off the left. The bars still show only the visible window.
    ///
    /// Gaps are left out of both means. A mean of an `i32` (or any integer) sparkline is written
    /// with the integer format, so the fraction appears only when [`set_number_format`](Self::set_number_format)
    /// asks for decimals.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut s = Sparkline::<f64>::new(layout!("x:1,y:1,w:20"), sparkline::Flags::ShowValue);
    /// s.set_displayed_value(sparkline::DisplayedValue::VisibleAverage);
    /// ```
    #[inline(always)]
    pub fn set_displayed_value(&mut self, displayed_value: DisplayedValue) {
        self.displayed_value = displayed_value;
    }

    /// Sets the format of the value text, drawn with [`Flags::ShowValue`].
    #[inline(always)]
    pub fn set_number_format(&mut self, format: FormatNumber) {
        self.number_format = format;
    }

    /// Sets the minimum number of cells reserved for the value text, drawn with
    /// [`Flags::ShowValue`].
    ///
    /// A longer text takes as many cells as it needs. Use a width that fits every expected value,
    /// so that the bars do not shift when the length of the text changes.
    #[inline(always)]
    pub fn set_value_width(&mut self, width: u8) {
        self.value_width = width;
    }

    /// Overrides the color of the bars. `None` uses the first bar color of the theme.
    ///
    /// A disabled sparkline always uses the inactive chart color of the theme.
    #[inline(always)]
    pub fn set_attr(&mut self, attr: Option<CharAttribute>) {
        self.attr = attr;
    }

    /// The number written next to the bars, and the columns left for the bars.
    ///
    /// `None` when the text and one bar do not fit.
    fn value_layout<'a>(&self, width: u32, buffer: &'a mut [u8]) -> Option<(&'a str, u32)> {
        if self.displayed_value == DisplayedValue::VisibleAverage {
            let columns = visible_plot_width(width, self.value_width, |columns| self.formatted_len(self.visible_number(columns), buffer))?;
            let text = self.format_displayed(self.visible_number(columns), buffer)?;
            return Some((text, columns));
        }
        let number = if self.displayed_value == DisplayedValue::Last {
            self.values.back().map(|v| v.to_f64())
        } else {
            mean(self.values.iter().map(|v| v.to_f64()))
        };
        let text = self.format_displayed(number, buffer)?;
        let columns = plot_width_with_text(width, self.value_width, text.chars().count())?;
        Some((text, columns))
    }

    /// Mean of the newest `columns` values. `None` when nothing is stored.
    fn visible_number(&self, columns: u32) -> Option<f64> {
        let start = self.values.len().saturating_sub(columns as usize);
        mean(self.values.range(start..).map(|v| v.to_f64()))
    }

    fn formatted_len(&self, value: Option<f64>, buffer: &mut [u8]) -> usize {
        self.format_displayed(value, buffer).map(|text| text.chars().count()).unwrap_or(0)
    }

    /// Empty without values, `-` when the displayed value is a gap, `None` if it can not be written.
    fn format_displayed<'a>(&self, value: Option<f64>, buffer: &'a mut [u8]) -> Option<&'a str> {
        match value {
            None => Some(""),
            Some(value) if value.is_finite() => self.number_format.write_float(value, buffer),
            Some(_) => Some(GAP_TEXT),
        }
    }
}

impl<T> OnPaint for Sparkline<T>
where
    T: Number + 'static,
{
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        surface.clear(Character::with_attributes(' ', theme.chart.background));
        let size = self.size();
        let (bar_attr, text_attr) = if self.is_enabled() {
            (self.attr.unwrap_or(theme.chart.bar[0]), theme.chart.label)
        } else {
            (theme.chart.inactive, theme.chart.inactive)
        };

        let mut plot_width = size.width;
        if self.flags.contains(Flags::ShowValue) {
            let mut buffer = [0u8; VALUE_BUFFER_SIZE];
            if let Some((text, columns)) = self.value_layout(size.width, &mut buffer) {
                plot_width = columns;
                let text_width = text.chars().count();
                surface.write_string(size.width as i32 - text_width as i32, 0, text, text_attr, false);
            }
        }

        let first = self.values.len().saturating_sub(plot_width as usize);
        let visible = self.values.range(first..).map(|v| v.to_f64());
        let Some((low, high)) = compute_range(&self.scale, visible.clone()) else {
            return;
        };
        let left = plot_width as i32 - visible.len() as i32;
        for (x, value) in (left..).zip(visible) {
            if !value.is_finite() {
                continue;
            }
            let level = value_to_level(value, low, high, self.glyph_type.levels());
            surface.write_char(x, 0, Character::with_attributes(self.glyph_type.glyph(level), bar_attr));
        }
    }
}
