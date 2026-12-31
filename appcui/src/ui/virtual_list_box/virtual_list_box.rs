use super::events::{EventData, VirtualListBoxEventTypes};
use super::list_items_cache::ItemStatus;
use super::text_layout::{self, CONTROL_CHAR_MARKER, NEW_LINE_MARKER};
use super::virtual_list_component::VirtualListComponent;
use super::Flags;
use crate::ui::components::ListScrollBars;
use crate::utils::{IsWideChar, StringArena};
use appcui_proc_macro::*;

const DEFAULT_CACHE_SIZE: usize = 256;
const DEFAULT_MAX_ITEM_HEIGHT: u8 = 32;
const LOADING_TEXT: &str = "Loading ...";
const ERROR_TEXT: &str = "<error>";

#[CustomControl(overwrite = OnPaint+OnKeyPressed+OnMouseEvent+OnResize, internal = true)]
pub struct VirtualListBox {
    flags: Flags,
    comp: VirtualListComponent,
    arena: StringArena,
    scrollbars: ListScrollBars,
    left_view: u32,
    max_item_height: u8,
    wrap_width: u32,
}

impl VirtualListBox {
    pub fn new(count: usize, layout: Layout, flags: Flags) -> Self {
        let mut status_flags = StatusFlags::Enabled | StatusFlags::Visible | StatusFlags::AcceptInput;
        if flags.contains(Flags::ScrollBars) {
            status_flags |= StatusFlags::IncreaseBottomMarginOnFocus;
            status_flags |= StatusFlags::IncreaseRightMarginOnFocus;
        }
        let mut arena = StringArena::default();
        let comp = VirtualListComponent::new(count, DEFAULT_CACHE_SIZE, || arena.alloc());
        Self {
            base: ControlBase::with_status_flags(layout, status_flags),
            flags,
            comp,
            arena,
            scrollbars: ListScrollBars::new(flags.contains(Flags::ScrollBars), false),
            left_view: 0,
            max_item_height: DEFAULT_MAX_ITEM_HEIGHT,
            wrap_width: 0,
        }
    }

    #[inline(always)]
    pub fn flags(&self) -> Flags {
        self.flags
    }

    #[inline(always)]
    pub fn count(&self) -> usize {
        self.comp.count()
    }

    pub fn set_count(&mut self, count: usize) {
        self.comp.set_count(count);
        self.sync_view();
    }

    #[inline(always)]
    pub fn current_item(&self) -> usize {
        self.comp.current_item
    }

    pub fn set_current_item(&mut self, index: usize) {
        self.comp.set_current_item(index);
        self.sync_view();
    }

    #[inline(always)]
    pub fn max_item_height(&self) -> u8 {
        self.max_item_height
    }

    pub fn set_max_item_height(&mut self, height: u8) {
        self.max_item_height = height.max(1);
        self.remeasure_items();
    }

    pub fn update_item(&mut self, index: usize, value: &str) {
        let Some(item) = self.comp.cache.item(index) else {
            return;
        };
        let text = self.arena.string_mut(item.index);
        text.clear();
        text.push_str(value);
        let (height, width, _) = text_layout::measure(value, self.is_multi_line(), self.wrap_width, self.max_item_height);
        let keep_current_visible = self.comp.is_item_visible(self.comp.current_item);
        self.comp.cache.set_available(index, height, width);
        if keep_current_visible {
            self.comp.ensure_current_visible();
        } else {
            self.comp.refresh();
        }
        self.sync_view();
    }

    pub fn set_item_error(&mut self, index: usize) {
        self.comp.cache.set_error(index);
        self.comp.refresh();
        self.sync_view();
    }

    pub fn invalidate_items(&mut self, start: usize, end: usize) {
        self.comp.cache.invalidate_range(start..end);
        self.sync_view();
    }

    pub fn invalidate_all(&mut self) {
        self.comp.cache.invalidate_all();
        self.sync_view();
    }

    #[inline(always)]
    fn is_multi_line(&self) -> bool {
        self.flags.contains(Flags::MultiLine)
    }

    #[inline(always)]
    fn text_width(&self) -> u32 {
        let extra = if self.flags.contains(Flags::ScrollBars) { 1 } else { 0 };
        (self.size().width as u32).saturating_sub(extra).max(1)
    }

    fn remeasure_items(&mut self) {
        let multi_line = self.is_multi_line();
        let wrap_width = self.wrap_width;
        let max_lines = self.max_item_height;
        let arena = &self.arena;
        self.comp.cache.update_sizes(|item| {
            let (height, width, _) = text_layout::measure(arena.string(item.index), multi_line, wrap_width, max_lines);
            (height, width)
        });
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
                    for _ in 0..text_layout::char_width('\t') {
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
        match item.status {
            ItemStatus::Requested => {
                surface.write_string(0, y, LOADING_TEXT, theme.text.inactive, false);
            }
            ItemStatus::Error => {
                surface.write_string(0, y, ERROR_TEXT, theme.text.error, false);
            }
            ItemStatus::Available => {
                let text = self.arena.string(item.index);
                let w = self.text_width() as i32;
                let x = -(self.left_view as i32);
                let max_lines = item.height as i32;
                let mut line_index = 0;
                let mut truncated = false;
                let mut last_line: Option<(i32, i32)> = None;
                text_layout::visit_lines(text, self.is_multi_line(), self.wrap_width, |line, _| {
                    if line_index == max_lines {
                        truncated = true;
                        return false;
                    }
                    let line_y = y + line_index;
                    if line_y >= height {
                        return false;
                    }
                    if line_y >= 0 {
                        last_line = Some((Self::paint_line(surface, x, line_y, line, attr), line_y));
                    }
                    line_index += 1;
                    true
                });
                if let (true, Some((end, line_y))) = (truncated, last_line) {
                    if line_y == y + max_lines - 1 {
                        surface.write_char(end.clamp(0, w - 1), line_y, Character::with_attributes('…', attr));
                    }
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
            _ => self.comp.on_keydown(key, character) == EventProcessStatus::Processed,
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
