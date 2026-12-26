use super::{
    events::{EventData, TextFieldEventsType},
    CharClass, Flags, Selection,
};
use crate::prelude::*;
use crate::ui::components::TextEditComponent;

#[allow(dead_code)]
const MAX_UNDO_DEPTH: usize = 100;

#[allow(dead_code)]
#[derive(Copy, Clone)]
enum LastAction {
    None,
    AddChar(CharClass),
    Delete,
    Other,
}

#[allow(dead_code)]
#[derive(Clone)]
struct TextSnapshot {
    glyphs: String,
    cursor_pos: usize,
    selection: Selection,
}

#[CustomControl(overwrite=OnPaint+OnKeyPressed+OnMouseEvent+OnResize+OnFocus, internal=true)]
/// A single-line text input with selection, clipboard, and undo support.
///
/// `TextField` lets the user type, select, and edit text. Optional validation and other
/// behavior are controlled by [`Flags`]. Changes can raise text-changed events.
pub struct TextField {
    edit: TextEditComponent,
    glyphs: String,
    drag_started: bool,
    flags: Flags,
    undo_stack: Vec<TextSnapshot>,
    redo_stack: Vec<TextSnapshot>,
    last_action: LastAction,
}
impl TextField {
    /// Creates a new TextField control with the specified text, layout and flags.
    /// The flags can be a combination of the following values:
    /// * `Flags::Readonly` - if set, the text field will be readonly
    /// * `Flags::ProcessEnter` - if set, the text field will process the Enter key and raise an event
    /// * `Flags::DisableAutoSelectOnFocus` - if set, the text field will not select all text when it gets focus
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut textfield = TextField::new("Hello World",
    ///                                    layout!("x:1,y:1,w:20,h:1"),
    ///                                    textfield::Flags::None);
    /// ```
    pub fn new(text: &str, layout: Layout, flags: Flags) -> Self {
        let mut obj = Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            edit: TextEditComponent::new(text),
            glyphs: String::from(text),
            drag_started: false,
            flags,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_action: LastAction::None,
        };
        obj.set_size_bounds(3, 1, u16::MAX, u16::MAX);
        obj
    }

    /// Returns **true** if the TextField control is readonly, **false** otherwise.
    #[inline(always)]
    pub fn is_readonly(&self) -> bool {
        self.flags.contains(Flags::Readonly)
    }

    /// Returns the text of the TextField control.
    #[inline(always)]
    pub fn text(&self) -> &str {
        &self.glyphs
    }

    /// Sets the text of the TextField control.
    #[inline(always)]
    pub fn set_text(&mut self, text: &str) {
        self.glyphs.clear();
        self.glyphs.push_str(text);
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_action = LastAction::None;
        let visible = self.visible_glyphs();
        self.edit.reset(&self.glyphs, visible);
    }

    fn visible_glyphs_for(size: Size) -> usize {
        (if size.width > 2 {
            ((size.width as usize) - 2) * (size.height as usize)
        } else {
            0
        })
        .max(1)
    }

    #[inline(always)]
    fn visible_glyphs(&self) -> usize {
        Self::visible_glyphs_for(self.size())
    }

    fn move_cursor_with(&mut self, no_of_glyphs: i32, select: bool) {
        let visible = self.visible_glyphs();
        self.edit.move_cursor_with(&self.glyphs, visible, no_of_glyphs, select);
    }

    fn move_cursor_to(&mut self, new_offset: usize, select: bool, force_end_update: bool) {
        let visible = self.visible_glyphs();
        self.edit.move_cursor_to(&self.glyphs, visible, new_offset, select, force_end_update);
    }

    fn push_snapshot(undo_stack: &mut Vec<TextSnapshot>, redo_stack: &mut Vec<TextSnapshot>, glyphs: &str, cursor_pos: usize, selection: Selection) {
        Self::push_snapshot_with_limit(
            undo_stack,
            TextSnapshot {
                glyphs: glyphs.to_string(),
                cursor_pos,
                selection,
            },
        );
        redo_stack.clear();
    }

    fn edit_with_history<R>(&mut self, op: impl FnOnce(&mut TextEditComponent, &mut String, usize, &mut dyn FnMut(&str, usize, Selection)) -> R) -> R {
        let visible = self.visible_glyphs();
        let undo_stack = &mut self.undo_stack;
        let redo_stack = &mut self.redo_stack;
        let mut before_change = |glyphs: &str, cursor_pos: usize, selection: Selection| {
            Self::push_snapshot(undo_stack, redo_stack, glyphs, cursor_pos, selection);
        };
        op(&mut self.edit, &mut self.glyphs, visible, &mut before_change)
    }

    fn copy_text(&mut self) {
        self.edit.copy(&self.glyphs);
    }
    // true if the text was changed, false otherwise
    fn paste_text(&mut self) -> bool {
        if self.is_readonly() {
            return false;
        }
        let text_was_modified = self.edit_with_history(|edit, glyphs, visible, before| edit.paste(glyphs, visible, before));
        if text_was_modified {
            self.last_action = LastAction::Other;
        }
        text_was_modified
    }
    // true if the text was changed, false otherwise
    fn cut_text(&mut self) -> bool {
        if self.is_readonly() {
            return false;
        }
        let result = self.edit_with_history(|edit, glyphs, visible, before| edit.cut(glyphs, visible, before));
        if result {
            self.last_action = LastAction::Delete;
        }
        result
    }
    // true if the text was changed, false otherwise
    fn convert_selection_or_word(&mut self, callback: fn(text: &str) -> String) -> bool {
        if self.is_readonly() {
            return false;
        }
        let text_changed =
            self.edit_with_history(|edit, glyphs, visible, before| edit.convert_selection_or_word(glyphs, visible, callback, before));
        if text_changed {
            self.last_action = LastAction::Other;
        }
        text_changed
    }

    fn move_to_next_word(&mut self, select: bool) {
        let visible = self.visible_glyphs();
        self.edit.move_to_next_word(&self.glyphs, visible, select);
    }

    fn move_to_previous_word(&mut self, select: bool) {
        let visible = self.visible_glyphs();
        self.edit.move_to_previous_word(&self.glyphs, visible, select);
    }

    fn select_all(&mut self) {
        self.last_action = LastAction::None;
        let visible = self.visible_glyphs();
        self.edit.select_all(&self.glyphs, visible);
    }
    // true if the text was changed, false otherwise
    fn delete_current_character(&mut self) -> bool {
        if self.is_readonly() {
            return false;
        }
        let result = self.edit_with_history(|edit, glyphs, visible, before| edit.delete_current_character(glyphs, visible, before));
        if result {
            self.last_action = LastAction::Delete;
        }
        result
    }
    // true if the text was changed, false otherwise
    fn delete_previous_character(&mut self) -> bool {
        if self.is_readonly() {
            return false;
        }
        let result = self.edit_with_history(|edit, glyphs, visible, before| edit.delete_previous_character(glyphs, visible, before));
        if result {
            self.last_action = LastAction::Delete;
        }
        result
    }
    fn add_char(&mut self, character: char) -> bool {
        if self.is_readonly() {
            return false;
        }
        let char_class = CharClass::from(character);
        let can_coalesce =
            self.edit.selection().is_empty() && matches!(self.last_action, LastAction::AddChar(prev_class) if prev_class == char_class);
        let visible = self.visible_glyphs();
        let undo_stack = &mut self.undo_stack;
        let redo_stack = &mut self.redo_stack;
        let mut before_change = |glyphs: &str, cursor_pos: usize, selection: Selection| {
            if !can_coalesce {
                Self::push_snapshot(undo_stack, redo_stack, glyphs, cursor_pos, selection);
            }
        };
        self.edit.add_char(&mut self.glyphs, visible, character, &mut before_change);
        self.last_action = LastAction::AddChar(char_class);
        true
    }
    fn select_word(&mut self, offset: usize) {
        let visible = self.visible_glyphs();
        self.edit.select_word(&self.glyphs, visible, offset);
    }
    fn mouse_pos_to_glyph_offset(&self, x: i32, y: i32, within_control: bool) -> Option<usize> {
        let sz = self.size();
        let w = sz.width as i32;
        let h = sz.height as i32;
        if within_control && ((x < 1) || (x >= w - 1) || (y < 0) || (y >= h)) {
            return None;
        }
        let glyphs_count = (x - 1) + y * (w - 2);
        Some(self.edit.offset_from_view(&self.glyphs, glyphs_count))
    }
    fn make_snapshot(&self) -> TextSnapshot {
        TextSnapshot {
            glyphs: self.glyphs.clone(),
            cursor_pos: self.edit.cursor_pos(),
            selection: self.edit.selection(),
        }
    }
    fn push_snapshot_with_limit(stack: &mut Vec<TextSnapshot>, snapshot: TextSnapshot) {
        if stack.len() >= MAX_UNDO_DEPTH {
            stack.remove(0);
        }
        stack.push(snapshot);
    }
    fn restore_snapshot(&mut self, snapshot: TextSnapshot, notify: bool) {
        self.glyphs = snapshot.glyphs;
        let visible = self.visible_glyphs();
        self.edit.restore(&self.glyphs, visible, snapshot.cursor_pos, snapshot.selection);
        if notify {
            self.notify_text_changed();
        }
    }
    /// Reverts the most recent text mutation, if history is available.
    ///
    /// Undo restores text, cursor position and selection to the previous snapshot.
    /// If there is no undo entry, this method has no effect.
    pub fn undo(&mut self) {
        let current = self.make_snapshot();
        if let Some(snapshot) = self.undo_stack.pop() {
            Self::push_snapshot_with_limit(&mut self.redo_stack, current);
            self.last_action = LastAction::None;
            self.restore_snapshot(snapshot, true);
        }
    }
    /// Re-applies the most recently undone text mutation, if redo history is available.
    ///
    /// Redo restores text, cursor position and selection to the snapshot that was
    /// previously reverted by [`TextField::undo`]. If there is no redo entry, this
    /// method has no effect.
    pub fn redo(&mut self) {
        let current = self.make_snapshot();
        if let Some(snapshot) = self.redo_stack.pop() {
            Self::push_snapshot_with_limit(&mut self.undo_stack, current);
            self.last_action = LastAction::None;
            self.restore_snapshot(snapshot, true);
        }
    }

    fn notify_text_changed(&mut self) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::TextField(EventData {
                evtype: TextFieldEventsType::OnTextChanged,
            }),
        });
    }
}
impl OnResize for TextField {
    fn on_resize(&mut self, _old_size: Size, new_size: Size) {
        let visible_chars = if new_size.width > 2 {
            ((new_size.width - 2) as usize) * (new_size.height as usize)
        } else {
            0
        };
        self.edit.resize(&self.glyphs, visible_chars);
    }
}
impl OnPaint for TextField {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let attr = match () {
            _ if !self.is_enabled() => theme.editor.inactive,
            _ if self.has_focus() => theme.editor.focused,
            _ if self.is_mouse_over() => theme.editor.hovered,
            _ => theme.editor.normal,
        };
        surface.clear(Character::with_attributes(' ', attr));
        // paint
        let show_cursor = self.has_focus();
        let sz = self.size();
        let w = (sz.width - 1) as i32;
        let mut count = (sz.width - 2) * sz.height;
        let mut pos = self.edit.view_start();
        let selection = self.edit.selection();
        let cursor_pos = self.edit.cursor_pos();
        let mut x = 1;
        let mut y = 0;
        let mut ch = Character::with_attributes(' ', attr);
        let mut ch_selected = Character::with_attributes(' ', theme.editor.pressed_or_selected);
        while let Some((code, glyph_size)) = self.glyphs.glyph(pos) {
            if (show_cursor) && selection.contains(pos) {
                ch_selected.code = code;
                surface.write_char(x, y, ch_selected);
            } else {
                ch.code = code;
                surface.write_char(x, y, ch);
            }
            if show_cursor && (pos == cursor_pos) {
                surface.set_cursor(x, y);
            }
            x += 1;
            if x >= w {
                x = 1;
                y += 1;
            }
            pos += glyph_size as usize;
            count -= 1;
            if count == 0 {
                break;
            }
        }
        // if it is the last char
        if show_cursor && (pos == cursor_pos) {
            // if the cursor is located on the fist line outside the view --> put it on the last char but on previous line
            if (y == sz.height as i32) && (x == 1) {
                surface.set_cursor(sz.width as i32 - 1, sz.height as i32 - 1);
            } else {
                surface.set_cursor(x, y);
            }
        }
    }
}
impl OnKeyPressed for TextField {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        match key.value() {
            key!("Left") | key!("Shift+Left") => {
                self.last_action = LastAction::None;
                self.move_cursor_with(-1, key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            key!("Right") | key!("Shift+Right") => {
                self.last_action = LastAction::None;
                self.move_cursor_with(1, key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            key!("Up") | key!("Shift+Up") => {
                self.last_action = LastAction::None;
                self.move_cursor_with(-((self.size().width as i32) - 2), key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            key!("Down") | key!("Shift+Down") => {
                self.last_action = LastAction::None;
                self.move_cursor_with((self.size().width as i32) - 2, key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            key!("Home") | key!("Shift+Home") => {
                self.last_action = LastAction::None;
                self.move_cursor_to(0, key.modifier.contains(KeyModifier::Shift), false);
                return EventProcessStatus::Processed;
            }
            key!("End") | key!("Shift+End") => {
                self.last_action = LastAction::None;
                self.move_cursor_to(self.glyphs.len(), key.modifier.contains(KeyModifier::Shift), false);
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Left") | key!("Ctrl+Shift+Left") => {
                self.last_action = LastAction::None;
                self.move_to_previous_word(key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Right") | key!("Ctrl+Shift+Right") => {
                self.last_action = LastAction::None;
                self.move_to_next_word(key.modifier.contains(KeyModifier::Shift));
                return EventProcessStatus::Processed;
            }
            // clipboard
            key!("Ctrl+C") | key!("Ctrl+Insert") => {
                self.copy_text();
                return EventProcessStatus::Processed;
            }
            // start checking if the text was changed
            key!("Ctrl+X") | key!("Shift+Del") => {
                if self.cut_text() {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+V") | key!("Shift+Insert") => {
                if self.paste_text() {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Shift+U") => {
                if self.convert_selection_or_word(|s| s.to_uppercase()) {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+U") => {
                if self.convert_selection_or_word(|s| s.to_lowercase()) {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+A") => {
                self.select_all();
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Z") => {
                self.undo();
                return EventProcessStatus::Processed;
            }
            key!("Ctrl+Y") | key!("Ctrl+Shift+Z") => {
                self.redo();
                return EventProcessStatus::Processed;
            }
            key!("Delete") => {
                if self.delete_current_character() {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Back") => {
                if self.delete_previous_character() {
                    self.notify_text_changed();
                }
                return EventProcessStatus::Processed;
            }
            key!("Enter") => {
                if self.flags.contains(Flags::ProcessEnter) {
                    self.raise_event(ControlEvent {
                        emitter: self.handle,
                        receiver: self.event_processor,
                        data: ControlEventData::TextField(EventData {
                            evtype: TextFieldEventsType::OnValidate,
                        }),
                    });
                    return EventProcessStatus::Processed;
                }
            }

            _ => {}
        }
        if (character as u32) > 0 {
            if self.add_char(character) {
                self.notify_text_changed();
            }
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}
impl OnFocus for TextField {
    fn on_focus(&mut self) {
        if !self.flags.contains(Flags::DisableAutoSelectOnFocus) {
            self.select_all();
        }
    }
}
impl OnMouseEvent for TextField {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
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
}
