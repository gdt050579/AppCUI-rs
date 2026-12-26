use crate::system::RuntimeManager;
use crate::ui::textfield::selection::Selection;
use crate::ui::textfield::CharClass;
use crate::utils::GlyphParser;

#[derive(Copy, Clone)]
struct Cursor {
    pos: usize,
    start: usize,
    end: usize,
}

pub(crate) struct TextEditComponent {
    cursor: Cursor,
    selection: Selection,
}

impl TextEditComponent {
    pub(crate) fn new(text: &str) -> Self {
        Self {
            cursor: Cursor {
                pos: text.len(),
                start: 0,
                end: 0,
            },
            selection: Selection::NONE,
        }
    }

    #[inline(always)]
    pub(crate) fn cursor_pos(&self) -> usize {
        self.cursor.pos
    }

    #[inline(always)]
    pub(crate) fn view_start(&self) -> usize {
        self.cursor.start
    }

    #[inline(always)]
    pub(crate) fn selection(&self) -> Selection {
        self.selection
    }

    pub(crate) fn reset(&mut self, text: &str, visible: usize) {
        self.cursor = Cursor { pos: 0, start: 0, end: 0 };
        self.selection = Selection::NONE;
        self.move_cursor_to(text, visible, text.len(), false, true);
    }

    pub(crate) fn restore(&mut self, text: &str, visible: usize, cursor_pos: usize, selection: Selection) {
        self.cursor.pos = cursor_pos.min(text.len());
        self.selection = selection;
        self.update_scroll_view(text, visible, true);
    }

    pub(crate) fn resize(&mut self, text: &str, visible: usize) {
        self.cursor.end = text.next_pos(self.cursor.start, visible);
        self.update_scroll_view(text, visible, false);
    }

    fn update_scroll_view(&mut self, text: &str, visible: usize, force_end_update: bool) {
        if (self.cursor.pos >= self.cursor.start) && (self.cursor.pos < self.cursor.end) {
            if force_end_update {
                self.cursor.end = text.next_pos(self.cursor.start, visible);
            }
            return;
        }
        let visible = visible.max(1);
        if self.cursor.pos < self.cursor.start {
            self.cursor.start = self.cursor.pos;
            self.cursor.end = text.next_pos(self.cursor.pos, visible);
        } else {
            self.cursor.start = text.previous_pos(self.cursor.pos, visible - 1);
            self.cursor.end = self.cursor.pos;
        }
    }

    pub(crate) fn move_cursor_with(&mut self, text: &str, visible: usize, no_of_glyphs: i32, select: bool) {
        let new_pos = if no_of_glyphs >= 0 {
            text.next_pos(self.cursor.pos, no_of_glyphs as usize)
        } else {
            text.previous_pos(self.cursor.pos, (-no_of_glyphs) as usize)
        };
        self.move_cursor_to(text, visible, new_pos, select, false);
    }

    pub(crate) fn move_cursor_to(&mut self, text: &str, visible: usize, new_offset: usize, select: bool, force_end_update: bool) {
        let current_pos = self.cursor.pos;
        self.cursor.pos = new_offset.min(text.len());
        self.update_scroll_view(text, visible, force_end_update);
        if select {
            self.selection.update(current_pos, self.cursor.pos);
        } else {
            self.selection = Selection::NONE;
        }
    }

    pub(crate) fn move_to_next_word(&mut self, text: &str, visible: usize, select: bool) {
        if let Some(char_class) = text.glyph(self.cursor.pos).map(|c| CharClass::from(c.0)) {
            let mut pos = self.cursor.pos;
            let mut new_char_class = char_class;
            while let Some((c, size)) = text.glyph(pos) {
                if CharClass::from(c) != char_class {
                    new_char_class = CharClass::from(c);
                    break;
                }
                pos += size as usize;
            }
            if (new_char_class != char_class) && (new_char_class == CharClass::Space) {
                while let Some((c, size)) = text.glyph(pos) {
                    if CharClass::from(c) != new_char_class {
                        break;
                    }
                    pos += size as usize;
                }
            }
            pos = pos.min(text.len());
            self.move_cursor_to(text, visible, pos, select, false);
        }
    }

    pub(crate) fn move_to_previous_word(&mut self, text: &str, visible: usize, select: bool) {
        if let Some(char_class) = text.previous_glyph(self.cursor.pos).map(|c| CharClass::from(c.0)) {
            let mut pos = self.cursor.pos;
            let mut new_char_class = char_class;
            while let Some((c, size)) = text.previous_glyph(pos) {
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
                while let Some((c, size)) = text.previous_glyph(pos) {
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
            self.move_cursor_to(text, visible, pos, select, false);
        }
    }

    pub(crate) fn copy(&self, text: &str) {
        if !self.selection.is_empty() {
            RuntimeManager::get()
                .backend_mut()
                .set_clipboard_text(&text[self.selection.start..self.selection.end]);
        }
    }

    pub(crate) fn paste(&mut self, text: &mut String, visible: usize, before_change: &mut dyn FnMut(&str, usize, Selection)) -> bool {
        let had_selection = !self.selection.is_empty();
        let clipboard_text = RuntimeManager::get().backend().clipboard_text();
        let has_clipboard_text = clipboard_text.as_ref().map(|txt| !txt.is_empty()).unwrap_or(false);
        if !(had_selection || has_clipboard_text) {
            return false;
        }
        before_change(text, self.cursor.pos, self.selection);
        let mut text_was_modified = false;
        if had_selection {
            text_was_modified = self.remove_selection(text, visible);
        }
        if let Some(txt) = clipboard_text {
            text.insert_str(self.cursor.pos, &txt);
            text_was_modified |= !txt.is_empty();
            self.move_cursor_to(text, visible, self.cursor.pos + txt.len(), false, true);
        }
        text_was_modified
    }

    pub(crate) fn cut(&mut self, text: &mut String, visible: usize, before_change: &mut dyn FnMut(&str, usize, Selection)) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        before_change(text, self.cursor.pos, self.selection);
        RuntimeManager::get()
            .backend_mut()
            .set_clipboard_text(&text[self.selection.start..self.selection.end]);
        self.remove_selection(text, visible)
    }

    pub(crate) fn convert_selection_or_word(
        &mut self,
        text: &mut String,
        visible: usize,
        callback: fn(text: &str) -> String,
        before_change: &mut dyn FnMut(&str, usize, Selection),
    ) -> bool {
        if self.selection.is_empty() {
            self.select_word(text, visible, self.cursor.pos);
        }
        if self.selection.is_empty() {
            return false;
        }
        before_change(text, self.cursor.pos, self.selection);
        let s = callback(&text[self.selection.start..self.selection.end]);
        let text_changed = s != text[self.selection.start..self.selection.end];
        text.replace_range(self.selection.start..self.selection.end, &s);
        let start = self.selection.start;
        let count = s.count_glyphs();
        self.selection = Selection::NONE;
        self.cursor.pos = start;
        self.move_cursor_with(text, visible, count as i32, true);
        text_changed
    }

    pub(crate) fn select_all(&mut self, text: &str, visible: usize) {
        self.selection = Selection::NONE;
        self.selection.update(0, text.len());
        self.move_cursor_to(text, visible, text.len(), true, false);
    }

    pub(crate) fn delete_selection(&mut self, text: &mut String, visible: usize, before_change: &mut dyn FnMut(&str, usize, Selection)) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        before_change(text, self.cursor.pos, self.selection);
        self.remove_selection(text, visible)
    }

    fn remove_selection(&mut self, text: &mut String, visible: usize) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        let new_pos = self.selection.start;
        text.replace_range(self.selection.start..self.selection.end, "");
        self.selection = Selection::NONE;
        self.move_cursor_to(text, visible, new_pos, false, true);
        true
    }

    pub(crate) fn delete_current_character(&mut self, text: &mut String, visible: usize, before_change: &mut dyn FnMut(&str, usize, Selection)) -> bool {
        if !self.selection.is_empty() {
            return self.delete_selection(text, visible, before_change);
        }
        let next_pos = text.next_pos(self.cursor.pos, 1);
        if self.cursor.pos < next_pos {
            before_change(text, self.cursor.pos, self.selection);
            text.replace_range(self.cursor.pos..next_pos, "");
            self.update_scroll_view(text, visible, true);
            return true;
        }
        false
    }

    pub(crate) fn delete_previous_character(&mut self, text: &mut String, visible: usize, before_change: &mut dyn FnMut(&str, usize, Selection)) -> bool {
        if !self.selection.is_empty() {
            return self.delete_selection(text, visible, before_change);
        }
        let prev_pos = text.previous_pos(self.cursor.pos, 1);
        if prev_pos < self.cursor.pos {
            before_change(text, self.cursor.pos, self.selection);
            let end_pos = self.cursor.pos;
            text.replace_range(prev_pos..end_pos, "");
            self.move_cursor_to(text, visible, prev_pos, false, true);
            return true;
        }
        false
    }

    pub(crate) fn add_char(&mut self, text: &mut String, visible: usize, character: char, before_change: &mut dyn FnMut(&str, usize, Selection)) {
        before_change(text, self.cursor.pos, self.selection);
        self.remove_selection(text, visible);
        text.insert(self.cursor.pos, character);
        self.move_cursor_with(text, visible, 1, false);
    }

    pub(crate) fn select_word(&mut self, text: &str, visible: usize, offset: usize) {
        if let Some((start, end)) = text.word_range(offset, |c| CharClass::from(c) == CharClass::Word) {
            self.selection = Selection::NONE;
            self.move_cursor_to(text, visible, start, false, true);
            self.move_cursor_to(text, visible, end, true, true);
        }
    }

    pub(crate) fn offset_from_view(&self, text: &str, glyphs_count: i32) -> usize {
        match glyphs_count.cmp(&0) {
            std::cmp::Ordering::Less => text.previous_pos(self.cursor.start, (-glyphs_count) as usize),
            std::cmp::Ordering::Equal => self.cursor.start,
            std::cmp::Ordering::Greater => text.next_pos(self.cursor.start, glyphs_count as usize),
        }
    }
}
