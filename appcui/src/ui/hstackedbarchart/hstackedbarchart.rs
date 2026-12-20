use super::events::{EventData, EventType};
use super::{BarSpan, BarsStack, Flags, StackBarDrawMode, StackBarScale, YAxisLabelFormat, YAxisLabelMode};
use crate::prelude::*;
use crate::ui::components::{paint_segment_horizontal, resolve_attr, segment_cols, StackWithLayout, ValueMapping};
use std::any::TypeId;

const INT_FORMAT: FormatNumber = FormatNumber::new(10).group(3, b',');

#[derive(Copy, Clone)]
pub(super) struct Defaults {
    pub(super) thickness: u8,
    pub(super) spacing: u8,
    pub(super) draw_mode: StackBarDrawMode,
    pub(super) attr: Option<CharAttribute>,
}

pub(super) struct XAxis {
    pub(super) step: u8,
    pub(super) visible: bool,
    pub(super) show_grid: bool,
    pub(super) zero: i32,
    pub(super) left_value: f64,
    pub(super) left_step: f64,
}

pub(super) struct YAxis {
    pub(super) width: u8,
    pub(super) label_format: YAxisLabelFormat,
    pub(super) spans: Vec<BarSpan>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub(super) enum Selection {
    #[default]
    None,
    Stack(u32),
    Cell(u32, u32),
}

#[CustomControl(overwrite = OnPaint + OnResize + OnKeyPressed + OnMouseEvent, internal = true)]
/// A horizontal stacked bar chart for rows of numeric segments of type `T`.
///
/// Each row is a [`BarsStack`]. Positive segments stack to the right of zero and negative
/// segments stack to the left. Scale, axis labels, the default segment appearance, and number
/// formatting are set through the methods on this type. Optional behavior, such as scroll bars,
/// a zero line, and dimming unselected stacks, is controlled by [`Flags`].
///
/// Clicking a segment selects it and raises a cell-selected event. Clicking outside any segment
/// clears the selection. Double-clicking a stack selects the whole row and raises a
/// stack-selected event. Hovering a segment shows a tooltip with the stack total and the segment
/// value, plus their labels when those labels are set. In percentage scale the tooltip also shows
/// the segment's share of its stack.
///
/// When the chart has focus, Up and Down select the previous or next stack, and Left and Right
/// move between segments of the current stack. Home and End scroll to the ends of the chart.
/// Ctrl+Up and Ctrl+Down scroll by one stack. The mouse wheel scrolls vertically.
pub struct HStackedBarChart<T>
where
    T: Number + 'static,
{
    pub(super) flags: Flags,
    pub(super) stacks: Vec<StackWithLayout<T>>,
    pub(super) stacks_height: u32,
    pub(super) top_scroll: i32,
    pub(super) first_visible_stack: u32,
    pub(super) scroll_anchor: u32,
    keep_scroll_anchor: bool,
    pub(super) selection: Selection,
    pub(super) hovered: Option<(u32, u32)>,
    pub(super) tooltip_text: String,
    pub(super) scrollbars: ScrollBars,
    pub(super) surface: Surface,
    pub(super) defaults: Defaults,
    pub(super) scale: StackBarScale<T>,
    pub(super) number_format: FormatNumber,
    pub(super) percentage_format: FormatNumber,
    pub(super) xaxis: XAxis,
    pub(super) yaxis: YAxis,
}

impl<T> HStackedBarChart<T>
where
    T: Number + 'static,
{
    /// Creates an empty horizontal stacked bar chart.
    ///
    /// `layout` places the control. `flags` selects optional behavior; see [`Flags`].
    ///
    /// A new chart scales stacks with [`StackBarScale::FromZero`], shows the X axis and its
    /// grid, and formats labels with two decimals when `T` is a floating-point type or with
    /// thousands separators when `T` is an integer. Percentage labels use a `%` suffix.
    /// Segments use the theme bar colors, a thickness of 1, and a spacing of 1 until a default
    /// is changed. Theme colors cycle by segment index, so the first segment of every stack
    /// shares a color. Category labels are hidden until [`Self::set_yaxis_label_mode`] is
    /// called. The column reserved for those labels is 6 characters wide, and grid lines are
    /// 3 columns apart.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let chart = HStackedBarChart::<i32>::new(
    ///     layout!("d:f"),
    ///     hstackedbarchart::Flags::ScrollBars | hstackedbarchart::Flags::ShowZeroLineOnXAxis,
    /// );
    /// ```
    pub fn new(layout: Layout, flags: Flags) -> Self {
        let extra = if flags.contains(Flags::ScrollBars) {
            StatusFlags::IncreaseRightMarginOnFocus
        } else {
            StatusFlags::None
        };
        Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput | extra),
            flags,
            stacks: Vec::new(),
            stacks_height: 0,
            top_scroll: 0,
            first_visible_stack: 0,
            scroll_anchor: 0,
            keep_scroll_anchor: false,
            selection: Selection::None,
            hovered: None,
            tooltip_text: String::new(),
            scrollbars: ScrollBars::new(flags.contains(Flags::ScrollBars)),
            surface: Surface::new(1, 1),
            defaults: Defaults {
                thickness: 1,
                spacing: 1,
                draw_mode: StackBarDrawMode::default(),
                attr: None,
            },
            scale: StackBarScale::FromZero,
            number_format: if T::is_float() {
                FormatNumber::new(10).decimals(2)
            } else {
                FormatNumber::new(10).group(3, b',')
            },
            percentage_format: FormatNumber::new(10).suffix("%"),
            xaxis: XAxis {
                step: 3,
                visible: true,
                show_grid: true,
                zero: 0,
                left_value: 0.0,
                left_step: 0.0,
            },
            yaxis: YAxis {
                width: 6,
                label_format: YAxisLabelFormat::None,
                spans: Vec::new(),
            },
        }
    }
    /// Appends one stack and repaints the chart.
    ///
    /// `stack` may be a [`BarsStack`] or any type that converts into one, such as an array
    /// of values or the result of [`BarsStackBuilder::build`](BarsStackBuilder::build).
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stack([10, 20, 5]);
    /// chart.add_stack(BarsStackBuilder::new().label("Q1").bars([4, -2]).build());
    /// ```
    pub fn add_stack<S>(&mut self, stack: S)
    where
        S: Into<BarsStack<T>>,
    {
        let entry = self.new_entry(stack.into());
        self.stacks.push(entry);
        self.repaint_surface();
    }
    /// Appends several stacks and repaints the chart once.
    ///
    /// Each item may be a [`BarsStack`] or any type that converts into one.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stacks([[1, 2, 3], [4, 5, 6]]);
    /// ```
    pub fn add_stacks<S>(&mut self, stacks: impl IntoIterator<Item = S>)
    where
        S: Into<BarsStack<T>>,
    {
        for stack in stacks {
            let entry = self.new_entry(stack.into());
            self.stacks.push(entry);
        }
        self.repaint_surface();
    }
    /// Returns the number of stacks in the chart.
    #[inline(always)]
    pub fn stacks_count(&self) -> usize {
        self.stacks.len()
    }
    /// Scrolls the chart vertically so the stack at `index` is visible.
    ///
    /// When the stack fits in the plot area, the chart scrolls the minimum amount needed to show
    /// it entirely. A stack that is already fully visible leaves the scroll position unchanged.
    /// A stack taller than the plot area is scrolled until part of it is on screen.
    /// Does nothing if `index` is out of range.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
    /// chart.ensure_visible(2);
    /// ```
    pub fn ensure_visible(&mut self, index: usize) {
        if index >= self.stacks.len() {
            return;
        }
        self.update_layout();
        let plot_height = self.plot_rows().max(0);
        if plot_height <= 0 {
            return;
        }
        let top = self.stacks[index].pos;
        let bottom = top + self.stacks[index].stack.actual_thickness() as i32;
        let view_top = self.top_scroll;
        let view_bottom = view_top + plot_height;
        let new_scroll = if bottom - top <= plot_height {
            if top >= view_top && bottom <= view_bottom {
                return;
            }
            if top < view_top {
                top
            } else {
                bottom - plot_height
            }
        } else if bottom <= view_top {
            bottom - plot_height
        } else if top >= view_bottom {
            top
        } else {
            return;
        };
        let new_scroll = new_scroll.clamp(0, self.max_top_scroll());
        if new_scroll != self.top_scroll {
            self.top_scroll = new_scroll;
            self.repaint_surface();
        }
    }
    /// Returns an immutable reference to the stack at `index`, or `None` if out of range.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stack([3, 4]);
    /// if let Some(stack) = chart.get_stack(0) {
    ///     assert_eq!(stack.count(), 2);
    /// }
    /// ```
    #[inline(always)]
    pub fn get_stack(&self, index: usize) -> Option<&BarsStack<T>> {
        self.stacks.get(index).map(|entry| &entry.stack)
    }
    /// Mutates the stack at `index`, then relayouts and repaints the chart.
    ///
    /// Does nothing if `index` is out of range.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stack([1, 2]);
    /// chart.update_stack(0, |stack| {
    ///     stack.set_label("Q1");
    ///     stack.get_mut(1).unwrap().set_value(20);
    /// });
    /// ```
    pub fn update_stack<F>(&mut self, index: usize, f: F)
    where
        F: FnOnce(&mut BarsStack<T>),
    {
        let defaults = self.defaults;
        if let Some(entry) = self.stacks.get_mut(index) {
            f(&mut entry.stack);
            entry.stack.update_actual_thickness(defaults.thickness, defaults.draw_mode);
            self.clamp_selection();
            self.clear_hovered();
            self.repaint_surface();
        }
    }
    /// Removes every stack, clears the selection, and repaints the chart.
    pub fn clear(&mut self) {
        self.stacks.clear();
        self.selection = Selection::None;
        self.clear_hovered();
        self.repaint_surface();
    }
    /// Sets how stack totals are mapped onto the plot width.
    ///
    /// Positive segments grow to the right of zero and negative segments grow to the left.
    ///
    /// * [`StackBarScale::FromZero`] draws every stack from zero. The visible range includes
    ///   zero and every stack's positive and negative totals.
    /// * [`StackBarScale::FromZeroMinRange`] does the same, and also expands the range so
    ///   that it covers `min` and `max`.
    /// * [`StackBarScale::FitData`] stretches the smallest and largest totals across the
    ///   full plot width. When those totals have no span, segments are not drawn.
    /// * [`StackBarScale::Fixed`] uses the given `min` and `max`. Totals outside that
    ///   range are drawn at the corresponding edge of the plot.
    /// * [`StackBarScale::Percentage`] scales each stack so the absolute values of its
    ///   segments sum to 100%.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.set_stacks_scale(hstackedbarchart::StackBarScale::Fixed { min: 0, max: 100 });
    /// ```
    pub fn set_stacks_scale(&mut self, scale: StackBarScale<T>) {
        self.scale = scale;
        self.repaint_surface();
    }
    /// Sets the format used for X-axis labels, the zero-line label, and hover tooltips.
    ///
    /// While the scale is [`StackBarScale::Percentage`], X-axis labels use
    /// [`Self::set_percentage_format`] instead. Tooltips still use this format for the
    /// stack total and the segment value.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<f64>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.set_number_format(FormatNumber::new(10).decimals(1));
    /// ```
    pub fn set_number_format(&mut self, format: FormatNumber) {
        self.number_format = format;
        self.repaint_surface();
    }
    /// Sets the format used for percentage values.
    ///
    /// This format is used for X-axis labels while the scale is [`StackBarScale::Percentage`],
    /// and for the share shown in a hover tooltip. A new chart uses a `%` suffix.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.set_percentage_format(FormatNumber::new(10).decimals(1).suffix("%"));
    /// ```
    pub fn set_percentage_format(&mut self, format: FormatNumber) {
        self.percentage_format = format;
        self.repaint_surface();
    }
    /// Sets the thickness, in cells, of stacks that do not specify their own.
    ///
    /// Values below 1 are treated as 1. A draw mode may raise the thickness further:
    /// [`StackBarDrawMode::Rectangle`] needs at least 2 cells and
    /// [`StackBarDrawMode::FilledRectangle`] needs at least 3. A stack can override this
    /// with [`BarsStack::set_thickness`](BarsStack::set_thickness).
    pub fn set_default_bar_height(&mut self, height: u8) {
        self.defaults.thickness = height.max(1);
        self.refresh_thickness();
        self.repaint_surface();
    }
    /// Sets the gap, in cells, before stacks that do not specify their own spacing.
    ///
    /// A stack can override this with [`BarsStack::set_spacing`](BarsStack::set_spacing).
    pub fn set_default_bar_spacing(&mut self, spacing: u8) {
        self.defaults.spacing = spacing;
        self.repaint_surface();
    }
    /// Sets the draw mode of segments that do not specify their own.
    ///
    /// A segment can override this with [`StackBar::set_draw_mode`](StackBar::set_draw_mode).
    /// The mode can raise the thickness of a stack when the chart is laid out.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.set_default_bar_drawmode(StackBarDrawMode::Fill(BarFillType::Shade50));
    /// ```
    pub fn set_default_bar_drawmode(&mut self, draw_mode: StackBarDrawMode) {
        self.defaults.draw_mode = draw_mode;
        self.refresh_thickness();
        self.repaint_surface();
    }
    /// Sets the character attribute of segments that do not specify their own.
    ///
    /// Until this is called, those segments cycle through the theme bar colors by segment
    /// index. A segment can still override the default with [`StackBar::set_attr`](StackBar::set_attr).
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.set_default_bar_attr(CharAttribute::with_fore_color(Color::Yellow));
    /// ```
    pub fn set_default_bar_attr(&mut self, attr: CharAttribute) {
        self.defaults.attr = Some(attr);
        self.repaint_surface();
    }
    /// Shows or hides the X axis and the rows reserved for its labels.
    ///
    /// The vertical grid is controlled separately by [`Self::set_xaxis_show_grid`].
    pub fn set_xaxis_visible(&mut self, visible: bool) {
        self.xaxis.visible = visible;
        self.repaint_surface();
    }
    /// Shows or hides the vertical grid lines and the numeric labels under them.
    pub fn set_xaxis_show_grid(&mut self, show_grid: bool) {
        self.xaxis.show_grid = show_grid;
        self.repaint_surface();
    }
    /// Sets the distance, in columns, between vertical grid lines and their labels.
    ///
    /// Values below 1 are treated as 1.
    pub fn set_xaxis_step(&mut self, step: u8) {
        self.xaxis.step = step.max(1);
        self.repaint_surface();
    }
    /// Sets how many characters are reserved for Y-axis labels.
    ///
    /// Values below 1 are treated as 1. This width is used only while a label mode other than
    /// [`YAxisLabelMode::None`] is set.
    pub fn set_yaxis_width(&mut self, width: u8) {
        self.yaxis.width = width.max(1);
        self.repaint_surface();
    }
    /// Sets how labels are drawn beside the stacks.
    ///
    /// * [`YAxisLabelMode::None`] draws no category axis.
    /// * [`YAxisLabelMode::Index`] labels each stack with `start + stack index`.
    /// * [`YAxisLabelMode::StackLabels`] uses each stack's own label and skips empty ones.
    /// * [`YAxisLabelMode::Custom`] copies the given spans. Spans are ordered by
    ///   start index, then by end index. A span that overlaps an earlier one is dropped.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut chart = HStackedBarChart::<i32>::new(layout!("d:f"), hstackedbarchart::Flags::None);
    /// chart.add_stacks([[1, 2], [3, 4], [5, 6], [7, 8]]);
    /// let spans = [BarSpan::new(0, 2, "H1"), BarSpan::new(2, 2, "H2")];
    /// chart.set_yaxis_label_mode(hstackedbarchart::YAxisLabelMode::Custom(&spans));
    /// ```
    pub fn set_yaxis_label_mode(&mut self, yaxis: YAxisLabelMode) {
        match yaxis {
            YAxisLabelMode::None => self.yaxis.label_format = YAxisLabelFormat::None,
            YAxisLabelMode::Index(start) => self.yaxis.label_format = YAxisLabelFormat::Index(start),
            YAxisLabelMode::StackLabels => self.yaxis.label_format = YAxisLabelFormat::StackLabels,
            YAxisLabelMode::Custom(spans) => {
                self.yaxis.label_format = YAxisLabelFormat::Custom;
                self.yaxis.spans.clear();
                self.yaxis.spans.extend(spans);
                self.yaxis.spans.sort_by(|a, b| a.start.cmp(&b.start).then(a.end.cmp(&b.end)));
                let spans = &mut self.yaxis.spans;
                let mut write = 0usize;
                for read in 0..spans.len() {
                    let overlaps = write > 0 && spans[read].start <= spans[write - 1].end;
                    if !overlaps {
                        if read != write {
                            spans.swap(read, write);
                        }
                        write += 1;
                    }
                }
                spans.truncate(write);
            }
        }
        self.repaint_surface();
    }
    #[inline(always)]
    #[cfg(test)]
    pub(super) fn xaxis_format(&self) -> &FormatNumber {
        if matches!(self.scale, StackBarScale::Percentage) {
            &self.percentage_format
        } else {
            &self.number_format
        }
    }
    fn refresh_thickness(&mut self) {
        let defaults = self.defaults;
        for entry in self.stacks.iter_mut() {
            entry.stack.update_actual_thickness(defaults.thickness, defaults.draw_mode);
        }
    }
    #[inline(always)]
    pub(super) fn plot_rows(&self) -> i32 {
        let height = self.size().height as i32;
        if self.xaxis.visible {
            (height - 2).max(0)
        } else {
            height
        }
    }
    #[inline(always)]
    pub(super) fn bottom_rows(&self) -> i32 {
        if self.xaxis.visible {
            2
        } else {
            0
        }
    }
    #[inline(always)]
    pub(super) fn y_label_margin(&self) -> i32 {
        if self.yaxis.label_format.is_none() {
            0
        } else {
            self.yaxis.width.max(1) as i32 + 2
        }
    }
    #[inline(always)]
    pub(super) fn visible_length(&self) -> u32 {
        self.size().width.saturating_sub(self.y_label_margin() as u32 + 1)
    }
    /// Returns the index of the selected stack.
    ///
    /// This is set both when the whole stack is selected and when one of its segments is selected.
    /// Returns `None` when nothing is selected.
    #[inline(always)]
    pub fn selected_stack(&self) -> Option<u32> {
        match self.selection {
            Selection::None => None,
            Selection::Stack(index) | Selection::Cell(index, _) => Some(index),
        }
    }
    /// Returns the index of the selected segment within its stack.
    ///
    /// Returns `None` when a whole stack is selected or when nothing is selected.
    #[inline(always)]
    pub fn selected_cell(&self) -> Option<u32> {
        match self.selection {
            Selection::Cell(_, index) => Some(index),
            Selection::None | Selection::Stack(_) => None,
        }
    }
    /// Selects the whole stack at `index` without raising a selection event.
    ///
    /// Does nothing when `index` is out of range.
    pub fn select_stack(&mut self, index: usize) {
        if index < self.stacks.len() {
            self.set_selection(Selection::Stack(index as u32));
        }
    }
    /// Selects segment `cell_index` of the stack at `stack_index` without raising a selection event.
    ///
    /// Does nothing when either index is out of range.
    pub fn select_cell(&mut self, stack_index: usize, cell_index: usize) {
        if let Some(entry) = self.stacks.get(stack_index) {
            if cell_index < entry.stack.count() {
                self.set_selection(Selection::Cell(stack_index as u32, cell_index as u32));
            }
        }
    }
    /// Clears the selection without raising a selection event.
    pub fn clear_selection(&mut self) {
        self.set_selection(Selection::None);
    }
    pub(super) fn set_selection(&mut self, selection: Selection) -> Option<EventType> {
        if self.selection == selection {
            return None;
        }
        self.selection = selection;
        match self.selection {
            Selection::None => Some(EventType::ClearSelection),
            Selection::Stack(index) => Some(EventType::StackSelected(index)),
            Selection::Cell(stack_index, cell_index) => Some(EventType::CellSelected { stack_index, cell_index }),
        }
    }
    pub(super) fn clamp_selection(&mut self) {
        self.selection = match self.selection {
            Selection::None => Selection::None,
            Selection::Stack(i) => {
                if (i as usize) < self.stacks.len() {
                    Selection::Stack(i)
                } else {
                    Selection::None
                }
            }
            Selection::Cell(i, j) => match self.stacks.get(i as usize) {
                None => Selection::None,
                Some(entry) if (j as usize) < entry.stack.count() => Selection::Cell(i, j),
                Some(_) => Selection::Stack(i),
            },
        };
    }
    fn zero_column(&self) -> i32 {
        self.y_label_margin() + self.xaxis.zero
    }
    fn stack_rows(&self, entry: &StackWithLayout<T>) -> (i32, i32) {
        let y = entry.pos - self.top_scroll;
        (y, y + entry.stack.actual_thickness().max(1) as i32 - 1)
    }
    pub(super) fn cell_rect(&self, stack_index: usize, cell_index: usize) -> Option<Rect> {
        let entry = self.stacks.get(stack_index)?;
        let zero_col = self.zero_column();
        let segment = entry.layout.get(cell_index)?;
        let x = zero_col + segment.offset as i32;
        let (left, right) = segment_cols(x, segment.len).unwrap_or((x, x));
        let (top, bottom) = self.stack_rows(entry);
        Some(Rect::new(left, top, right, bottom))
    }
    pub(super) fn stack_rect(&self, stack_index: usize) -> Option<Rect> {
        let entry = self.stacks.get(stack_index)?;
        let zero_col = self.zero_column();
        let (left, right) = entry
            .layout
            .iter()
            .filter_map(|segment| segment_cols(zero_col + segment.offset as i32, segment.len))
            .fold(None, |acc: Option<(i32, i32)>, (l, r)| {
                Some(acc.map_or((l, r), |(al, ar)| (al.min(l), ar.max(r))))
            })
            .unwrap_or((zero_col, zero_col));
        let (top, bottom) = self.stack_rows(entry);
        Some(Rect::new(left, top, right, bottom))
    }
    pub(super) fn selection_rect(&self) -> Option<Rect> {
        match self.selection {
            Selection::None => None,
            Selection::Stack(i) => self.stack_rect(i as usize),
            Selection::Cell(i, j) => self.cell_rect(i as usize, j as usize),
        }
    }
    fn format_value(format: &FormatNumber, value: f64) -> String {
        let mut buffer = [0u8; 64];
        format.write_float(value, &mut buffer).unwrap_or("").to_string()
    }
    pub(super) fn tooltip_for(&self, stack_index: usize, cell_index: usize) -> Option<String> {
        let entry = self.stacks.get(stack_index)?;
        let bar = entry.stack.get(cell_index)?;
        let mut text = String::new();
        if !entry.stack.label().is_empty() {
            text.push_str(entry.stack.label());
            text.push('\n');
        }
        text.push_str("Stack: ");
        text.push_str(&Self::format_value(&self.number_format, entry.positive_sum + entry.negative_sum));
        text.push('\n');
        if !bar.label().is_empty() {
            text.push_str(bar.label());
            text.push('\n');
        }
        let value = bar.value().to_f64();
        text.push_str("Value: ");
        text.push_str(&Self::format_value(&self.number_format, value));
        if matches!(self.scale, StackBarScale::Percentage) {
            let total = entry.abs_total();
            if total > 0.0 {
                text.push_str(" (");
                text.push_str(&Self::format_value(&self.percentage_format, value.abs() / total * 100.0));
                text.push(')');
            }
        }
        Some(text)
    }
    pub(super) fn clear_hovered(&mut self) {
        if self.hovered.take().is_some() {
            self.hide_tooltip();
        }
    }
    pub(super) fn update_hovered(&mut self, x: i32, y: i32) -> bool {
        let hit = self.cell_index_at(x, y).map(|(stack, cell)| (stack as u32, cell as u32));
        if hit == self.hovered {
            return false;
        }
        match hit {
            Some((stack, cell)) => {
                self.hovered = hit;
                if let (Some(text), Some(rect)) = (
                    self.tooltip_for(stack as usize, cell as usize),
                    self.cell_rect(stack as usize, cell as usize),
                ) {
                    self.tooltip_text = text;
                    self.show_tooltip_on_rect(&self.tooltip_text, &rect);
                }
            }
            None => self.clear_hovered(),
        }
        true
    }
    pub(super) fn paint_selection(&self, surface: &mut Surface, theme: &Theme) {
        let Some(rect) = self.selection_rect() else {
            return;
        };
        let margin = self.y_label_margin();
        let left = if margin > 0 { margin - 1 } else { 0 };
        let right = self.size().width.saturating_sub(1) as i32;
        let bottom = (self.size().height as i32 - if self.xaxis.visible { 2 } else { 1 }).max(0);
        surface.set_relative_clip(left, 0, right, bottom);
        let mut border = rect;
        border.inflate_width(1, 1, 1, 1);
        surface.draw_rect(border, LineType::Single, theme.chart.selection_border);
        if self.flags.contains(Flags::DimBarsOnSelection) {
            let attr = theme.chart.inactive;
            surface.transform_rect(Rect::new(left, 0, right, bottom), |ch, p| {
                if border.contains(p) {
                    None
                } else {
                    Some(Character::with_attributes(ch.code, attr))
                }
            });
        }
    }
    pub(super) fn stack_index_at(&self, x: i32, y: i32) -> Option<usize> {
        let left_margin = self.y_label_margin();
        if x < left_margin || x >= self.size().width as i32 || y < 0 || y >= self.plot_rows() {
            return None;
        }
        let content_y = y + self.top_scroll;
        let index = self.stacks.partition_point(|s| s.pos <= content_y).checked_sub(1)?;
        let entry = &self.stacks[index];
        if content_y >= entry.pos + entry.stack.actual_thickness() as i32 {
            return None;
        }
        Some(index)
    }
    pub(super) fn cell_index_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let stack_index = self.stack_index_at(x, y)?;
        let zero_col = self.zero_column();
        let entry = &self.stacks[stack_index];
        entry.layout.iter().enumerate().find_map(|(bar_index, segment)| {
            let (left, right) = segment_cols(zero_col + segment.offset as i32, segment.len)?;
            ((left..=right).contains(&x)).then_some((stack_index, bar_index))
        })
    }
    fn raise_selection_event(&self, event_type: EventType) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::HStackedBarChart(EventData {
                type_id: TypeId::of::<T>(),
                event_type,
            }),
        });
    }
    fn change_selection(&mut self, selection: Selection) {
        let Some(event_type) = self.set_selection(selection) else {
            return;
        };
        self.raise_selection_event(event_type);
        if let Selection::Stack(index) | Selection::Cell(index, _) = selection {
            self.ensure_visible(index as usize);
        }
    }
    pub(super) fn move_stack_selection(&mut self, delta: i32) {
        let count = self.stacks.len();
        if count == 0 {
            return;
        }
        let target = match self.selection {
            Selection::None => 0,
            Selection::Stack(index) | Selection::Cell(index, _) => (index as i64 + delta as i64).clamp(0, count as i64 - 1) as u32,
        };
        self.change_selection(Selection::Stack(target));
    }
    fn first_cell_of(&self, stack_index: usize) -> Option<usize> {
        let entry = self.stacks.get(stack_index)?;
        let first = entry.layout.iter().position(|segment| segment.len != 0);
        first.or(if entry.stack.count() > 0 { Some(0) } else { None })
    }
    fn cell_order_key(&self, stack_index: usize, cell_index: usize) -> Option<(i32, usize)> {
        Some((self.cell_rect(stack_index, cell_index)?.left(), cell_index))
    }
    pub(super) fn move_cell_selection(&mut self, left: bool) {
        let (stack_index, current) = match self.selection {
            Selection::None if self.stacks.is_empty() => return,
            Selection::None => (0, None),
            Selection::Stack(index) => (index as usize, None),
            Selection::Cell(index, cell) => (index as usize, Some(cell as usize)),
        };
        let Some(current) = current else {
            match self.first_cell_of(stack_index) {
                Some(cell) => self.change_selection(Selection::Cell(stack_index as u32, cell as u32)),
                None => self.change_selection(Selection::Stack(stack_index as u32)),
            }
            return;
        };
        let Some(current_key) = self.cell_order_key(stack_index, current) else {
            return;
        };
        let Some(entry) = self.stacks.get(stack_index) else {
            return;
        };
        let keys = entry
            .layout
            .iter()
            .enumerate()
            .filter(|(_, segment)| segment.len != 0)
            .filter_map(|(cell, _)| self.cell_order_key(stack_index, cell));
        let target = if left {
            keys.filter(|key| *key < current_key).max()
        } else {
            keys.filter(|key| *key > current_key).min()
        };
        if let Some((_, cell)) = target {
            self.change_selection(Selection::Cell(stack_index as u32, cell as u32));
        }
    }
    pub(super) fn max_top_scroll(&self) -> i32 {
        let content_height = self.stacks_height as i32 + self.bottom_rows() + 1;
        (content_height - self.size().height as i32).max(0)
    }
    pub(super) fn update_first_visible_stack(&mut self) {
        let top_scroll = self.top_scroll;
        self.first_visible_stack = (self.stacks.partition_point(|s| s.pos < top_scroll) as u32).saturating_sub(1);
    }
    pub(super) fn sync_scrollbars(&mut self) {
        let content_height = self.stacks_height as u64 + self.bottom_rows() as u64 + 1;
        let width = self.size().width as u64;
        self.scrollbars.resize(width, content_height, &self.base);
        self.scrollbars.set_indexes(0, self.top_scroll as u64);
    }
    pub(super) fn update_scroll_state(&mut self) {
        let max_scroll = self.max_top_scroll();
        let upper_bound = if max_scroll > 0 {
            max_scroll.max(self.stacks.last().map_or(0, |s| s.pos))
        } else {
            0
        };
        self.top_scroll = self.top_scroll.clamp(0, upper_bound);
        self.update_first_visible_stack();
        if self.keep_scroll_anchor {
            self.keep_scroll_anchor = false;
        } else {
            self.scroll_anchor = self.first_visible_stack;
        }
        self.sync_scrollbars();
    }
    pub(super) fn after_vertical_scroll(&mut self) {
        self.clear_hovered();
        self.repaint_surface();
    }
    pub(super) fn scroll_by_rows(&mut self, delta: i32) {
        if (delta < 0 && self.top_scroll > 0) || (delta > 0 && self.top_scroll < self.max_top_scroll()) {
            self.top_scroll += delta;
            self.after_vertical_scroll();
        }
    }
    pub(super) fn scroll_to_next_stack(&mut self) {
        self.clear_hovered();
        let next = self.scroll_anchor as usize + 1;
        if let Some(entry) = self.stacks.get(next) {
            self.scroll_anchor = next as u32;
            self.keep_scroll_anchor = true;
            self.top_scroll = entry.pos;
            self.repaint_surface();
        }
    }
    pub(super) fn scroll_to_previous_stack(&mut self) {
        self.clear_hovered();
        if self.scroll_anchor > 0 {
            self.scroll_anchor -= 1;
            self.keep_scroll_anchor = true;
            self.top_scroll = self.stacks[self.scroll_anchor as usize].pos;
            self.repaint_surface();
        }
    }
    pub(super) fn update_scroll_pos_from_scrollbars(&mut self) {
        self.top_scroll = self.scrollbars.vertical_index() as i32;
        self.update_first_visible_stack();
        self.repaint_surface();
    }
    fn repaint_surface(&mut self) {
        self.update_layout();
        self.update_scroll_state();
        let length = self.visible_length();
        self.update_plot_layout(length);
        let theme = self.theme();
        let background = theme.chart.background;
        let grid_attr = theme.chart.grid;
        let axis_attr = theme.chart.axis;
        let label_attr = theme.chart.label;
        let bar_colors = theme.chart.bar;
        self.surface.reset_clip();
        self.surface.clear(Character::with_attributes(' ', background));
        self.paint_value_axis(axis_attr, grid_attr, label_attr);
        self.paint_category_axis(axis_attr, label_attr);
        self.paint_stacks(&bar_colors);
    }
    pub(super) fn paint_stacks(&mut self, bar_colors: &[CharAttribute]) {
        let plot_rows = self.plot_rows();
        if plot_rows <= 0 || self.stacks.is_empty() {
            return;
        }
        let left_margin = self.y_label_margin();
        let width = self.size().width as i32;
        let zero_col = self.zero_column();
        let defaults = self.defaults;
        self.surface.set_relative_clip(left_margin, 0, width - 1, plot_rows - 1);
        let mut index = self.first_visible_stack as usize;
        while index < self.stacks.len() {
            let entry = &self.stacks[index];
            let y = entry.pos - self.top_scroll;
            if y >= plot_rows {
                break;
            }
            let thickness = entry.stack.actual_thickness();
            for (bar_index, (bar, segment)) in entry.stack.bars.iter().zip(entry.layout.iter()).enumerate() {
                if segment.len == 0 {
                    continue;
                }
                let theme_attr = if bar_colors.is_empty() {
                    CharAttribute::default()
                } else {
                    bar_colors[bar_index % bar_colors.len()]
                };
                let attr = resolve_attr(bar.attr(), defaults.attr, theme_attr);
                let mode = bar.draw_mode().unwrap_or(defaults.draw_mode);
                paint_segment_horizontal(&mut self.surface, zero_col + segment.offset as i32, y, thickness, segment.len, mode, attr);
            }
            index += 1;
        }
        self.surface.reset_clip();
    }
    fn paint_value_axis(&mut self, axis_attr: CharAttribute, grid_attr: CharAttribute, label_attr: CharAttribute) {
        let left = self.y_label_margin();
        let right = self.size().width as i32 - 1;
        let plot_rows = self.plot_rows();
        if right < left {
            return;
        }
        if self.xaxis.show_grid && self.xaxis.step > 0 && plot_rows > 0 {
            let ch = Character::with_attributes('┊', grid_attr);
            let format = if matches!(self.scale, StackBarScale::Percentage) {
                self.percentage_format
            } else {
                self.number_format
            };
            let mut buffer: [u8; 32] = [0u8; 32];
            let bottom = plot_rows - 1;
            let label_y = plot_rows + 1;
            let label_width = self.xaxis.step as i32;
            let mut x = left;
            let mut value = self.xaxis.left_value;
            while x <= right {
                self.surface.fill_vertical_line(x, 0, bottom, ch);
                if self.xaxis.visible {
                    if let Some(text) = format.write_float(value, &mut buffer) {
                        Self::write_axis_value(&mut self.surface, x, label_y, label_width, text, label_attr);
                    }
                }
                x += self.xaxis.step as i32;
                value += self.xaxis.left_step;
            }
            if self.flags.contains(Flags::ShowZeroLineOnXAxis) && self.xaxis.left_step != 0.0 {
                let x_zero = left + self.xaxis.zero;
                if (left..=right).contains(&x_zero) {
                    self.surface.draw_vertical_line(x_zero, 0, bottom, LineType::Single, grid_attr);
                    if self.xaxis.visible {
                        if let Some(text) = format.write_float(0f64, &mut buffer) {
                            Self::write_axis_value(&mut self.surface, x_zero, label_y, label_width, text, label_attr);
                        }
                    }
                }
            }
        }
        if self.xaxis.visible && self.size().height >= 2 {
            let axis_x = if left > 0 { left - 1 } else { 0 };
            self.surface.draw_horizontal_line(axis_x, plot_rows, right, LineType::Single, axis_attr);
        }
    }
    fn write_axis_value(surface: &mut Surface, tick_x: i32, y: i32, label_width: i32, text: &str, attr: CharAttribute) {
        let mut end = text.len();
        let mut count = 0i32;
        for (byte_idx, _) in text.char_indices() {
            if count == label_width {
                end = byte_idx;
                break;
            }
            count += 1;
        }
        surface.write_ascii(tick_x - count / 2, y, &text.as_bytes()[..end], attr, false);
    }
    fn paint_category_axis(&mut self, axis_attr: CharAttribute, label_attr: CharAttribute) {
        let margin = self.y_label_margin();
        let plot_rows = self.plot_rows();
        if margin > 0 {
            let x = margin - 1;
            if plot_rows > 0 {
                self.surface.draw_vertical_line(x, 0, plot_rows - 1, LineType::Single, axis_attr);
            }
            if self.xaxis.visible && self.size().height >= 2 {
                self.surface.write_char(
                    x,
                    plot_rows,
                    Character::with_attributes(SpecialChar::BoxBottomLeftCornerSingleLine, axis_attr),
                );
            }
        }
        match self.yaxis.label_format {
            YAxisLabelFormat::None => (),
            YAxisLabelFormat::Index(start) => self.paint_index_labels(start, label_attr),
            YAxisLabelFormat::StackLabels => self.paint_stack_labels(label_attr),
            YAxisLabelFormat::Custom => self.paint_span_labels(label_attr),
        }
    }
    fn stack_label_row(&self, index: usize) -> i32 {
        let entry = &self.stacks[index];
        entry.pos - self.top_scroll + (entry.stack.actual_thickness() as i32 - 1) / 2
    }
    fn paint_index_labels(&mut self, start: i32, attr: CharAttribute) {
        let mut temp: [u8; 16] = [0u8; 16];
        let len = self.stacks.len();
        let mut idx = self.first_visible_stack as usize;
        let mut index = start as i64 + self.first_visible_stack as i64;
        let plot_rows = self.plot_rows();
        let margin = self.y_label_margin();
        while idx < len {
            let y = self.stack_label_row(idx);
            if y >= plot_rows {
                break;
            }
            if let Some(text) = INT_FORMAT.write_number(index, &mut temp) {
                Self::write_category_label(&mut self.surface, margin, plot_rows, y, text, attr);
            }
            idx += 1;
            index += 1;
        }
    }
    fn paint_stack_labels(&mut self, attr: CharAttribute) {
        let len = self.stacks.len();
        let mut idx = self.first_visible_stack as usize;
        let plot_rows = self.plot_rows();
        let margin = self.y_label_margin();
        while idx < len {
            let y = self.stack_label_row(idx);
            if y >= plot_rows {
                break;
            }
            let label = self.stacks[idx].stack.label();
            if !label.is_empty() {
                Self::write_category_label(&mut self.surface, margin, plot_rows, y, label, attr);
            }
            idx += 1;
        }
    }
    fn paint_span_labels(&mut self, attr: CharAttribute) {
        let len = self.stacks.len();
        if len == 0 {
            return;
        }
        let plot_rows = self.plot_rows();
        let margin = self.y_label_margin();
        let count = self.yaxis.spans.len();
        for i in 0..count {
            let span = self.yaxis.spans[i];
            let start = span.start as usize;
            if start >= len {
                break;
            }
            let top = self.stacks[start].pos - self.top_scroll;
            if top >= plot_rows {
                break;
            }
            let end = (span.end as usize).min(len - 1);
            let bottom = self.stacks[end].pos - self.top_scroll + self.stacks[end].stack.actual_thickness() as i32 - 1;
            if bottom < 0 {
                continue;
            }
            Self::write_category_label(&mut self.surface, margin, plot_rows, (top + bottom) / 2, span.label.as_str(), attr);
        }
    }
    fn write_category_label(surface: &mut Surface, margin: i32, plot_rows: i32, y: i32, label: &str, attr: CharAttribute) {
        if y < 0 || y >= plot_rows || margin <= 1 || label.is_empty() {
            return;
        }
        let max_chars = (margin - 1) as usize;
        let mut end = label.len();
        let mut count = 0usize;
        let mut truncated = false;
        for (byte_idx, _) in label.char_indices() {
            if count == max_chars {
                end = byte_idx;
                truncated = true;
                break;
            }
            count += 1;
        }
        if count == 0 {
            return;
        }
        let x = margin - 1 - count as i32;
        surface.write_string(x, y, &label[..end], attr, false);
        if truncated {
            surface.write_char(margin - 2, y, Character::with_attributes(SpecialChar::ThreePointsHorizontal, attr));
        }
    }
    fn update_layout(&mut self) {
        self.update_stack_sums();
        self.update_rows_layout();
    }
    pub(super) fn compute_range(&self) -> (f64, f64) {
        match &self.scale {
            StackBarScale::FromZero => self.range_from_zero(0.0, 0.0),
            StackBarScale::FromZeroMinRange { min, max } => {
                let min = (*min).to_f64();
                let max = (*max).to_f64();
                self.range_from_zero(if min.is_finite() { min } else { 0.0 }, if max.is_finite() { max } else { 0.0 })
            }
            StackBarScale::FitData => self.range_fit_data(),
            StackBarScale::Fixed { min, max } => {
                let min = (*min).to_f64();
                let max = (*max).to_f64();
                if min.is_finite() && max.is_finite() {
                    (min, max)
                } else {
                    (0.0, 0.0)
                }
            }
            StackBarScale::Percentage => self.range_percentage(),
        }
    }
    fn range_from_zero(&self, min: f64, max: f64) -> (f64, f64) {
        let mut lo = min.min(0.0);
        let mut hi = max.max(0.0);
        for entry in self.stacks.iter() {
            lo = lo.min(entry.negative_sum);
            hi = hi.max(entry.positive_sum);
        }
        (lo, hi)
    }
    fn range_fit_data(&self) -> (f64, f64) {
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        let mut found = false;
        for entry in self.stacks.iter() {
            if entry.has_positive() {
                lo = lo.min(entry.positive_sum);
                hi = hi.max(entry.positive_sum);
                found = true;
            }
            if entry.has_negative() {
                lo = lo.min(entry.negative_sum);
                hi = hi.max(entry.negative_sum);
                found = true;
            }
        }
        if found {
            (lo, hi)
        } else {
            (0.0, 0.0)
        }
    }
    fn range_percentage(&self) -> (f64, f64) {
        let mut up = 0.0f64;
        let mut down = 0.0f64;
        for entry in self.stacks.iter() {
            let total = entry.abs_total();
            if total > 0.0 {
                up = up.max(entry.positive_sum / total * 100.0);
                down = down.max(-entry.negative_sum / total * 100.0);
            }
        }
        (-down, up)
    }
    pub(super) fn value_mapping(&self, length: u32) -> ValueMapping {
        let (lo, hi) = self.compute_range();
        ValueMapping::new(lo, hi, length)
    }
    pub(super) fn update_plot_layout(&mut self, length: u32) {
        let mapping = self.value_mapping(length);
        self.apply_xaxis(&mapping);
        self.apply_segments(&mapping);
    }
    fn apply_segments(&mut self, mapping: &ValueMapping) {
        let percentage = matches!(self.scale, StackBarScale::Percentage);
        for entry in self.stacks.iter_mut() {
            entry.update_segments(mapping, percentage);
        }
    }
    fn apply_xaxis(&mut self, mapping: &ValueMapping) {
        self.xaxis.zero = mapping.zero() as i32;
        self.xaxis.left_value = mapping.bottom_value();
        self.xaxis.left_step = mapping.value_per_cell() * self.xaxis.step as f64;
    }
    pub(super) fn update_stack_sums(&mut self) {
        for entry in self.stacks.iter_mut() {
            entry.update_sums();
        }
    }
    pub(super) fn update_rows_layout(&mut self) {
        if self.stacks.is_empty() {
            self.stacks_height = 0;
            return;
        }
        let default_spacing = self.defaults.spacing;
        let mut y: i32 = 0;
        for entry in self.stacks.iter_mut() {
            y += entry.stack.actual_spacing(default_spacing) as i32;
            entry.pos = y;
            y += entry.stack.actual_thickness() as i32;
        }
        self.stacks_height = y as u32 + self.stacks[0].stack.actual_spacing(default_spacing) as u32;
    }
    fn new_entry(&self, mut stack: BarsStack<T>) -> StackWithLayout<T> {
        stack.update_actual_thickness(self.defaults.thickness, self.defaults.draw_mode);
        StackWithLayout::new(stack)
    }
}

impl<T> OnPaint for HStackedBarChart<T>
where
    T: Number + 'static,
{
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        if self.has_focus() && self.flags.contains(Flags::ScrollBars) {
            self.scrollbars.paint(surface, theme, self);
            surface.reduce_clip_by(0, 0, 1, 0);
        }
        if !self.is_enabled() {
            let attr = theme.chart.inactive;
            surface.draw_surface_with_transform(0, 0, &self.surface, |ch, _| Some(Character::with_attributes(ch.code, attr)));
        } else {
            surface.draw_surface(0, 0, &self.surface);
            self.paint_selection(surface, theme);
        }
    }
}

impl<T> OnResize for HStackedBarChart<T>
where
    T: Number + 'static,
{
    fn on_resize(&mut self, _: Size, new_size: Size) {
        self.surface.resize(new_size);
        self.repaint_surface();
    }
}

impl<T> OnKeyPressed for HStackedBarChart<T>
where
    T: Number + 'static,
{
    fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
        match key.value() {
            key!("Up") => {
                self.move_stack_selection(-1);
                EventProcessStatus::Processed
            }
            key!("Down") => {
                self.move_stack_selection(1);
                EventProcessStatus::Processed
            }
            key!("Left") => {
                self.move_cell_selection(true);
                EventProcessStatus::Processed
            }
            key!("Right") => {
                self.move_cell_selection(false);
                EventProcessStatus::Processed
            }
            key!("Home") => {
                self.top_scroll = 0;
                self.after_vertical_scroll();
                EventProcessStatus::Processed
            }
            key!("End") => {
                self.top_scroll = self.max_top_scroll();
                self.after_vertical_scroll();
                EventProcessStatus::Processed
            }
            key!("Ctrl+Up") => {
                self.scroll_to_previous_stack();
                EventProcessStatus::Processed
            }
            key!("Ctrl+Down") => {
                self.scroll_to_next_stack();
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl<T> OnMouseEvent for HStackedBarChart<T>
where
    T: Number + 'static,
{
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if self.scrollbars.process_mouse_event(event) {
            self.clear_hovered();
            self.update_scroll_pos_from_scrollbars();
            return EventProcessStatus::Processed;
        }
        match event {
            MouseEvent::Enter | MouseEvent::Leave => {
                self.clear_hovered();
                EventProcessStatus::Processed
            }
            MouseEvent::Over(pos) => {
                if self.update_hovered(pos.x, pos.y) {
                    EventProcessStatus::Processed
                } else {
                    EventProcessStatus::Ignored
                }
            }
            MouseEvent::Pressed(data) if data.button == MouseButton::Left => {
                let selection = match self.cell_index_at(data.x, data.y) {
                    Some((stack, bar)) => Selection::Cell(stack as u32, bar as u32),
                    None => Selection::None,
                };
                self.clear_hovered();
                self.change_selection(selection);
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(direction) => {
                match direction {
                    MouseWheelDirection::Left | MouseWheelDirection::Up => self.scroll_by_rows(-1),
                    MouseWheelDirection::Right | MouseWheelDirection::Down => self.scroll_by_rows(1),
                }
                EventProcessStatus::Processed
            }
            MouseEvent::DoubleClick(data) if data.button == MouseButton::Left => {
                let Some(stack) = self.stack_index_at(data.x, data.y) else {
                    return EventProcessStatus::Ignored;
                };
                self.clear_hovered();
                self.change_selection(Selection::Stack(stack as u32));
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}
