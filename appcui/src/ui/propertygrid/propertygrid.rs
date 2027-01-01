use std::cmp::Ordering;
use std::fmt::Write;

use flat_string::FlatString;

use super::editors::{EditResult, Editor, EditorContext};
use super::events::{EventData, PropertyGridEventTypes};
use super::{StringArena, Flags, Properties, PropertyDescriptor, PropertyId, PropertyText, PropertyValue, PropertyValueBuilder, StoredValue};
use crate::prelude::*;
use crate::utils::GlyphParser;
use components::ListScrollBars;

const NAME_INDENT: i32 = 2;
const MIN_NAME_WIDTH: i32 = 4;
const MIN_VALUE_WIDTH: i32 = 7;
const DEFAULT_NAME_RATIO: u16 = 500;
const MIN_NAME_RATIO: u16 = 100;
const NONE_ICON_WIDTH: i32 = 3;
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

#[derive(Copy, Clone)]
enum EditTrigger {
    Key(Key, char),
    Mouse(MouseEvent),
    Toggle,
}

struct EditSession {
    editor: Editor,
    ctx: EditorContext,
    entry: usize,
}

#[derive(Copy, Clone)]
struct EditorPlacement {
    header: Option<Rect>,
    panel: Option<Rect>,
}

struct PropertyEntry {
    descriptor: &'static PropertyDescriptor,
    group: u32,
    value: StoredValue,
}

fn compare_text(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_lowercase()).cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent + OnResize + OnFocus, internal = true)]
/// A control that shows the properties of an object as name / value rows and lets the user edit them.
///
/// The properties are read through the [`Properties`] trait and shown sorted by name, inside
/// collapsible groups sorted by name. Each value is edited in place with an editor that matches
/// its [`PropertyKind`](super::PropertyKind); editors that need more room (lists, the color
/// palette, the rectangle fields, custom text) open a panel below, above or over the row.
///
/// The grid does not keep a reference to the object. When the user changes a value, the grid
/// raises [`on_property_changed`](super::events::PropertyGridEvents::on_property_changed) and the
/// handler calls [`apply_change`](Self::apply_change) with the object, which stores the value
/// through [`Properties::set`].
///
/// See the [module documentation](super) for a complete example.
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
    hovered_none_icon: Option<usize>,
    resize_mode: bool,
    mouse_capture: bool,
    hovered_fold_button: Option<usize>,
    arena: StringArena,
    edit: Option<EditSession>,
    pressed_started_edit: Option<Point>,
    pressed_toggled_none: Option<Point>,
    pending: Option<(usize, StoredValue)>,
    error: String,
    error_id: Option<PropertyId>,
    selected: Option<&'static PropertyDescriptor>,
}

impl PropertyGrid {
    /// Creates an empty property grid. Use [`set_object`](Self::set_object) to show the
    /// properties of an object.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let grid = PropertyGrid::new(layout!("d:f"), propertygrid::Flags::ScrollBars | propertygrid::Flags::SearchBar);
    /// ```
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
            hovered_none_icon: None,
            resize_mode: false,
            mouse_capture: false,
            hovered_fold_button: None,
            arena: StringArena::default(),
            edit: None,
            pressed_started_edit: None,
            pressed_toggled_none: None,
            pending: None,
            error: String::new(),
            error_id: None,
            selected: None,
        }
    }

    /// The initialization flags of the property grid.
    pub fn flags(&self) -> Flags {
        self.flags
    }

    /// Shows the properties of `object`, replacing what the grid showed before.
    ///
    /// Any edit in progress is cancelled, an unapplied change is dropped and the error message is
    /// cleared. If `object` has the same descriptors as the previous one, the current row, the
    /// scroll position and the collapsed groups are kept; otherwise the first row becomes the
    /// current one. Raises [`on_object_changed`](super::events::PropertyGridEvents::on_object_changed).
    ///
    /// Use [`refresh`](Self::refresh) or [`update_property`](Self::update_property) instead when
    /// the same object only changed some of its values.
    pub fn set_object(&mut self, object: &dyn Properties) {
        self.clear_pending();
        self.cancel_edit();
        self.clear_error();
        let descriptors = object.descriptors();
        if std::ptr::eq(self.descriptors, descriptors) {
            self.read_all(object);
            self.raise_grid_event(PropertyGridEventTypes::ObjectChanged);
            return;
        }
        self.descriptors = descriptors;
        self.arena.reset();
        self.build_groups();
        self.entries.clear();
        self.entries.reserve(descriptors.len());
        for descriptor in descriptors {
            let group = self.group_index(&descriptor.group);
            let value = Self::read_value(object, descriptor, &mut self.arena);
            self.entries.push(PropertyEntry { descriptor, group, value });
        }
        self.sort_entries();
        self.rebuild_rows();
        self.top_view = 0;
        self.pos = 0;
        self.raise_grid_event(PropertyGridEventTypes::ObjectChanged);
        self.update_position(0);
    }

    /// Reads again all the values of `object`, which must be the object the grid shows (one with
    /// the same descriptors). An edit in progress and the error message are kept.
    ///
    /// Returns `false` (and changes nothing) if `object` has other descriptors.
    pub fn refresh(&mut self, object: &dyn Properties) -> bool {
        if !std::ptr::eq(self.descriptors, object.descriptors()) {
            return false;
        }
        self.read_all(object);
        true
    }

    fn read_all(&mut self, object: &dyn Properties) {
        for entry in self.entries.iter_mut() {
            entry.value.release(&mut self.arena);
            entry.value = Self::read_value(object, entry.descriptor, &mut self.arena);
        }
    }

    /// Reads again the value of one property of `object`, for example after the program changed
    /// it. `object` must have the same descriptors as the object the grid shows.
    ///
    /// If the property is being edited, its value is not changed (the edit wins). Returns `false`
    /// if `object` has other descriptors or has no property with this `id`.
    ///
    /// # Example
    /// ```rust, ignore
    /// // a field `position` of a structure with #[derive(Properties)] has the id Self::POSITION
    /// self.settings.position = new_position;
    /// let _ = Window::update_control_with(grid, &self.settings, |g, s| g.update_property(Settings::POSITION, s));
    /// ```
    pub fn update_property(&mut self, id: PropertyId, object: &dyn Properties) -> bool {
        if !std::ptr::eq(self.descriptors, object.descriptors()) {
            return false;
        }
        let Some(index) = self.entries.iter().position(|entry| entry.descriptor.id == id) else {
            return false;
        };
        if self.edit.as_ref().is_some_and(|session| session.entry == index) {
            return true;
        }
        let entry = &mut self.entries[index];
        entry.value.release(&mut self.arena);
        entry.value = Self::read_value(object, entry.descriptor, &mut self.arena);
        true
    }

    /// Stores the change the user made to the property `id` into `object`, by calling
    /// [`Properties::set`]. Call it from
    /// [`on_property_changed`](super::events::PropertyGridEvents::on_property_changed).
    ///
    /// After `set`, all the values are read again from `object` (as with [`refresh`](Self::refresh)),
    /// so values computed from the changed one are updated too. If `set` returns an error, the
    /// message is shown in the value column and
    /// [`on_property_update_error`](super::events::PropertyGridEvents::on_property_update_error)
    /// is raised.
    ///
    /// Returns `Ok(())` without doing anything if there is no pending change for `id`, and an
    /// error if `object` is not the object the grid shows (it has other descriptors).
    pub fn apply_change(&mut self, id: PropertyId, object: &mut dyn Properties) -> Result<(), String> {
        let Some((entry, value)) = self.pending else {
            return Ok(());
        };
        if self.entries[entry].descriptor.id != id {
            return Ok(());
        }
        if !std::ptr::eq(self.descriptors, object.descriptors()) {
            return Err(String::from("The object is not the one shown by the property grid"));
        }
        let result = object.set(id, PropertyValue { arena: &self.arena, value });
        self.clear_pending();
        self.refresh(object);
        if let Err(message) = &result {
            self.set_error(id, message);
        }
        result
    }

    pub(crate) fn error(&self) -> &str {
        &self.error
    }

    fn set_error(&mut self, id: PropertyId, message: &str) {
        self.error.clear();
        self.error.push_str(message);
        self.error_id = Some(id);
        self.raise_grid_event(PropertyGridEventTypes::PropertyError(id));
    }

    fn clear_error(&mut self) {
        self.error_id = None;
    }

    fn raise_grid_event(&self, event_type: PropertyGridEventTypes) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::PropertyGrid(EventData { event_type }),
        });
    }

    fn propose_value(&mut self, entry: usize, value: StoredValue) {
        self.clear_pending();
        self.pending = Some((entry, value));
        self.raise_grid_event(PropertyGridEventTypes::PropertyChanged(self.entries[entry].descriptor.id));
    }

    fn set_none(&mut self, entry: usize) -> bool {
        let descriptor = self.entries[entry].descriptor;
        if !descriptor.optional || descriptor.readonly || !self.is_enabled() {
            return false;
        }
        self.cancel_edit();
        if !matches!(self.entries[entry].value, StoredValue::None) {
            self.propose_value(entry, StoredValue::None);
        }
        true
    }

    fn toggle_none(&mut self, entry: usize) -> bool {
        let descriptor = self.entries[entry].descriptor;
        if !descriptor.optional || descriptor.readonly || !self.is_enabled() {
            return false;
        }
        if self.edit.as_ref().is_some_and(|session| session.entry == entry) {
            self.cancel_edit();
            return true;
        }
        self.cancel_edit();
        if !matches!(self.entries[entry].value, StoredValue::None) {
            self.propose_value(entry, StoredValue::None);
            return true;
        }
        let selected = self.rows.get(self.pos).copied() == Some(Row::Property(entry as u32));
        let edits_in_place = Editor::new(descriptor.kind).is_some_and(|editor| !editor.forward_key_trigger());
        if selected && edits_in_place && self.start_edit(EditTrigger::Toggle) {
            return true;
        }
        let value = StoredValue::default_for(descriptor.kind, &mut self.arena);
        self.propose_value(entry, value);
        true
    }

    fn value_right(&self) -> i32 {
        let width = self.size().width as i32;
        if self.flags.contains(Flags::ScrollBars) {
            width - 1
        } else {
            width
        }
    }

    fn none_icon_left(&self) -> Option<i32> {
        let left = self.value_right() - NONE_ICON_WIDTH;
        if left > self.separator_x() + 1 {
            Some(left)
        } else {
            None
        }
    }

    fn is_on_none_icon(&self, entry: usize, x: i32) -> bool {
        if !self.entries[entry].descriptor.optional {
            return false;
        }
        match self.none_icon_left() {
            Some(left) => x >= left && x < left + NONE_ICON_WIDTH,
            None => false,
        }
    }

    fn none_icon_at(&self, x: i32, y: i32) -> Option<usize> {
        let pos = self.mouse_pos_to_index(x, y)?;
        match self.rows[pos] {
            Row::Property(index) if self.is_on_none_icon(index as usize, x) => Some(index as usize),
            _ => None,
        }
    }

    fn clear_pending(&mut self) {
        if let Some((_, value)) = self.pending.take() {
            value.release(&mut self.arena);
        }
    }

    fn read_value(object: &dyn Properties, descriptor: &'static PropertyDescriptor, arena: &mut StringArena) -> StoredValue {
        let value = object.get(descriptor.id, PropertyValueBuilder::new(arena, descriptor)).map(|v| v.value);
        match value {
            None | Some(StoredValue::None) if descriptor.optional => StoredValue::None,
            Some(StoredValue::None) => StoredValue::default_for(descriptor.kind, arena),
            Some(value) if value.matches(descriptor.kind) => value,
            Some(value) => {
                debug_assert!(false, "property '{}' returned a value of a different kind", descriptor.name.as_str());
                value.release(arena);
                StoredValue::default_for(descriptor.kind, arena)
            }
            None => StoredValue::default_for(descriptor.kind, arena),
        }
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
        self.cancel_edit_if_hidden();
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
            self.cancel_edit_if_hidden();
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
        self.sync_editor_size();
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
        self.leave_edit_if_scrolled_out();
    }

    fn update_position(&mut self, new_pos: usize) {
        let len = self.rows.len();
        if len == 0 {
            self.pos = 0;
            self.top_view = 0;
            self.update_scrollbars();
            self.notify_selection();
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
        self.notify_selection();
    }

    fn notify_selection(&mut self) {
        let current = self.current_descriptor();
        let changed = match (self.selected, current) {
            (Some(old), Some(new)) => !std::ptr::eq(old, new),
            (None, None) => false,
            _ => true,
        };
        if changed {
            self.selected = current;
            if let Some(descriptor) = current {
                self.raise_grid_event(PropertyGridEventTypes::PropertySelected(descriptor.id));
            }
        }
    }

    fn move_scroll_to(&mut self, new_pos: usize) {
        if new_pos == self.top_view {
            return;
        }
        let max_value = self.rows.len().saturating_sub(self.visible_rows());
        self.top_view = new_pos.min(max_value);
        self.update_scrollbars();
        self.leave_edit_if_scrolled_out();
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

    fn process_key_pressed(&mut self, key: Key, character: char) -> bool {
        match key.value() {
            key!("Up") => self.update_position(self.pos.saturating_sub(1)),
            key!("Down") => self.update_position(self.pos.saturating_add(1)),
            key!("Ctrl+Alt+Up") => self.move_scroll_to(self.top_view.saturating_sub(1)),
            key!("Ctrl+Alt+Down") => self.move_scroll_to(self.top_view.saturating_add(1)),
            key!("Home") => self.update_position(0),
            key!("End") => self.update_position(self.rows.len()),
            key!("PageUp") => self.update_position(self.pos.saturating_sub(self.visible_rows())),
            key!("PageDown") => self.update_position(self.pos.saturating_add(self.visible_rows())),
            key!("Delete") => match self.rows.get(self.pos).copied() {
                Some(Row::Property(index)) => return self.set_none(index as usize),
                _ => return false,
            },
            key!("Space") | key!("Enter") => match self.rows.get(self.pos).copied() {
                Some(Row::Group(group_index)) => self.toggle_group(group_index),
                Some(Row::Property(_)) => {
                    if !self.start_edit(EditTrigger::Key(key, character)) {
                        return false;
                    }
                }
                None => return false,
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
                if self.hovered_fold_button.is_some() || self.hovered_separator || self.hovered_none_icon.is_some() {
                    self.hovered_fold_button = None;
                    self.hovered_separator = false;
                    self.hovered_none_icon = None;
                    true
                } else {
                    false
                }
            }
            MouseEvent::Over(point) => {
                let hovered = self.fold_button_at(point.x, point.y);
                let separator = self.is_on_separator(point.x, point.y);
                let none_icon = self.none_icon_at(point.x, point.y);
                if (hovered != self.hovered_fold_button) || (separator != self.hovered_separator) || (none_icon != self.hovered_none_icon) {
                    self.hovered_fold_button = hovered;
                    self.hovered_separator = separator;
                    self.hovered_none_icon = none_icon;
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
                let mut started = false;
                let mut toggled = false;
                if let Some(pos) = self.mouse_pos_to_index(ev.x, ev.y) {
                    self.update_position(pos);
                    match self.rows[pos] {
                        Row::Group(group_index) => {
                            if ev.x == 1 {
                                self.toggle_group(group_index);
                            }
                        }
                        Row::Property(index) => {
                            if self.is_on_none_icon(index as usize, ev.x) {
                                toggled = self.toggle_none(index as usize);
                            } else if ev.x > self.separator_x() {
                                started = self.start_edit(EditTrigger::Mouse(*event));
                            }
                        }
                    }
                }
                self.pressed_started_edit = if started { Some(Point::new(ev.x, ev.y)) } else { None };
                self.pressed_toggled_none = if toggled { Some(Point::new(ev.x, ev.y)) } else { None };
                true
            }
            MouseEvent::DoubleClick(ev) => {
                if self.is_on_separator(ev.x, ev.y) {
                    self.autoresize_name_column();
                    return true;
                }
                let pressed_started_edit = self.pressed_started_edit.take() == Some(Point::new(ev.x, ev.y));
                let pressed_toggled_none = self.pressed_toggled_none.take() == Some(Point::new(ev.x, ev.y));
                if let Some(pos) = self.mouse_pos_to_index(ev.x, ev.y) {
                    self.update_position(pos);
                    match self.rows[pos] {
                        Row::Group(group_index) => {
                            if ev.x != 1 {
                                self.toggle_group(group_index);
                            }
                        }
                        Row::Property(index) if self.is_on_none_icon(index as usize, ev.x) => {
                            if !pressed_toggled_none {
                                self.toggle_none(index as usize);
                            }
                        }
                        Row::Property(_) => {
                            if !pressed_started_edit && self.edit.is_none() {
                                self.start_edit(EditTrigger::Mouse(*event));
                            }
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
                } else if self.edit.is_some() {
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

    fn editor_rect(&self, session: &EditSession) -> Option<Rect> {
        let row = self.find_row(Row::Property(session.entry as u32))?;
        if row < self.top_view {
            return None;
        }
        let y = (row - self.top_view) as i32;
        if y >= self.visible_rows() as i32 {
            return None;
        }
        let right = match (session.ctx.prop.optional, self.none_icon_left()) {
            (true, Some(left)) => left,
            _ => self.size().width as i32,
        };
        let layout = session.editor.layout(session.ctx.prop);
        let min_width = if layout.prefered_hight > 1 { 1 } else { (layout.min_width as i32).max(1) };
        let mut left = self.separator_x() + 1;
        if right - left < min_width {
            left = (right - min_width).max(0);
        }
        Some(Rect::with_point_and_size(Point::new(left, y), Size::new((right - left).max(1) as u32, 1)))
    }

    fn editor_placement(&self, session: &EditSession) -> Option<EditorPlacement> {
        let header = self.editor_rect(session)?;
        let layout = session.editor.layout(session.ctx.prop);
        let none = EditorPlacement { header: Some(header), panel: None };
        if layout.prefered_hight <= 1 {
            return Some(none);
        }
        let y = header.top();
        let height = self.visible_rows() as i32;
        let width = self.size().width as i32;
        let panel_width = (layout.min_width as i32).max(header.width() as i32).min(width);
        let panel_height = (layout.prefered_hight as i32).min(height);
        if panel_height < layout.min_height as i32 {
            return Some(none);
        }
        let left = header.left().min(width - panel_width).max(0);
        let (top, covers_header) = if panel_height < height - y {
            (y + 1, false)
        } else if panel_height <= y {
            (y - panel_height, false)
        } else {
            (y.min(height - panel_height), true)
        };
        Some(EditorPlacement {
            header: if covers_header { None } else { Some(header) },
            panel: Some(Rect::with_point_and_size(Point::new(left, top), Size::new(panel_width as u32, panel_height as u32))),
        })
    }

    fn with_session<R>(&mut self, f: impl FnOnce(&mut EditSession, &mut StringArena) -> R) -> Option<R> {
        let mut session = self.edit.take()?;
        if let Some(placement) = self.editor_placement(&session) {
            if let Some(rect) = placement.header {
                if session.ctx.size != rect.size() {
                    session.ctx.size = rect.size();
                    session.editor.resize(rect.size());
                }
            }
            if session.ctx.panel != placement.panel {
                session.ctx.panel = placement.panel;
                session.editor.set_panel(placement.panel.map(|rect| rect.size()));
            }
        }
        let result = f(&mut session, &mut self.arena);
        self.edit = Some(session);
        Some(result)
    }

    fn start_edit(&mut self, trigger: EditTrigger) -> bool {
        let Some(Row::Property(index)) = self.rows.get(self.pos).copied() else {
            return false;
        };
        let index = index as usize;
        let descriptor = self.entries[index].descriptor;
        if descriptor.readonly {
            return false;
        }
        let Some(editor) = Editor::new(descriptor.kind) else {
            return false;
        };
        self.cancel_edit();
        let value = match self.entries[index].value {
            StoredValue::None => StoredValue::default_for(descriptor.kind, &mut self.arena),
            other => other.duplicate(&mut self.arena),
        };
        let forward = match trigger {
            EditTrigger::Key(..) => editor.forward_key_trigger(),
            EditTrigger::Mouse(_) => editor.forward_mouse_trigger(),
            EditTrigger::Toggle => false,
        };
        self.edit = Some(EditSession {
            editor,
            ctx: EditorContext {
                prop: descriptor,
                size: Size::new(1, 1),
                value,
                panel: None,
            },
            entry: index,
        });
        let _ = self.with_session(|session, arena| session.editor.init(&mut session.ctx, arena));
        if forward {
            let result = match trigger {
                EditTrigger::Key(key, character) => self.editor_key(key, character),
                EditTrigger::Mouse(event) => self.editor_mouse(&event, true),
                EditTrigger::Toggle => EditResult::Handled,
            };
            self.apply_edit_result(result);
        }
        true
    }

    fn editor_key(&mut self, key: Key, character: char) -> EditResult {
        self.with_session(|session, arena| session.editor.on_key_pressed(key, character, &mut session.ctx, arena))
            .unwrap_or(EditResult::Ignored)
    }

    fn editor_panel_mouse(&mut self, event: &MouseEvent) -> EditResult {
        self.with_session(|session, arena| session.editor.on_panel_mouse_event(event, &mut session.ctx, arena))
            .unwrap_or(EditResult::Ignored)
    }

    fn editor_mouse(&mut self, event: &MouseEvent, force: bool) -> EditResult {
        let Some(placement) = self.edit.as_ref().and_then(|session| self.editor_placement(session)) else {
            return EditResult::Ignored;
        };
        if let Some(panel) = placement.panel {
            let translate = |data: &MouseEventData| MouseEventData {
                x: data.x - panel.left(),
                y: data.y - panel.top(),
                ..*data
            };
            let result = match event {
                MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) if panel.contains(Point::new(data.x, data.y)) => {
                    let translated = match event {
                        MouseEvent::Pressed(_) => MouseEvent::Pressed(translate(data)),
                        _ => MouseEvent::DoubleClick(translate(data)),
                    };
                    let result = self.editor_panel_mouse(&translated);
                    return if result == EditResult::Ignored { EditResult::Handled } else { result };
                }
                MouseEvent::Over(point) if panel.contains(*point) => {
                    let translated = MouseEvent::Over(Point::new(point.x - panel.left(), point.y - panel.top()));
                    let result = self.editor_panel_mouse(&translated);
                    return if result == EditResult::Ignored { EditResult::Handled } else { result };
                }
                MouseEvent::Over(_) => {
                    let _ = self.editor_panel_mouse(&MouseEvent::Leave);
                    EditResult::Ignored
                }
                MouseEvent::Released(data) => self.editor_panel_mouse(&MouseEvent::Released(translate(data))),
                MouseEvent::Drag(data) => self.editor_panel_mouse(&MouseEvent::Drag(translate(data))),
                MouseEvent::Wheel(direction) => self.editor_panel_mouse(&MouseEvent::Wheel(*direction)),
                _ => EditResult::Ignored,
            };
            if result != EditResult::Ignored {
                return result;
            }
        }
        let Some(rect) = placement.header else {
            return EditResult::Ignored;
        };
        let translate = |data: &MouseEventData| MouseEventData {
            x: data.x - rect.left(),
            y: data.y - rect.top(),
            ..*data
        };
        let inside = |data: &MouseEventData| force || rect.contains(Point::new(data.x, data.y));
        let translated = match event {
            MouseEvent::Pressed(data) if inside(data) => MouseEvent::Pressed(translate(data)),
            MouseEvent::DoubleClick(data) if inside(data) => MouseEvent::DoubleClick(translate(data)),
            MouseEvent::Released(data) => MouseEvent::Released(translate(data)),
            MouseEvent::Drag(data) => MouseEvent::Drag(translate(data)),
            MouseEvent::Over(point) if rect.contains(*point) => {
                MouseEvent::Over(Point::new(point.x - rect.left(), point.y - rect.top()))
            }
            MouseEvent::Over(_) => {
                let _ = self.with_session(|session, arena| session.editor.on_mouse_event(&MouseEvent::Leave, &mut session.ctx, arena));
                return EditResult::Ignored;
            }
            MouseEvent::Wheel(direction) => MouseEvent::Wheel(*direction),
            _ => return EditResult::Ignored,
        };
        self.with_session(|session, arena| session.editor.on_mouse_event(&translated, &mut session.ctx, arena))
            .unwrap_or(EditResult::Ignored)
    }

    fn apply_edit_result(&mut self, result: EditResult) {
        match result {
            EditResult::Commit => {
                self.commit_edit();
            }
            EditResult::Cancel => self.cancel_edit(),
            EditResult::Handled | EditResult::Ignored => {}
        }
    }

    fn commit_edit(&mut self) -> bool {
        let Some(mut session) = self.edit.take() else {
            return false;
        };
        if let Err(message) = session.editor.commit(&mut session.ctx, &mut self.arena) {
            session.editor.cancel(&mut session.ctx, &mut self.arena);
            session.ctx.value.release(&mut self.arena);
            self.set_error(self.entries[session.entry].descriptor.id, &message);
            return true;
        }
        self.clear_pending();
        self.pending = Some((session.entry, session.ctx.value));
        self.raise_grid_event(PropertyGridEventTypes::PropertyChanged(self.entries[session.entry].descriptor.id));
        true
    }

    fn cancel_edit(&mut self) {
        if let Some(mut session) = self.edit.take() {
            session.editor.cancel(&mut session.ctx, &mut self.arena);
            session.ctx.value.release(&mut self.arena);
        }
    }

    fn sync_editor_size(&mut self) {
        let _ = self.with_session(|_, _| ());
    }

    fn clear_pressed_state(&mut self) {
        self.pressed_started_edit = None;
        self.pressed_toggled_none = None;
    }

    fn leave_edit(&mut self) {
        let commit = self.edit.as_ref().is_some_and(|session| session.editor.commit_on_leave());
        if !commit || !self.commit_edit() {
            self.cancel_edit();
        }
    }

    fn leave_edit_if_scrolled_out(&mut self) {
        if let Some(session) = &self.edit {
            let visible = self
                .find_row(Row::Property(session.entry as u32))
                .is_some_and(|row| row >= self.top_view && row < self.top_view + self.visible_rows());
            if !visible {
                self.leave_edit();
            }
        }
    }

    fn cancel_edit_if_hidden(&mut self) {
        if let Some(session) = &self.edit {
            if self.find_row(Row::Property(session.entry as u32)).is_none() {
                self.cancel_edit();
            }
        }
    }

    fn paint_editor(&self, surface: &mut Surface, theme: &Theme) {
        let Some(session) = &self.edit else {
            return;
        };
        let Some(placement) = self.editor_placement(session) else {
            return;
        };
        if let Some(rect) = placement.header {
            let mut ctx = session.ctx;
            ctx.size = rect.size();
            surface.set_relative_clip(rect.left(), rect.top(), rect.right(), rect.bottom());
            surface.set_origin(rect.left(), rect.top());
            session.editor.paint(surface, theme, &ctx, &self.arena);
            surface.reset_clip();
            surface.reset_origin();
        }
        if let Some(panel) = placement.panel {
            surface.set_relative_clip(panel.left(), panel.top(), panel.right(), panel.bottom());
            surface.set_origin(panel.left(), panel.top());
            session.editor.paint_panel(surface, theme, &session.ctx, &self.arena);
            surface.reset_clip();
            surface.reset_origin();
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

    fn paint_property(&self, entry: &PropertyEntry, y: i32, text: &mut String, surface: &mut Surface, theme: &Theme, attr: Option<CharAttribute>) {
        let separator = self.separator_x();
        let l = NAME_INDENT;
        let r = separator;
        if l < r {
            surface.set_relative_clip(l, y, r, y);
            surface.set_origin(l, y);
            let name_attr = if !self.is_enabled() || entry.descriptor.readonly {
                theme.text.inactive
            } else {
                attr.unwrap_or(theme.text.normal)
            };
            surface.write_string(0, 0, &entry.descriptor.name, name_attr, false);
        }
        let l = separator + 1;
        let icon = if entry.descriptor.optional { self.none_icon_left() } else { None };
        let r = icon.unwrap_or(self.value_right());
        if l < r {
            surface.set_relative_clip(l, y, r - 1, y);
            surface.set_origin(l, y);
            if self.error_id == Some(entry.descriptor.id) {
                surface.write_string(1, 0, &self.error, theme.text.error, false);
            } else {
                entry.value.paint(entry.descriptor, &self.arena, text, surface, theme, attr, self.is_enabled());
            }
        }
        surface.reset_clip();
        surface.reset_origin();
        self.paint_none_icon(entry, y, surface, theme);
    }

    fn is_none_icon_hovered(&self, entry: &PropertyEntry) -> bool {
        self.is_enabled()
            && !entry.descriptor.readonly
            && self.hovered_none_icon.is_some_and(|index| std::ptr::eq(&self.entries[index], entry))
    }

    fn paint_none_icon(&self, entry: &PropertyEntry, y: i32, surface: &mut Surface, theme: &Theme) {
        if !entry.descriptor.optional {
            return;
        }
        let Some(icon) = self.none_icon_left() else {
            return;
        };
        let is_none = matches!(entry.value, StoredValue::None);
        let glyph = if is_none { SpecialChar::CircleEmpty } else { SpecialChar::CircleFilled };
        if self.is_none_icon_hovered(entry) {
            let hover_attr = theme.button.regular.text.hovered;
            surface.fill_horizontal_line_with_size(icon, y, NONE_ICON_WIDTH as u32, Character::with_attributes(' ', hover_attr));
            surface.write_char(icon + 1, y, Character::with_attributes(glyph, hover_attr));
        } else {
            let editable = self.is_enabled() && !entry.descriptor.readonly;
            let icon_attr = if editable && !is_none { theme.symbol.checked } else { theme.text.inactive };
            surface.write_char(icon + 1, y, Character::with_attributes(glyph, icon_attr));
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
                if let Row::Property(index) = row {
                    let entry = &self.entries[index as usize];
                    if self.is_none_icon_hovered(entry) {
                        self.paint_none_icon(entry, y, surface, theme);
                    }
                }
            }
        }
    }
}

impl OnPaint for PropertyGrid {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        self.paint_rows(surface, theme, false);
        self.paint_separators(surface, theme);
        self.paint_rows(surface, theme, true);
        self.paint_editor(surface, theme);
        self.comp.paint(surface, theme, &self.base);
    }
}

impl OnKeyPressed for PropertyGrid {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        self.clear_pressed_state();
        self.clear_error();
        if self.edit.is_some() {
            let result = match self.editor_key(key, character) {
                EditResult::Ignored => match key.value() {
                    key!("Enter") => EditResult::Commit,
                    key!("Escape") => EditResult::Cancel,
                    _ => EditResult::Ignored,
                },
                other => other,
            };
            if result == EditResult::Ignored {
                self.leave_edit();
            } else {
                self.apply_edit_result(result);
                return EventProcessStatus::Processed;
            }
        }
        let resize_result = self.process_resize_key(key);
        if resize_result == Some(true) {
            return EventProcessStatus::Processed;
        }
        if self.comp.process_key_pressed(key, character) {
            self.filter_items();
            return EventProcessStatus::Processed;
        }
        if self.process_key_pressed(key, character) {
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
        if matches!(event, MouseEvent::Pressed(_)) {
            self.clear_pressed_state();
            self.clear_error();
        }
        if self.edit.is_some() && !self.mouse_capture {
            let result = self.editor_mouse(event, false);
            if result != EditResult::Ignored {
                self.apply_edit_result(result);
                return EventProcessStatus::Processed;
            }
        }
        if !self.mouse_capture && self.comp.process_mouse_event(event) {
            self.update_scroll_pos_from_scrollbars();
            return EventProcessStatus::Processed;
        }
        if let (Some(session), MouseEvent::Pressed(ev)) = (&self.edit, event) {
            if self.none_icon_at(ev.x, ev.y) != Some(session.entry) {
                self.leave_edit();
            }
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

impl OnFocus for PropertyGrid {
    fn on_lose_focus(&mut self) {
        self.clear_pressed_state();
        self.resize_mode = false;
        self.mouse_capture = false;
        self.leave_edit();
    }
}

impl OnResize for PropertyGrid {
    fn on_resize(&mut self, _old_size: Size, _new_size: Size) {
        self.update_position(self.pos);
        self.sync_editor_size();
    }
}

