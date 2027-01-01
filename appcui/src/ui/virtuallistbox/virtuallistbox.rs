use super::events::{EventData, VirtualListBoxEventTypes};
use super::string_data::{self, StringData, CONTROL_CHAR_MARKER, NEW_LINE_MARKER};
use super::Flags;
use crate::ui::components::{ListItemStatus, ListScrollBars, VirtualListComponent};
use crate::utils::{CheckBits, IsWideChar};
use appcui_proc_macro::*;

const DEFAULT_CACHE_SIZE: usize = 256;
const DEFAULT_MAX_ITEM_HEIGHT: u8 = 32;
const DEFAULT_LOADING_TEXT: &str = "Loading ...";
const DEFAULT_ERROR_TEXT: &str = "<error>";

/// A list box that does not own its items, for very large lists.
///
/// The list only knows the number of items ([`count`](Self::count)). When items become visible it
/// raises `on_items_requested` (see [`VirtualListBoxEvents`](super::events::VirtualListBoxEvents))
/// with the range it needs, and the application answers with [`update_item`](Self::update_item) or
/// [`update_item_with`](Self::update_item_with), right away or later (for example from a background task).
/// Items that were not provided yet are shown with the [loading text](Self::set_loading_text).
///
/// Items can have several lines (`MultiLine`, `WordWrap`), a color and an icon. Check boxes
/// (`CheckBoxes`) are kept by the list itself, for every item.
///
/// See the [module documentation](super) for a complete example.
#[CustomControl(overwrite = OnPaint+OnKeyPressed+OnMouseEvent+OnResize, internal = true)]
pub struct VirtualListBox {
    flags: Flags,
    comp: VirtualListComponent<StringData>,
    scrollbars: ListScrollBars,
    left_view: u32,
    max_item_height: u8,
    wrap_width: u32,
    checks: CheckBits,
    empty_message: String,
    loading_text: Option<String>,
    error_text: Option<String>,
}

impl VirtualListBox {
    /// Creates a new virtual list box with `count` items, the specified layout and flags.
    /// The flags can be a combination of the following values:
    /// - `Flags::ScrollBars` - adds scroll bars (visible when the list has the focus)
    /// - `Flags::CheckBoxes` - adds a check box in front of every item
    /// - `Flags::HighlightSelectedItemWhenInactive` - highlights the current item even when the list is not focused
    /// - `Flags::MultiLine` - new line characters split an item into several lines
    /// - `Flags::WordWrap` - long lines are wrapped to the width of the list
    /// - `Flags::SmallIcons` / `Flags::LargeIcons` - a one / two character icon in front of every item
    /// - `Flags::AutoScroll` - the last item is the current one (at start and when the count grows)
    ///
    /// # Example
    /// ```rust,no_run
    /// use appcui::prelude::*;
    ///
    /// let list = VirtualListBox::new(1_000_000,
    ///                                layout!("d:f"),
    ///                                virtuallistbox::Flags::ScrollBars | virtuallistbox::Flags::CheckBoxes);
    /// ```
    pub fn new(count: usize, layout: Layout, flags: Flags) -> Self {
        let mut status_flags = StatusFlags::Enabled | StatusFlags::Visible | StatusFlags::AcceptInput;
        if flags.contains(Flags::ScrollBars) {
            status_flags |= StatusFlags::IncreaseBottomMarginOnFocus;
            status_flags |= StatusFlags::IncreaseRightMarginOnFocus;
        }
        let mut comp = VirtualListComponent::new(count, DEFAULT_CACHE_SIZE);
        if flags.contains(Flags::AutoScroll) && count > 0 {
            comp.set_current_item(count - 1);
        }
        let mut checks = CheckBits::default();
        checks.set_total(count);
        Self {
            base: ControlBase::with_status_flags(layout, status_flags),
            flags,
            comp,
            scrollbars: ListScrollBars::new(flags.contains(Flags::ScrollBars), false),
            left_view: 0,
            max_item_height: DEFAULT_MAX_ITEM_HEIGHT,
            wrap_width: 0,
            checks,
            empty_message: String::new(),
            loading_text: None,
            error_text: None,
        }
    }

    /// Returns the flags the list was created with
    #[inline(always)]
    pub fn flags(&self) -> Flags {
        self.flags
    }

    /// Returns the number of items
    #[inline(always)]
    pub fn count(&self) -> usize {
        self.comp.count()
    }

    /// Changes the number of items. New items that become visible are requested with
    /// `on_items_requested`. New items start unchecked, or checked after a `check_all`
    /// (or `Ctrl+A`) that was not followed by an uncheck-all; removed items lose their check state.
    /// With the `AutoScroll` flag, the last item becomes the current item when the count grows.
    pub fn set_count(&mut self, count: usize) {
        let old_count = self.comp.count();
        self.comp.set_count(count);
        self.checks.set_total(count);
        if self.flags.contains(Flags::AutoScroll) && count > old_count {
            self.comp.set_current_item(count - 1);
        }
        self.sync_view();
    }

    /// Returns the index of the current item (0 if the list is empty)
    #[inline(always)]
    pub fn current_item(&self) -> usize {
        self.comp.current_item
    }

    /// Makes `index` the current item (clamped to the last item) and scrolls it into view.
    /// It does not raise `on_current_item_changed`.
    pub fn set_current_item(&mut self, index: usize) {
        self.comp.set_current_item(index);
        self.sync_view();
    }

    /// Returns the message shown when the list has no items
    #[inline(always)]
    pub fn empty_message(&self) -> &str {
        &self.empty_message
    }

    /// Sets the message shown (centered, word wrapped) when the list has no items
    pub fn set_empty_message(&mut self, message: &str) {
        self.empty_message.clear();
        self.empty_message.push_str(message);
    }

    /// Returns the text shown for items that were requested but not provided yet (default: `Loading ...`)
    #[inline(always)]
    pub fn loading_text(&self) -> &str {
        self.loading_text.as_deref().unwrap_or(DEFAULT_LOADING_TEXT)
    }

    /// Sets the text shown for items that were requested but not provided yet
    pub fn set_loading_text(&mut self, text: &str) {
        Self::set_optional_text(&mut self.loading_text, text);
    }

    /// Returns the text shown for items marked with [`set_item_error`](Self::set_item_error) (default: `<error>`)
    #[inline(always)]
    pub fn error_text(&self) -> &str {
        self.error_text.as_deref().unwrap_or(DEFAULT_ERROR_TEXT)
    }

    /// Sets the text shown for items marked with [`set_item_error`](Self::set_item_error)
    pub fn set_error_text(&mut self, text: &str) {
        Self::set_optional_text(&mut self.error_text, text);
    }

    // the string is only allocated the first time a text is set (and reused afterwards)
    fn set_optional_text(field: &mut Option<String>, text: &str) {
        match field {
            Some(s) => {
                s.clear();
                s.push_str(text);
            }
            None => *field = Some(String::from(text)),
        }
    }

    /// Returns the maximum number of lines an item can have (default: 32)
    #[inline(always)]
    pub fn max_item_height(&self) -> u8 {
        self.max_item_height
    }

    /// Sets the maximum number of lines an item can have (at least 1). Longer items are cut, and
    /// their last line ends with `…`. Only used with the `MultiLine` or `WordWrap` flags.
    pub fn set_max_item_height(&mut self, height: u8) {
        self.max_item_height = height.max(1);
        self.remeasure_items();
    }

    /// Sets the text of the item `index`, usually as an answer to `on_items_requested`.
    /// The call is ignored if the item is not kept by the list any more (it was scrolled far away);
    /// it will be requested again when it becomes visible.
    /// Texts longer than 64 KB are cut. Tabs take 4 columns and other control characters are shown as `·`.
    pub fn update_item(&mut self, index: usize, value: &str) {
        self.update_item_with(index, value, None, ['\0'; 2]);
    }

    /// Same as [`update_item`](Self::update_item), with a color and an icon.
    /// `attr` replaces the normal text color of the item (used only while the list has the focus, like `ListView`).
    /// `icon` is shown when the `SmallIcons` (only `icon[0]`) or `LargeIcons` (both characters, or one wide
    /// character such as an emoji) flags are set; use `'\0'` for no icon.
    pub fn update_item_with(&mut self, index: usize, value: &str, attr: Option<CharAttribute>, icon: [char; 2]) {
        let multi_line = self.is_multi_line();
        let wrap_width = self.wrap_width;
        let max_lines = self.max_item_height;
        let Some(data) = self.comp.cache.data_mut(index) else {
            return;
        };
        let (height, width) = data.set(value, attr, icon, multi_line, wrap_width, max_lines);
        let keep_current_visible = self.comp.is_item_visible(self.comp.current_item);
        self.comp.cache.set_available(index, height, width);
        if keep_current_visible {
            self.comp.ensure_current_visible();
        } else {
            self.comp.refresh();
        }
        self.sync_view();
    }
    /// Returns `true` if the list still waits for the item `index` (it was requested and is still kept).
    /// A slow data source can use it to skip items the user has scrolled away from.
    #[inline(always)]
    pub fn is_item_requested(&self, index: usize) -> bool {
        self.comp.cache.is_needed(index)
    }

    /// Marks the item `index` as failed; it is shown with the [error text](Self::set_error_text).
    pub fn set_item_error(&mut self, index: usize) {
        self.comp.cache.set_error(index);
        self.comp.refresh();
        self.sync_view();
    }

    /// Requests the items from `start..end` again (for example after the data changed).
    /// Only the items the list keeps are affected; they are shown with the loading text until they are
    /// provided again. Check boxes are not changed.
    pub fn invalidate_items(&mut self, start: usize, end: usize) {
        self.comp.cache.invalidate_range(start..end);
        self.sync_view();
    }

    /// Requests all the items the list keeps again. Check boxes, the count and the current item are not changed.
    pub fn invalidate_all(&mut self) {
        self.comp.cache.invalidate_all();
        self.sync_view();
    }

    /// Returns `true` if the item `index` is checked
    #[inline(always)]
    pub fn is_checked(&self, index: usize) -> bool {
        self.checks.is_checked(index)
    }

    /// Checks or unchecks the item `index` (no event is raised). Indexes outside the list are ignored.
    pub fn set_checked(&mut self, index: usize, checked: bool) {
        self.checks.set(index, checked);
    }

    /// Checks all the items (no event is raised)
    pub fn check_all(&mut self) {
        self.checks.set_all(true);
    }

    /// Unchecks all the items (no event is raised)
    pub fn uncheck_all(&mut self) {
        self.checks.set_all(false);
    }

    /// Returns the number of checked items
    #[inline(always)]
    pub fn count_checked(&self) -> usize {
        self.checks.count()
    }

    /// Returns the indexes of the checked items, in ascending order
    pub fn checked_items(&self) -> impl Iterator<Item = usize> + '_ {
        self.checks.iter()
    }

    fn toggle_check_all(&mut self) {
        let checked = self.checks.count() < self.comp.count();
        self.checks.set_all(checked);
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::VirtualListBox(EventData {
                event_type: VirtualListBoxEventTypes::AllItemsChecked,
                index: 0,
                end: 0,
                checked,
            }),
        });
    }

    fn toggle_check(&mut self, index: usize) {
        let checked = !self.checks.is_checked(index);
        if self.checks.set(index, checked) {
            self.raise_event(ControlEvent {
                emitter: self.handle,
                receiver: self.event_processor,
                data: ControlEventData::VirtualListBox(EventData {
                    event_type: VirtualListBoxEventTypes::ItemChecked,
                    index,
                    end: 0,
                    checked,
                }),
            });
        }
    }

    fn raise_item_action(&self, index: usize) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::VirtualListBox(EventData {
                event_type: VirtualListBoxEventTypes::ItemAction,
                index,
                end: 0,
                checked: false,
            }),
        });
    }

    #[inline(always)]
    fn checkbox_width(&self) -> i32 {
        if self.flags.contains(Flags::CheckBoxes) {
            2
        } else {
            0
        }
    }

    #[inline(always)]
    fn icon_width(&self) -> i32 {
        if self.flags.contains(Flags::LargeIcons) {
            3
        } else if self.flags.contains(Flags::SmallIcons) {
            2
        } else {
            0
        }
    }

    // the columns (check box + icon) in front of the text; they are not scrolled horizontally
    #[inline(always)]
    fn prefix_width(&self) -> i32 {
        self.checkbox_width() + self.icon_width()
    }

    #[inline(always)]
    fn is_multi_line(&self) -> bool {
        self.flags.contains(Flags::MultiLine)
    }

    #[inline(always)]
    fn text_width(&self) -> u32 {
        let extra = if self.flags.contains(Flags::ScrollBars) { 1 } else { 0 };
        self.size().width.saturating_sub(extra + self.prefix_width() as u32).max(1)
    }

    fn remeasure_items(&mut self) {
        let multi_line = self.is_multi_line();
        let wrap_width = self.wrap_width;
        let max_lines = self.max_item_height;
        self.comp.cache.update_sizes(|data| data.update_lines(multi_line, wrap_width, max_lines));
        let current = self.comp.current_item;
        self.comp.set_current_item(current);
        self.sync_view();
    }

    fn max_left_view(&self) -> u32 {
        if self.flags.contains(Flags::WordWrap) {
            0
        } else {
            (self.comp.cache.max_width() as u32).saturating_sub(self.text_width())
        }
    }

    fn sync_view(&mut self) {
        self.update_scrollbars();
        self.raise_items_requested();
    }

    fn raise_items_requested(&mut self) {
        if self.handle.is_none() {
            return;
        }
        if let Some(range) = self.comp.cache.take_requested_range() {
            self.raise_event(ControlEvent {
                emitter: self.handle,
                receiver: self.event_processor,
                data: ControlEventData::VirtualListBox(EventData {
                    event_type: VirtualListBoxEventTypes::ItemsRequested,
                    index: range.start,
                    end: range.end,
                    checked: false,
                }),
            });
        }
    }

    fn raise_current_item_changed(&self, previous: usize) {
        if self.comp.current_item == previous || self.comp.count() == 0 {
            return;
        }
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::VirtualListBox(EventData {
                event_type: VirtualListBoxEventTypes::CurrentItemChanged,
                index: self.comp.current_item,
                end: 0,
                checked: false,
            }),
        });
    }

    fn update_scrollbars(&mut self) {
        self.left_view = self.left_view.min(self.max_left_view());
        let horizontal = if self.flags.contains(Flags::WordWrap) {
            0
        } else {
            self.comp.cache.max_width() as u64
        };
        self.scrollbars.update(horizontal, self.comp.count() as u64, self.size());
        self.scrollbars.set_indexes(self.left_view as u64, self.comp.top_item as u64);
    }

    fn update_scroll_pos_from_scrollbars(&mut self) {
        let count = self.comp.count();
        if count > 0 {
            self.comp.top_item = (self.scrollbars.vertical_index() as usize).min(count - 1);
            self.comp.top_item_height_offset = 0;
            self.comp.refresh();
        }
        self.left_view = (self.scrollbars.horizontal_index() as u32).min(self.max_left_view());
    }

    // draws one display line; returns the X position after the last character
    fn paint_line(surface: &mut Surface, mut x: i32, y: i32, line: &str, attr: CharAttribute) -> i32 {
        for ch in line.chars() {
            match ch {
                '\r' => {}
                '\t' => {
                    for _ in 0..string_data::char_width('\t') {
                        surface.write_char(x, y, Character::with_attributes(' ', attr));
                        x += 1;
                    }
                }
                '\n' => {
                    surface.write_char(x, y, Character::with_attributes(NEW_LINE_MARKER, attr));
                    x += 1;
                }
                _ if ch.is_control() => {
                    surface.write_char(x, y, Character::with_attributes(CONTROL_CHAR_MARKER, attr));
                    x += 1;
                }
                _ => {
                    surface.write_char(x, y, Character::with_attributes(ch, attr));
                    if ch.is_wide_char() {
                        surface.write_char(x + 1, y, Character::with_attributes(' ', attr));
                        x += 2;
                    } else {
                        x += 1;
                    }
                }
            }
        }
        x
    }

    fn paint_item(&self, surface: &mut Surface, index: usize, y: i32, height: i32, attr: CharAttribute, theme: &Theme) {
        let Some(item) = self.comp.cache.item(index) else {
            return;
        };
        let prefix = self.prefix_width();
        let data = self.comp.cache.data(index);
        // same rules as ListView: the colors of the items and the icon color are only used when the list has the focus
        let focused = self.is_active() && self.has_focus();
        let text_attr = match data {
            Some(d) if item.status == ListItemStatus::Available && focused => d.attr().unwrap_or(attr),
            _ => attr,
        };
        let icon_attr = if focused { theme.list_current_item.icon } else { attr };
        match item.status {
            ListItemStatus::Requested => {
                Self::paint_line(surface, prefix, y, self.loading_text(), theme.text.inactive);
            }
            ListItemStatus::Error => {
                Self::paint_line(surface, prefix, y, self.error_text(), theme.text.error);
            }
            ListItemStatus::Available => {
                let Some(data) = data else {
                    return;
                };
                let w = self.text_width() as i32;
                let x = prefix - (self.left_view as i32);
                let multi_line = self.is_multi_line();
                let wrapped = self.wrap_width > 0;
                let lines_count = data.lines_count();
                let lines = (item.height as usize).min(lines_count);
                // the first lines of the item can be above the view (negative offset of the top item)
                for line_index in ((-y).max(0) as usize)..lines {
                    let line_y = y + line_index as i32;
                    if line_y >= height {
                        break;
                    }
                    let mut line = data.line(line_index);
                    if multi_line {
                        line = line.trim_end_matches(&['\n', '\r'][..]);
                    }
                    if wrapped && line_index + 1 < lines_count {
                        line = line.strip_suffix(' ').unwrap_or(line);
                    }
                    let end = Self::paint_line(surface, x, line_y, line, text_attr);
                    if line_index + 1 == lines && data.is_truncated() {
                        surface.write_char(end.clamp(prefix, prefix + w - 1), line_y, Character::with_attributes('…', text_attr));
                    }
                }
            }
        }
        if prefix == 0 {
            return;
        }
        // the text scrolled to the left is covered by the check box / icon columns
        let item_height = item.height.max(1) as i32;
        for row in y.max(0)..(y + item_height).min(height) {
            surface.fill_horizontal_line_with_size(0, row, prefix as u32, Character::with_attributes(' ', text_attr));
        }
        if y < 0 || y >= height {
            return;
        }
        if self.flags.contains(Flags::CheckBoxes) {
            let has_focus = self.has_focus();
            let ch = if self.checks.is_checked(index) {
                let a = match () {
                    _ if !self.is_active() => theme.text.inactive,
                    _ if has_focus => theme.symbol.checked,
                    _ => theme.text.normal,
                };
                Character::with_attributes(SpecialChar::CheckMark, a)
            } else {
                let a = match () {
                    _ if !self.is_active() => theme.text.inactive,
                    _ if has_focus => theme.symbol.unchecked,
                    _ => theme.text.normal,
                };
                Character::with_attributes('x', a)
            };
            surface.write_char(0, y, ch);
        }
        if self.icon_width() > 0 && item.status == ListItemStatus::Available {
            if let Some(data) = self.comp.cache.data(index) {
                let icon = data.icon().map(|c| if c == '\0' { ' ' } else { c });
                let x = self.checkbox_width();
                surface.write_char(x, y, Character::with_attributes(icon[0], icon_attr));
                if self.flags.contains(Flags::LargeIcons) && !icon[0].is_wide_char() {
                    surface.write_char(x + 1, y, Character::with_attributes(icon[1], icon_attr));
                }
            }
        }
    }
}


impl OnPaint for VirtualListBox {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let has_focus = self.has_focus();
        if has_focus && self.flags.contains(Flags::ScrollBars) {
            self.scrollbars.paint(surface, theme, self);
            surface.reduce_clip_by(0, 0, 1, 1);
        }
        let attr = match () {
            _ if !self.is_active() => theme.text.inactive,
            _ if has_focus => theme.text.focused,
            _ => theme.text.normal,
        };
        let size = self.size();
        let h = size.height as i32;
        let w = size.width as i32;
        let count = self.comp.count();
        if count == 0 && !self.empty_message.is_empty() {
            let empty_attr = match () {
                _ if !self.is_active() => theme.text.inactive,
                _ if has_focus => theme.text.highlighted,
                _ => theme.text.inactive,
            };
            let format = TextFormatBuilder::new()
                .position(w / 2, h / 2)
                .attribute(empty_attr)
                .align(TextAlignment::Center)
                .wrap_type(WrapType::WordWrap(w as u16))
                .build();
            surface.write_text(&self.empty_message, &format);
            return;
        }
        let mut index = self.comp.top_item;
        let mut y = self.comp.top_item_height_offset;
        while y < h && index < count {
            let item_height = self.comp.cache.item(index).map(|i| i.height.max(1) as i32).unwrap_or(1);
            self.paint_item(surface, index, y, h, attr, theme);
            if index == self.comp.current_item {
                let highlight = if has_focus {
                    Some(theme.list_current_item.focus)
                } else if self.flags.contains(Flags::HighlightSelectedItemWhenInactive) && self.is_enabled() {
                    Some(theme.text.highlighted)
                } else {
                    None
                };
                if let Some(highlight) = highlight {
                    for row in y.max(0)..(y + item_height).min(h) {
                        surface.fill_horizontal_line(0, row, w - 1, Character::with_attributes(0, highlight));
                    }
                }
            }
            y += item_height;
            index += 1;
        }
    }
}

impl OnKeyPressed for VirtualListBox {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        let previous = self.comp.current_item;
        let max_left = self.max_left_view();
        let handled = match key.value() {
            key!("Space") if self.flags.contains(Flags::CheckBoxes) && self.comp.count() > 0 => {
                self.toggle_check(self.comp.current_item);
                true
            }
            // same as ListView: toggle the current item, then move to the next / previous one
            key!("Insert") | key!("Shift+Down") if self.flags.contains(Flags::CheckBoxes) && self.comp.count() > 0 => {
                let current = self.comp.current_item;
                self.toggle_check(current);
                self.comp.set_current_item(current.saturating_add(1));
                true
            }
            key!("Shift+Up") if self.flags.contains(Flags::CheckBoxes) && self.comp.count() > 0 => {
                let current = self.comp.current_item;
                self.toggle_check(current);
                self.comp.set_current_item(current.saturating_sub(1));
                true
            }
            // same as ListView: check all the items, or uncheck them if all of them are already checked
            key!("Ctrl+A") if self.flags.contains(Flags::CheckBoxes) && self.comp.count() > 0 => {
                self.toggle_check_all();
                true
            }
            key!("Enter") if self.comp.count() > 0 => {
                self.raise_item_action(self.comp.current_item);
                true
            }
            key!("Left") => {
                self.left_view = self.left_view.saturating_sub(1);
                true
            }
            key!("Right") => {
                self.left_view = (self.left_view + 1).min(max_left);
                true
            }
            key!("Ctrl+Alt+Left") => {
                self.left_view = 0;
                true
            }
            key!("Ctrl+Alt+Right") => {
                self.left_view = max_left;
                true
            }
            _ => self.comp.on_key_pressed(key, character) == EventProcessStatus::Processed,
        };
        if handled {
            self.sync_view();
            self.raise_current_item_changed(previous);
            EventProcessStatus::Processed
        } else {
            EventProcessStatus::Ignored
        }
    }
}

impl OnMouseEvent for VirtualListBox {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if self.scrollbars.process_mouse_event(event) {
            self.update_scroll_pos_from_scrollbars();
            self.sync_view();
            return EventProcessStatus::Processed;
        }
        let previous = self.comp.current_item;
        let response = self.comp.on_mouse_event(*event);
        if response == EventProcessStatus::Processed {
            if let MouseEvent::Pressed(d) | MouseEvent::DoubleClick(d) = event {
                if self.comp.index_from_y(d.y) == Some(self.comp.current_item) {
                    if d.x < self.checkbox_width() {
                        self.toggle_check(self.comp.current_item);
                    } else if matches!(event, MouseEvent::DoubleClick(_)) {
                        self.raise_item_action(self.comp.current_item);
                    }
                }
            }
            self.sync_view();
            self.raise_current_item_changed(previous);
        }
        if self.scrollbars.should_repaint() {
            EventProcessStatus::Processed
        } else {
            response
        }
    }
}

impl OnResize for VirtualListBox {
    fn on_resize(&mut self, _old_size: Size, new_size: Size) {
        self.comp.set_view_height(new_size.height);
        let wrap_width = if self.flags.contains(Flags::WordWrap) { self.text_width() } else { 0 };
        if wrap_width != self.wrap_width {
            self.wrap_width = wrap_width;
            self.remeasure_items();
        }
        let horizontal = if self.flags.contains(Flags::WordWrap) {
            0
        } else {
            self.comp.cache.max_width() as u64
        };
        self.scrollbars.resize(horizontal, self.comp.count() as u64, &self.base, new_size);
        self.sync_view();
    }
}
