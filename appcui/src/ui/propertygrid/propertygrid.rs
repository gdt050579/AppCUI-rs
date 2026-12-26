use std::cmp::Ordering;
use std::fmt::Write;

use flat_string::FlatString;

use super::{Flags, Properties, PropertyDescriptor, PropertyKind, PropertyText, StoredValue};
use crate::prelude::*;
use crate::utils::GlyphParser;
use components::ListScrollBars;

const NAME_INDENT: i32 = 2;
const VALUE_INDENT: i32 = 1;
const MIN_NAME_WIDTH: i32 = 4;
const MIN_VALUE_WIDTH: i32 = 7;
const DEFAULT_NAME_RATIO: u16 = 500;
const MIN_NAME_RATIO: u16 = 100;
const MAX_NAME_RATIO: u16 = 900;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Row {
    Group(u32),
    Property(u32),
}

struct GroupEntry {
    name: PropertyText,
    collapsed: bool,
    count: u32,
}

struct PropertyEntry {
    descriptor: &'static PropertyDescriptor,
    group: u32,
    value: StoredValue,
}

fn compare_text(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_lowercase()).cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

fn format_value(kind: PropertyKind, value: &StoredValue, output: &mut String) {
    output.clear();
    match value {
        StoredValue::Bool(v) => output.push_str(if *v { "Yes" } else { "No" }),
        StoredValue::Integer(v) => {
            let _ = write!(output, "{}", v);
        }
        StoredValue::Float(v) => {
            let _ = write!(output, "{}", v);
        }
        StoredValue::String(v) => output.push_str(v),
        StoredValue::Char(v) => {
            let _ = write!(output, "{} | 0x{:04X}", v, *v as u32);
        }
        StoredValue::Color(v) => output.push_str(v.name()),
        StoredValue::Key(v) => {
            let _ = write!(output, "{}", v);
        }
        StoredValue::Size(v) => {
            let _ = write!(output, "{} x {}", v.width, v.height);
        }
        StoredValue::Point(v) => {
            let _ = write!(output, "{}, {}", v.x, v.y);
        }
        StoredValue::Rectangle(v) => {
            let _ = write!(output, "{}, {} - {} x {}", v.left(), v.top(), v.width(), v.height());
        }
        StoredValue::Enum(v) => {
            if let PropertyKind::Enum(names) = kind {
                output.push_str(names.get(*v as usize).copied().unwrap_or("?"));
            } else {
                let _ = write!(output, "{}", v);
            }
        }
        StoredValue::Flags(v) => {
            if let PropertyKind::Flags(names) = kind {
                for (index, name) in names.iter().enumerate().take(64) {
                    if (*v & (1u64 << index)) != 0 {
                        if !output.is_empty() {
                            output.push_str(", ");
                        }
                        output.push_str(name);
                    }
                }
                if output.is_empty() {
                    output.push_str("None");
                }
            } else {
                let _ = write!(output, "0x{:X}", v);
            }
        }
    }
}

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent + OnResize, internal = true)]
pub struct PropertyGrid {
    flags: Flags,
    descriptors: &'static [PropertyDescriptor],
    groups: Vec<GroupEntry>,
    entries: Vec<PropertyEntry>,
    rows: Vec<Row>,
    comp: ListScrollBars,
    top_view: usize,
    pos: usize,
    name_ratio: u16,
    hovered_separator: bool,
    resize_mode: bool,
    mouse_capture: bool,
    hovered_fold_button: Option<usize>,
}

impl PropertyGrid {
    pub fn new(layout: Layout, flags: Flags) -> Self {
        let mut status_flags = StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput;
        if flags.contains(Flags::ScrollBars) {
            status_flags |= StatusFlags::IncreaseBottomMarginOnFocus | StatusFlags::IncreaseRightMarginOnFocus;
        }
        if flags.contains(Flags::SearchBar) {
            status_flags |= StatusFlags::IncreaseBottomMarginOnFocus;
        }
        Self {
            base: ControlBase::with_status_flags(layout, status_flags),
            flags,
            descriptors: &[],
            groups: Vec::new(),
            entries: Vec::new(),
            rows: Vec::new(),
            comp: ListScrollBars::new(flags.contains(Flags::ScrollBars), flags.contains(Flags::SearchBar)),
            top_view: 0,
            pos: 0,
            name_ratio: DEFAULT_NAME_RATIO,
            hovered_separator: false,
            resize_mode: false,
            mouse_capture: false,
            hovered_fold_button: None,
        }
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }

    pub fn set_object(&mut self, object: &dyn Properties) {
        let descriptors = object.descriptors();
        if std::ptr::eq(self.descriptors, descriptors) {
            for entry in self.entries.iter_mut() {
                entry.value = object.get(entry.descriptor.id);
            }
            return;
        }
        self.descriptors = descriptors;
        self.build_groups();
        self.entries.clear();
        self.entries.reserve(descriptors.len());
        for descriptor in descriptors {
            let group = self.group_index(&descriptor.group);
            self.entries.push(PropertyEntry {
                descriptor,
                group,
                value: object.get(descriptor.id),
            });
        }
        self.sort_entries();
        self.rebuild_rows();
        self.top_view = 0;
        self.pos = 0;
        self.update_position(0);
    }

    fn build_groups(&mut self) {
        self.groups.clear();
        for descriptor in self.descriptors {
            if let Some(group) = self.groups.iter_mut().find(|g| g.name == descriptor.group) {
                group.count += 1;
            } else {
                self.groups.push(GroupEntry {
                    name: descriptor.group,
                    collapsed: false,
                    count: 1,
                });
            }
        }
        self.groups.sort_by(|a, b| compare_text(&a.name, &b.name));
    }

    fn group_index(&self, name: &PropertyText) -> u32 {
        self.groups.iter().position(|g| g.name == *name).unwrap_or(0) as u32
    }

    fn sort_entries(&mut self) {
        self.entries
            .sort_by(|a, b| a.group.cmp(&b.group).then_with(|| compare_text(&a.descriptor.name, &b.descriptor.name)));
    }

    fn rebuild_rows(&mut self) {
        self.rows.clear();
        let search_text = self.comp.search_text();
        let mut index = 0usize;
        for (group_index, group) in self.groups.iter_mut().enumerate() {
            let group_index = group_index as u32;
            let header_pos = self.rows.len();
            let mut matched = 0u32;
            self.rows.push(Row::Group(group_index));
            while index < self.entries.len() && self.entries[index].group == group_index {
                let name = self.entries[index].descriptor.name.as_str();
                if search_text.is_empty() || name.index_ignoring_case(search_text).is_some() {
                    matched += 1;
                    if !group.collapsed {
                        self.rows.push(Row::Property(index as u32));
                    }
                }
                index += 1;
            }
            if matched == 0 {
                self.rows.truncate(header_pos);
            }
            group.count = matched;
        }
    }

    fn filter_items(&mut self) {
        let current_row = self.rows.get(self.pos).copied();
        let current_descriptor = self.current_descriptor();
        self.rebuild_rows();
        let found = match (current_descriptor, current_row) {
            (Some(descriptor), _) => self.find_descriptor_row(descriptor),
            (None, Some(row)) => self.find_row(row),
            _ => None,
        };
        match found {
            Some(pos) if current_descriptor.is_some() => self.update_position(pos),
            _ => {
                let first_property = self.rows.iter().position(|r| matches!(r, Row::Property(_)));
                self.update_position(first_property.or(found).unwrap_or(0));
            }
        }
    }

    fn current_descriptor(&self) -> Option<&'static PropertyDescriptor> {
        match self.rows.get(self.pos) {
            Some(Row::Property(index)) => Some(self.entries[*index as usize].descriptor),
            _ => None,
        }
    }

    fn find_row(&self, row: Row) -> Option<usize> {
        self.rows.iter().position(|r| *r == row)
    }

    fn find_descriptor_row(&self, descriptor: &'static PropertyDescriptor) -> Option<usize> {
        let index = self.entries.iter().position(|e| std::ptr::eq(e.descriptor, descriptor))?;
        self.find_row(Row::Property(index as u32))
    }

    fn toggle_group(&mut self, group_index: u32) {
        if let Some(group) = self.groups.get_mut(group_index as usize) {
            group.collapsed = !group.collapsed;
            self.rebuild_rows();
            let new_pos = self.find_row(Row::Group(group_index)).unwrap_or(0);
            self.update_position(new_pos);
        }
    }

    #[inline(always)]
    fn available_width(&self) -> i32 {
        self.size().width as i32 - 1
    }

    fn name_width_limits(&self) -> (i32, i32) {
        let available = self.available_width().max(0);
        let min = MIN_NAME_WIDTH.min(available);
        let max = (available - MIN_VALUE_WIDTH).max(min);
        (min, max)
    }

    fn name_width(&self) -> i32 {
        let available = self.available_width();
        if available <= 0 {
            return 0;
        }
        let (min, max) = self.name_width_limits();
        (available * self.name_ratio as i32 / 1000).clamp(min, max)
    }

    #[inline(always)]
    fn separator_x(&self) -> i32 {
        self.name_width()
    }

    fn set_name_width(&mut self, width: i32) {
        let available = self.available_width();
        if available <= 0 {
            return;
        }
        let (min, max) = self.name_width_limits();
        let width = width.clamp(min, max);
        let ratio = (width * 1000 + available - 1) / available;
        self.name_ratio = (ratio.clamp(0, u16::MAX as i32) as u16).clamp(MIN_NAME_RATIO, MAX_NAME_RATIO);
    }

    fn autoresize_name_column(&mut self) {
        let width = self
            .entries
            .iter()
            .map(|e| e.descriptor.name.chars_count() as i32 + NAME_INDENT + 1)
            .max()
            .unwrap_or(0);
        if width > 0 {
            self.set_name_width(width);
        }
    }

    #[inline(always)]
    fn visible_rows(&self) -> usize {
        self.size().height as usize
    }

    fn update_scrollbars(&mut self) {
        self.comp.resize(0, self.rows.len() as u64, &self.base, self.size());
        self.comp.set_indexes(0, self.top_view as u64);
    }

    fn update_scroll_pos_from_scrollbars(&mut self) {
        self.top_view = (self.comp.vertical_index() as usize).min(self.rows.len());
    }

    fn update_position(&mut self, new_pos: usize) {
        let len = self.rows.len();
        if len == 0 {
            self.pos = 0;
            self.top_view = 0;
            self.update_scrollbars();
            return;
        }
        let new_pos = new_pos.min(len - 1);
        let h = self.visible_rows();
        if h > 0 {
            if self.top_view + h >= len {
                self.top_view = len.saturating_sub(h);
            }
            if new_pos < self.top_view {
                self.top_view = new_pos;
            } else if new_pos - self.top_view >= h {
                self.top_view = new_pos + 1 - h;
            }
        }
        self.pos = new_pos;
        self.update_scrollbars();
    }

    fn move_scroll_to(&mut self, new_pos: usize) {
        if new_pos == self.top_view {
            return;
        }
        let max_value = self.rows.len().saturating_sub(self.visible_rows());
        self.top_view = new_pos.min(max_value);
        self.update_scrollbars();
    }

    fn process_resize_key(&mut self, key: Key) -> Option<bool> {
        if self.resize_mode {
            match key.value() {
                key!("Left") => self.set_name_width(self.name_width() - 1),
                key!("Right") => self.set_name_width(self.name_width() + 1),
                key!("Ctrl+Left") | key!("Ctrl+Right") => {}
                key!("Escape") => self.resize_mode = false,
                _ => {
                    self.resize_mode = false;
                    return Some(false);
                }
            }
            Some(true)
        } else {
            match key.value() {
                key!("Ctrl+Left") | key!("Ctrl+Right") => self.resize_mode = true,
                _ => return None,
            }
            Some(true)
        }
    }

    fn process_key_pressed(&mut self, key: Key) -> bool {
        match key.value() {
            key!("Up") => self.update_position(self.pos.saturating_sub(1)),
            key!("Down") => self.update_position(self.pos.saturating_add(1)),
            key!("Ctrl+Alt+Up") => self.move_scroll_to(self.top_view.saturating_sub(1)),
            key!("Ctrl+Alt+Down") => self.move_scroll_to(self.top_view.saturating_add(1)),
            key!("Home") => self.update_position(0),
            key!("End") => self.update_position(self.rows.len()),
            key!("PageUp") => self.update_position(self.pos.saturating_sub(self.visible_rows())),
            key!("PageDown") => self.update_position(self.pos.saturating_add(self.visible_rows())),
            key!("Space") | key!("Enter") => match self.rows.get(self.pos) {
                Some(Row::Group(group_index)) => self.toggle_group(*group_index),
                _ => return false,
            },
            _ => return false,
        }
        true
    }

    fn mouse_pos_to_index(&self, x: i32, y: i32) -> Option<usize> {
        let sz = self.size();
        if (y >= 0) && (x >= 0) && (x < sz.width as i32) && (y < sz.height as i32) {
            let pos = self.top_view + y as usize;
            if pos < self.rows.len() {
                return Some(pos);
            }
        }
        None
    }

    fn is_group_row(&self, y: i32) -> bool {
        if y < 0 {
            return false;
        }
        matches!(self.rows.get(self.top_view + y as usize), Some(Row::Group(_)))
    }

    fn is_on_separator(&self, x: i32, y: i32) -> bool {
        let sz = self.size();
        (y >= 0) && (y < sz.height as i32) && !self.is_group_row(y) && (x == self.separator_x())
    }

    fn fold_button_at(&self, x: i32, y: i32) -> Option<usize> {
        let pos = self.mouse_pos_to_index(x, y)?;
        match self.rows[pos] {
            Row::Group(_) if x == 1 => Some(pos),
            _ => None,
        }
    }

    fn process_mouse_event(&mut self, event: &MouseEvent) -> bool {
        match event {
            MouseEvent::Enter | MouseEvent::Leave => {
                if self.hovered_fold_button.is_some() || self.hovered_separator {
                    self.hovered_fold_button = None;
                    self.hovered_separator = false;
                    true
                } else {
                    false
                }
            }
            MouseEvent::Over(point) => {
                let hovered = self.fold_button_at(point.x, point.y);
                let separator = self.is_on_separator(point.x, point.y);
                if (hovered != self.hovered_fold_button) || (separator != self.hovered_separator) {
                    self.hovered_fold_button = hovered;
                    self.hovered_separator = separator;
                    true
                } else {
                    false
                }
            }
            MouseEvent::Pressed(ev) => {
                if self.is_on_separator(ev.x, ev.y) {
                    self.resize_mode = true;
                    self.mouse_capture = true;
                    return true;
                }
                self.resize_mode = false;
                if let Some(pos) = self.mouse_pos_to_index(ev.x, ev.y) {
                    self.update_position(pos);
                    if let Row::Group(group_index) = self.rows[pos] {
                        if ev.x == 1 {
                            self.toggle_group(group_index);
                        }
                    }
                }
                true
            }
            MouseEvent::DoubleClick(ev) => {
                if self.is_on_separator(ev.x, ev.y) {
                    self.autoresize_name_column();
                    return true;
                }
                if let Some(pos) = self.mouse_pos_to_index(ev.x, ev.y) {
                    self.update_position(pos);
                    if let Row::Group(group_index) = self.rows[pos] {
                        if ev.x != 1 {
                            self.toggle_group(group_index);
                        }
                    }
                }
                true
            }
            MouseEvent::Released(ev) => {
                if self.mouse_capture {
                    self.set_name_width(ev.x);
                    self.resize_mode = false;
                    self.mouse_capture = false;
                }
                true
            }
            MouseEvent::Drag(ev) => {
                if self.mouse_capture {
                    self.set_name_width(ev.x);
                } else if let Some(pos) = self.mouse_pos_to_index(ev.x, ev.y) {
                    self.update_position(pos);
                }
                true
            }
            MouseEvent::Wheel(dir) => match dir {
                MouseWheelDirection::Up => {
                    self.move_scroll_to(self.top_view.saturating_sub(1));
                    true
                }
                MouseWheelDirection::Down => {
                    self.move_scroll_to(self.top_view.saturating_add(1));
                    true
                }
                _ => false,
            },
        }
    }

    fn paint_group(&self, group: &GroupEntry, y: i32, surface: &mut Surface, theme: &Theme, hovered_fold_button: bool) {
        let w = self.size().width as i32;
        let (text, symbol) = match () {
            _ if !self.is_enabled() => (theme.header.text.inactive, theme.header.symbol.inactive),
            _ if self.has_focus() => (theme.header.text.focused, theme.header.symbol.focused),
            _ => (theme.header.text.normal, theme.header.symbol.normal),
        };
        surface.fill_horizontal_line_with_size(0, y, w as u32, Character::with_attributes(' ', text));
        let fold = if group.collapsed {
            SpecialChar::TriangleRight
        } else {
            SpecialChar::TriangleDown
        };
        let fold_attr = if hovered_fold_button { theme.header.symbol.hovered } else { symbol };
        surface.write_char(1, y, Character::with_attributes(fold, fold_attr));
        let left = 3;
        let mut count: FlatString<16> = FlatString::new();
        let _ = write!(count, "[{}]", group.count);
        let count_width = count.chars_count() as i32;
        let right = if w - count_width - 8 >= left { w - count_width - 2 } else { w };
        if left < right {
            let name_width = group.name.chars_count() as i32;
            let space_width = name_width.min(right - left - 1).max(0);
            let format = TextFormatBuilder::new()
                .position(left, y)
                .align(TextAlignment::Left)
                .attribute(text)
                .wrap_type(WrapType::SingleLineWrap(space_width as u16))
                .build();
            surface.write_text(&group.name, &format);
            if name_width > space_width && space_width > 0 {
                surface.write_char(left + space_width - 1, y, Character::with_attributes(SpecialChar::ThreePointsHorizontal, text));
            }
        }
        if right + count_width < w {
            surface.write_string(right, y, &count, text, false);
        }
    }

    fn paint_value(&self, entry: &PropertyEntry, text: &mut String, surface: &mut Surface, theme: &Theme, attr: Option<CharAttribute>) {
        let value_attr = match attr {
            Some(a) => a,
            None if entry.descriptor.readonly => theme.text.inactive,
            None => theme.text.highlighted,
        };
        let mut x = 0;
        match &entry.value {
            Value::Bool(v) => {
                let symbol = if *v {
                    Character::with_attributes(SpecialChar::CheckMark, attr.unwrap_or(theme.symbol.checked))
                } else {
                    Character::with_attributes('x', attr.unwrap_or(theme.symbol.unchecked))
                };
                surface.write_char(0, 0, symbol);
                x = 2;
            }
            Value::Color(c) => {
                surface.write_char(0, 0, Character::new(SpecialChar::BlockCentered, *c, Color::Transparent, CharFlags::None));
                x = 2;
            }
            _ => {}
        }
        format_value(entry.descriptor.kind, &entry.value, text);
        if let Value::Bool(_) = entry.value {
            text.insert(0, '(');
            text.push(')');
        }
        surface.write_string(x, 0, text, value_attr, false);
    }

    fn paint_property(&self, entry: &PropertyEntry, y: i32, text: &mut String, surface: &mut Surface, theme: &Theme, attr: Option<CharAttribute>) {
        let width = self.size().width as i32;
        let separator = self.separator_x();
        let l = NAME_INDENT;
        let r = separator;
        if l < r {
            surface.set_relative_clip(l, y, r, y);
            surface.set_origin(l, y);
            let name_attr = match attr {
                Some(a) => a,
                None if entry.descriptor.readonly => theme.text.inactive,
                None => theme.text.normal,
            };
            surface.write_string(0, 0, &entry.descriptor.name, name_attr, false);
        }
        let l = separator + 1 + VALUE_INDENT;
        let r = if self.flags.contains(Flags::ScrollBars) { width - 1 } else { width };
        if l < r {
            surface.set_relative_clip(l, y, r - 1, y);
            surface.set_origin(l, y);
            self.paint_value(entry, text, surface, theme, attr);
        }
        surface.reset_clip();
        surface.reset_origin();
    }

    fn paint_separators(&self, surface: &mut Surface, theme: &Theme) {
        let attr = match () {
            _ if !self.is_enabled() => theme.lines.inactive,
            _ if self.has_focus() => theme.lines.focused,
            _ => theme.lines.normal,
        };
        let sz = self.size();
        let x = self.separator_x();
        if (x < 0) || (x >= sz.width as i32) {
            return;
        }
        let line_attr = if !self.is_enabled() {
            attr
        } else if self.resize_mode {
            theme.lines.pressed_or_selected
        } else if self.hovered_separator {
            theme.lines.hovered
        } else {
            attr
        };
        surface.draw_vertical_line(x, 0, sz.height as i32 - 1, LineType::Single, line_attr);
    }

    fn paint_rows(&self, surface: &mut Surface, theme: &Theme, groups: bool) {
        let has_focus = self.has_focus();
        let is_enabled = self.is_enabled();
        let attr = if !is_enabled {
            Some(theme.text.inactive)
        } else if !has_focus {
            Some(theme.text.normal)
        } else {
            None
        };
        let width = self.size().width;
        let end = (self.top_view + self.visible_rows()).min(self.rows.len());
        let mut text = String::new();
        for (y, pos) in (0..).zip(self.top_view..end) {
            let row = self.rows[pos];
            match row {
                Row::Group(group_index) if groups => {
                    let hovered = is_enabled && self.hovered_fold_button == Some(pos);
                    self.paint_group(&self.groups[group_index as usize], y, surface, theme, hovered);
                }
                Row::Property(index) if !groups => {
                    self.paint_property(&self.entries[index as usize], y, &mut text, surface, theme, attr);
                }
                _ => {}
            }
            if is_enabled && has_focus && pos == self.pos && (groups == matches!(row, Row::Group(_))) {
                surface.fill_horizontal_line_with_size(0, y, width, Character::with_attributes(0, theme.list_current_item.focus));
            }
        }
    }
}

impl OnPaint for PropertyGrid {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        self.paint_rows(surface, theme, false);
        self.paint_separators(surface, theme);
        self.paint_rows(surface, theme, true);
        self.comp.paint(surface, theme, &self.base);
    }
}

impl OnKeyPressed for PropertyGrid {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        let resize_result = self.process_resize_key(key);
        if resize_result == Some(true) {
            return EventProcessStatus::Processed;
        }
        if self.comp.process_key_pressed(key, character) {
            self.filter_items();
            return EventProcessStatus::Processed;
        }
        if self.process_key_pressed(key) {
            self.comp.exit_edit_mode();
            return EventProcessStatus::Processed;
        }
        if resize_result.is_some() || self.comp.should_repaint() {
            EventProcessStatus::Processed
        } else {
            EventProcessStatus::Ignored
        }
    }
}

impl OnMouseEvent for PropertyGrid {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if !self.mouse_capture && self.comp.process_mouse_event(event) {
            self.update_scroll_pos_from_scrollbars();
            return EventProcessStatus::Processed;
        }
        if self.process_mouse_event(event) {
            return EventProcessStatus::Processed;
        }
        if self.comp.should_repaint() {
            EventProcessStatus::Processed
        } else {
            EventProcessStatus::Ignored
        }
    }
}

impl OnResize for PropertyGrid {
    fn on_resize(&mut self, _old_size: Size, _new_size: Size) {
        self.update_position(self.pos);
    }
}
