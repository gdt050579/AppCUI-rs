use crate::graphics::{CharAttribute, Character, Size, Surface};
use crate::input::{Key, KeyModifier, MouseEvent};
use crate::system::RuntimeManager;
use crate::ui::common::traits::EventProcessStatus;
use super::{CharClass, TextFieldSelection};
use crate::utils::GlyphParser;
use appcui_proc_macro::key;
use EnumBitFlags::EnumBitFlags;

const MAX_UNDO_DEPTH: usize = 100;

#[EnumBitFlags(bits = 8)]
pub(crate) enum TextEditFlags {
    Readonly = 1,
    NoCopy = 2,
    IgnoreUpDown = 4,
    Undo = 8,
}

#[derive(Copy, Clone)]
struct Cursor {
    pos: usize,
    start: usize,
    end: usize,
}

#[derive(Copy, Clone)]
enum LastAction {
    None,
    AddChar(CharClass),
    Delete,
    Other,
}

struct Snapshot {
    text: String,
    cursor_pos: usize,
    selection: TextFieldSelection,
}

pub(crate) struct TextEditComponent {
    text: String,
    cursor: Cursor,
    selection: TextFieldSelection,
    size: Size,
    left_margin: u8,
    right_margin: u8,
    flags: TextEditFlags,
    char_filter: Option<fn(char) -> bool>,
    last_action: LastAction,
    drag_started: bool,
    version: u32,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
}

impl TextEditComponent {
    pub(crate) fn new(text: &str, flags: TextEditFlags) -> Self {
        Self::with_string(String::from(text), flags)
    }
 
    // pub(crate) fn with_char_filter(mut self, filter: fn(char) -> bool) -> Self {
    //     self.char_filter = Some(filter);
    //     self
    // }

    pub(crate) fn set_char_filter(&mut self, filter: Option<fn(char) -> bool>) {
        self.char_filter = filter;
    }

    #[inline(always)]
    fn accepts(&self, character: char) -> bool {
        match self.char_filter {
            Some(filter) => filter(character),
            None => true,
        }
    }

    pub(crate) fn with_string(text: String, flags: TextEditFlags) -> Self {
        Self {
            cursor: Cursor {
                pos: text.len(),
                start: 0,
                end: 0,
            },
            text,
            selection: TextFieldSelection::NONE,
            size: Size::new(1, 1),
            left_margin: 0,
            right_margin: 0,
            flags,
            char_filter: None,
            last_action: LastAction::None,
            drag_started: false,
            version: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[inline(always)]
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.cursor = Cursor { pos: 0, start: 0, end: 0 };
        self.selection = TextFieldSelection::NONE;
        self.last_action = LastAction::None;
        self.move_cursor_to(self.text.len(), false, true);
    }

    pub(crate) fn take_text(&mut self) -> String {
        self.version = self.version.wrapping_add(1);
        self.cursor = Cursor { pos: 0, start: 0, end: 0 };
        self.selection = TextFieldSelection::NONE;
        self.last_action = LastAction::None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        std::mem::take(&mut self.text)
    }

    #[inline(always)]
    pub(crate) fn text_version(&self) -> u32 {
        self.version
    }

    #[inline(always)]
    pub(crate) fn is_readonly(&self) -> bool {
        self.flags.contains(TextEditFlags::Readonly)
    }

    // pub(crate) fn set_readonly(&mut self, readonly: bool) {
    //     if readonly {
    //         self.flags |= TextEditFlags::Readonly;
    //     } else {
    //         self.flags.remove(TextEditFlags::Readonly);
    //     }
    // }

    // #[inline(always)]
    // pub(crate) fn size(&self) -> Size {
    //     self.size
    // }

    pub(crate) fn with_margins(mut self, left: u8, right: u8) -> Self {
        self.left_margin = left;
        self.right_margin = right;
        self
    }

    pub(crate) fn set_margins(&mut self, left: u8, right: u8) {
        self.left_margin = left;
        self.right_margin = right;
        self.set_size(self.size);
    }

    pub(crate) fn set_size(&mut self, size: Size) {
        self.size = size;
        self.cursor.end = self.text.next_pos(self.cursor.start, (self.text_width() as usize) * (size.height as usize));
        self.update_scroll_view(false);
    }

    #[inline(always)]
    fn text_width(&self) -> u32 {
        self.size.width.saturating_sub(self.left_margin as u32 + self.right_margin as u32)
    }

    pub(crate) fn select_all(&mut self) {
        self.last_action = LastAction::None;
        self.selection = TextFieldSelection::NONE;
        self.selection.update(0, self.text.len());
        self.move_cursor_to(self.text.len(), true, false);
    }

    #[inline(always)]
    fn visible_glyphs(&self) -> usize {
        ((self.text_width() as usize) * (self.size.height as usize)).max(1)
    }

    fn update_scroll_view(&mut self, force_end_update: bool) {
        let visible = self.visible_glyphs();
        if (self.cursor.pos >= self.cursor.start) && (self.cursor.pos < self.cursor.end) {
            if force_end_update {
                self.cursor.end = self.text.next_pos(self.cursor.start, visible);
            }
            return;
        }
        if self.cursor.pos < self.cursor.start {
            self.cursor.start = self.cursor.pos;
            self.cursor.end = self.text.next_pos(self.cursor.pos, visible);
        } else {
            self.cursor.start = self.text.previous_pos(self.cursor.pos, visible - 1);
            self.cursor.end = self.cursor.pos;
        }
    }

    fn move_cursor_with(&mut self, no_of_glyphs: i32, select: bool) {
        let new_pos = if no_of_glyphs >= 0 {
            self.text.next_pos(self.cursor.pos, no_of_glyphs as usize)
        } else {
            self.text.previous_pos(self.cursor.pos, (-no_of_glyphs) as usize)
        };
        self.move_cursor_to(new_pos, select, false);
    }

    fn move_cursor_to(&mut self, new_offset: usize, select: bool, force_end_update: bool) {
        let current_pos = self.cursor.pos;
        self.cursor.pos = new_offset.min(self.text.len());
        self.update_scroll_view(force_end_update);
        if select {
            self.selection.update(current_pos, self.cursor.pos);
        } else {
            self.selection = TextFieldSelection::NONE;
        }
    }

    fn move_to_next_word(&mut self, select: bool) {
        if let Some(char_class) = self.text.glyph(self.cursor.pos).map(|c| CharClass::from(c.0)) {
            let mut pos = self.cursor.pos;
            let mut new_char_class = char_class;
            while let Some((c, size)) = self.text.glyph(pos) {
                if CharClass::from(c) != char_class {
                    new_char_class = CharClass::from(c);
                    break;
                }
                pos += size as usize;
            }
            if (new_char_class != char_class) && (new_char_class == CharClass::Space) {
                while let Some((c, size)) = self.text.glyph(pos) {
                    if CharClass::from(c) != new_char_class {
                        break;
                    }
                    pos += size as usize;
                }
            }
            pos = pos.min(self.text.len());
            self.move_cursor_to(pos, select, false);
        }
    }

    fn move_to_previous_word(&mut self, select: bool) {
        if let Some(char_class) = self.text.previous_glyph(self.cursor.pos).map(|c| CharClass::from(c.0)) {
            let mut pos = self.cursor.pos;
            let mut new_char_class = char_class;
            while let Some((c, size)) = self.text.previous_glyph(pos) {
                if CharClass::from(c) != char_class {
                    new_char_class = CharClass::from(c);
                    break;
                }
                if size as usize <= pos {
                    pos -= size as usize;
                } else {
                    pos = 0;
                    break;
                }
            }
            if (new_char_class != char_class) && (char_class == CharClass::Space) {
                while let Some((c, size)) = self.text.previous_glyph(pos) {
                    if CharClass::from(c) != new_char_class {
                        break;
                    }
                    if size as usize <= pos {
                        pos -= size as usize;
                    } else {
                        pos = 0;
                        break;
                    }
                }
            }
            self.move_cursor_to(pos, select, false);
        }
    }

    fn push_snapshot_with_limit(stack: &mut Vec<Snapshot>, snapshot: Snapshot) {
        if stack.len() >= MAX_UNDO_DEPTH {
            stack.remove(0);
        }
        stack.push(snapshot);
    }

    fn make_snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text.clone(),
            cursor_pos: self.cursor.pos,
            selection: self.selection,
        }
    }

    fn push_undo(&mut self) {
        if self.flags.contains(TextEditFlags::Undo) {
            let snapshot = self.make_snapshot();
            Self::push_snapshot_with_limit(&mut self.undo_stack, snapshot);
            self.redo_stack.clear();
        }
    }

    fn restore_snapshot(&mut self, snapshot: Snapshot) {
        self.text = snapshot.text;
        self.last_action = LastAction::None;
        self.cursor.pos = snapshot.cursor_pos.min(self.text.len());
        self.selection = snapshot.selection;
        self.update_scroll_view(true);
        self.version = self.version.wrapping_add(1);
    }

    pub(crate) fn undo(&mut self) {
        let current = self.make_snapshot();
        if let Some(snapshot) = self.undo_stack.pop() {
            Self::push_snapshot_with_limit(&mut self.redo_stack, current);
            self.restore_snapshot(snapshot);
        }
    }

    pub(crate) fn redo(&mut self) {
        let current = self.make_snapshot();
        if let Some(snapshot) = self.redo_stack.pop() {
            Self::push_snapshot_with_limit(&mut self.undo_stack, current);
            self.restore_snapshot(snapshot);
        }
    }

    fn copy_text(&self) {
        if !self.selection.is_empty() && !self.flags.contains(TextEditFlags::NoCopy) {
            RuntimeManager::get()
                .backend_mut()
                .set_clipboard_text(&self.text[self.selection.start..self.selection.end]);
        }
    }

    fn paste_text(&mut self) -> bool {
        let had_selection = !self.selection.is_empty();
        let clipboard_text = RuntimeManager::get().backend().clipboard_text();
        let has_clipboard_text = clipboard_text.as_ref().map(|txt| !txt.is_empty()).unwrap_or(false);
        if !(had_selection || has_clipboard_text) {
            return false;
        }
        if let Some(txt) = &clipboard_text {
            if !txt.chars().all(|c| self.accepts(c)) {
                return false;
            }
        }
        self.push_undo();
        let mut text_was_modified = false;
        if had_selection {
            text_was_modified = self.remove_selection();
        }
        if let Some(txt) = clipboard_text {
            self.text.insert_str(self.cursor.pos, &txt);
            text_was_modified |= !txt.is_empty();
            self.move_cursor_to(self.cursor.pos + txt.len(), false, true);
        }
        text_was_modified
    }

    fn cut_text(&mut self) -> bool {
        if self.selection.is_empty() || self.flags.contains(TextEditFlags::NoCopy) {
            return false;
        }
        self.push_undo();
        RuntimeManager::get()
            .backend_mut()
            .set_clipboard_text(&self.text[self.selection.start..self.selection.end]);
        self.remove_selection()
    }

    fn convert_selection_or_word(&mut self, callback: fn(text: &str) -> String) -> bool {
        if self.selection.is_empty() {
            self.select_word(self.cursor.pos);
        }
        if self.selection.is_empty() {
            return false;
        }
        self.push_undo();
        let s = callback(&self.text[self.selection.start..self.selection.end]);
        let text_changed = s != self.text[self.selection.start..self.selection.end];
        self.text.replace_range(self.selection.start..self.selection.end, &s);
        let start = self.selection.start;
        let count = s.count_glyphs();
        self.selection = TextFieldSelection::NONE;
        self.cursor.pos = start;
        self.move_cursor_with(count as i32, true);
        text_changed
    }

    fn remove_selection(&mut self) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        let new_pos = self.selection.start;
        self.text.replace_range(self.selection.start..self.selection.end, "");
        self.selection = TextFieldSelection::NONE;
        self.move_cursor_to(new_pos, false, true);
        true
    }

    fn delete_selection(&mut self) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.push_undo();
        self.remove_selection()
    }

    fn delete_current_character(&mut self) -> bool {
        if !self.selection.is_empty() {
            return self.delete_selection();
        }
        let next_pos = self.text.next_pos(self.cursor.pos, 1);
        if self.cursor.pos < next_pos {
            self.push_undo();
            self.text.replace_range(self.cursor.pos..next_pos, "");
            self.update_scroll_view(true);
            return true;
        }
        false
    }

    fn delete_previous_character(&mut self) -> bool {
        if !self.selection.is_empty() {
            return self.delete_selection();
        }
        let prev_pos = self.text.previous_pos(self.cursor.pos, 1);
        if prev_pos < self.cursor.pos {
            self.push_undo();
            let end_pos = self.cursor.pos;
            self.text.replace_range(prev_pos..end_pos, "");
            self.move_cursor_to(prev_pos, false, true);
            return true;
        }
        false
    }

    fn add_char(&mut self, character: char) {
        let char_class = CharClass::from(character);
        let can_coalesce = self.selection.is_empty() && matches!(self.last_action, LastAction::AddChar(prev_class) if prev_class == char_class);
        if !can_coalesce {
            self.push_undo();
        }
        self.remove_selection();
        self.text.insert(self.cursor.pos, character);
        self.move_cursor_with(1, false);
    }

    fn select_word(&mut self, offset: usize) {
        if let Some((start, end)) = self.text.word_range(offset, |c| CharClass::from(c) == CharClass::Word) {
            self.selection = TextFieldSelection::NONE;
            self.move_cursor_to(start, false, true);
            self.move_cursor_to(end, true, true);
        }
    }

    fn mouse_pos_to_glyph_offset(&self, x: i32, y: i32, within: bool) -> Option<usize> {
        let left = self.left_margin as i32;
        let w = self.text_width() as i32;
        if within && ((x < left) || (x >= left + w) || (y < 0) || (y >= self.size.height as i32)) {
            return None;
        }
        let glyphs_count = (x - left) + y * w;
        Some(match glyphs_count.cmp(&0) {
            std::cmp::Ordering::Less => self.text.previous_pos(self.cursor.start, (-glyphs_count) as usize),
            std::cmp::Ordering::Equal => self.cursor.start,
            std::cmp::Ordering::Greater => self.text.next_pos(self.cursor.start, glyphs_count as usize),
        })
    }

    fn record_change(&mut self, changed: bool, action: LastAction) {
        if changed {
            self.last_action = action;
            self.version = self.version.wrapping_add(1);
        }
    }

    pub(crate) fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        let select = key.modifier.contains(KeyModifier::Shift);
        let readonly = self.is_readonly();
        match key.value() {
            key!("Left") | key!("Shift+Left") => {
                self.last_action = LastAction::None;
                self.move_cursor_with(-1, select);
                return EventProcessStatus::Processed;
            }
            key!("Right") | key!("Shift+Right") => {
                self.last_action = LastAction::None;
                self.move_cursor_with(1, select);
                return EventProcessStatus::Processed;
            }
            key!("Up") | key!("Shift+Up") => {
                if self.flags.contains(TextEditFlags::IgnoreUpDown) {
                    return EventProcessStatus::Ignored;
                }
                self.last_action = LastAction::None;
                self.move_cursor_with(-(self.text_width() as i32), select);
                return EventProcessStatus::Processed;
            }
            key!("Down") | key!("Shift+Down") => {
                if self.flags.contains(TextEditFlags::IgnoreUpDown) {
                    return EventProcessStatus::Ignored;
                }
                self.last_action = LastAction::None;
                self.move_cursor_with(self.text_width() as i32, select);
                return EventProcessStatus::Processed;
            }
            key!("Home") | key!("Shift+Home") => {
                self.last_action = LastAction::None;
                self.move_cursor_to(0, select, false);
                return EventProcessStatus::Processed;
            }
            key!("End") | key!("Shift+End") => {
                self.last_action = LastAction::None;
                self.move_cursor_to(self.text.len(), select, false);
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Left") | key!("Ctrl+Shift+Left") => {
                self.last_action = LastAction::None;
                self.move_to_previous_word(select);
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Right") | key!("Ctrl+Shift+Right") => {
                self.last_action = LastAction::None;
                self.move_to_next_word(select);
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+C") | key!("Ctrl+Insert") => {
                self.copy_text();
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+X") | key!("Shift+Del") => {
                if !readonly {
                    let changed = self.cut_text();
                    self.record_change(changed, LastAction::Delete);
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+V") | key!("Shift+Insert") => {
                if !readonly {
                    let changed = self.paste_text();
                    self.record_change(changed, LastAction::Other);
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Shift+U") => {
                if !readonly {
                    let changed = self.convert_selection_or_word(|s| s.to_uppercase());
                    self.record_change(changed, LastAction::Other);
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+U") => {
                if !readonly {
                    let changed = self.convert_selection_or_word(|s| s.to_lowercase());
                    self.record_change(changed, LastAction::Other);
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+A") => {
                self.select_all();
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Z") => {
                if self.flags.contains(TextEditFlags::Undo) {
                    self.undo();
                    return EventProcessStatus::Processed;
                }
            }
            key!("Ctrl+Y") | key!("Ctrl+Shift+Z") => {
                if self.flags.contains(TextEditFlags::Undo) {
                    self.redo();
                    return EventProcessStatus::Processed;
                }
            }
            key!("Delete") => {
                if !readonly {
                    let changed = self.delete_current_character();
                    self.record_change(changed, LastAction::Delete);
                }
                return EventProcessStatus::Processed;
            }
            key!("Back") => {
                if !readonly {
                    let changed = self.delete_previous_character();
                    self.record_change(changed, LastAction::Delete);
                }
                return EventProcessStatus::Processed;
            }
            _ => {}
        }
        if (character as u32) > 0 {
            if !readonly && self.accepts(character) {
                self.add_char(character);
                self.record_change(true, LastAction::AddChar(CharClass::from(character)));
            }
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }

    pub(crate) fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        match event {
            MouseEvent::Enter | MouseEvent::Leave => {
                self.last_action = LastAction::None;
                self.drag_started = false;
                EventProcessStatus::Processed
            }
            MouseEvent::Over(_) => EventProcessStatus::Ignored,
            MouseEvent::Pressed(data) => {
                if let Some(new_pos) = self.mouse_pos_to_glyph_offset(data.x, data.y, true) {
                    self.last_action = LastAction::None;
                    self.move_cursor_to(new_pos, false, false);
                    self.drag_started = true;
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Released(_) => {
                self.last_action = LastAction::None;
                self.drag_started = false;
                EventProcessStatus::Processed
            }
            MouseEvent::DoubleClick(data) => {
                if let Some(ofs) = self.mouse_pos_to_glyph_offset(data.x, data.y, true) {
                    self.last_action = LastAction::None;
                    self.select_word(ofs);
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Drag(data) => {
                if self.drag_started {
                    if let Some(new_pos) = self.mouse_pos_to_glyph_offset(data.x, data.y, false) {
                        self.last_action = LastAction::None;
                        self.move_cursor_to(new_pos, true, true);
                    }
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(_) => EventProcessStatus::Ignored,
        }
    }

    pub(crate) fn paint(&self, surface: &mut Surface, attr: CharAttribute, selected_attr: CharAttribute, show_cursor: bool) {
        let left = self.left_margin as i32;
        let right = left + self.text_width() as i32;
        let h = self.size.height as i32;
        let mut count = self.text_width() * self.size.height;
        if count == 0 {
            return;
        }
        let mut pos = self.cursor.start;
        let mut x = left;
        let mut y = 0;
        let mut ch = Character::with_attributes(' ', attr);
        let mut ch_selected = Character::with_attributes(' ', selected_attr);
        while let Some((code, glyph_size)) = self.text.glyph(pos) {
            if show_cursor && self.selection.contains(pos) {
                ch_selected.code = code;
                surface.write_char(x, y, ch_selected);
            } else {
                ch.code = code;
                surface.write_char(x, y, ch);
            }
            if show_cursor && (pos == self.cursor.pos) {
                surface.set_cursor(x, y);
            }
            x += 1;
            if x >= right {
                x = left;
                y += 1;
            }
            pos += glyph_size as usize;
            count -= 1;
            if count == 0 {
                break;
            }
        }
        if show_cursor && (pos == self.cursor.pos) {
            if (y == h) && (x == left) {
                surface.set_cursor(right, h - 1);
            } else {
                surface.set_cursor(x, y);
            }
        }
    }
}
