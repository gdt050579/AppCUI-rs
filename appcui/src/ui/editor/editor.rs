use super::document::{EditKind, History};
use super::events::*;
use super::popup::{InfoBox, ListColors, Suggestions, LIST_ROWS};
use super::shortcuts::{Command, Shortcuts};
use super::{CharClass, Document, Flags, Fold, Line, LineCharIndex, Selection, ViewPort, VisualRowRef};
use crate::prelude::*;
use crate::system::Clipboard;
use std::time::{Duration, Instant};

const WHEEL_SCROLL_ROWS: i32 = 3;
const TRIPLE_CLICK_TIME: Duration = Duration::from_millis(500);
const GUIDE_SEARCH_LINES: u32 = 64;

#[derive(Default)]
struct MarginSize {
    line_number_width: u8,
    line_number_x: u8,
    fold_marker_x: Option<u8>,
    width: u8,
    visible: bool,
}

#[derive(Copy, Clone, PartialEq)]
struct Cursor {
    /// Absolute char index in document.
    pos: usize,
    /// Sticky visual column for vertical movement. Tracks user intent across short lines.
    sticky_col: u32,
    selection: Selection,
}

impl Cursor {
    const fn new(pos: usize) -> Self {
        Self {
            pos,
            sticky_col: 0,
            selection: Selection::NONE,
        }
    }
}

/// On-screen location of the primary caret (the only one shown by the terminal cursor).
#[derive(Default)]
struct CursorView {
    /// Visual column on screen (post-wrap, post-horizontal-scroll). 0-based from text area left edge.
    column: u32,
    /// Logical document line.
    line: u32,
    /// Visual row within the logical line (0 when wrap off).
    row_in_line: u32,
    visible: bool,
}

#[derive(Copy, Clone)]
enum Motion {
    Left,
    Right,
    Rows(i32),
    WordLeft,
    WordRight,
    RowStart,
    RowEnd,
    DocStart,
    DocEnd,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum MouseDrag {
    None,
    Chars,
    Lines { start: usize, end: usize },
}

pub struct Caret {
    pub column: u32,
    pub line: u32,
    pub pos: usize,
}

#[CustomControl(overwrite=OnPaint+OnKeyPressed+OnMouseEvent+OnResize+OnFocus, internal=true)]
pub struct Editor {
    document: Document,
    tab_align: i32,
    /// Top logical line in the viewport.
    start_line: u32,
    /// Horizontal scroll in cells. Always 0 when wrap is on.
    horizontal_scroll: u32,
    cursors: Vec<Cursor>,
    primary: usize,
    cursor_view: CursorView,
    flags: Flags,
    margin: MarginSize,
    view: ViewPort,
    scrollbars: ScrollBars,
    scratch_line: Line,
    mouse_drag: MouseDrag,
    /// Last mouse position during a drag: the wheel event has no coordinates.
    drag_pos: (i32, i32),
    last_double_click: Option<(Instant, i32, i32)>,
    overwrite: bool,
    shortcuts: Shortcuts,
    line_comment: String,
    block_comment: (String, String),
    history: History<(Vec<Cursor>, usize)>,
    info: Option<InfoBox>,
    suggestions: Option<Suggestions>,
}

impl Editor {
    pub fn new(text: &str, layout: Layout, flags: Flags) -> Self {
        let mut editor = Self {
            base: ControlBase::with_status_flags(
                layout,
                StatusFlags::Visible
                    | StatusFlags::Enabled
                    | StatusFlags::AcceptInput
                    | if flags.contains(Flags::ScrollBars) {
                        StatusFlags::IncreaseBottomMarginOnFocus | StatusFlags::IncreaseRightMarginOnFocus
                    } else {
                        StatusFlags::None
                    },
            ),
            document: Document::new(""),
            tab_align: 4,
            start_line: 0,
            horizontal_scroll: 0,
            cursors: vec![Cursor::new(0)],
            primary: 0,
            cursor_view: CursorView::default(),
            flags,
            margin: MarginSize::default(),
            view: ViewPort::new(16),
            scrollbars: ScrollBars::new(flags.contains(Flags::ScrollBars)),
            scratch_line: Line::new(64),
            mouse_drag: MouseDrag::None,
            drag_pos: (0, 0),
            last_double_click: None,
            overwrite: false,
            shortcuts: Shortcuts::new(),
            line_comment: String::from("//"),
            block_comment: (String::from("/*"), String::from("*/")),
            history: History::new(1000),
            info: None,
            suggestions: None,
        };
        editor.view.set_wrap_indent(flags.contains(Flags::WrapIndent));
        editor.set_text(text);
        editor
    }

    pub fn set_text(&mut self, text: &str) {
        self.document = Document::new(text);
        self.history.clear();
        self.close_popups();
        self.keep_only_primary();
        self.update_margin();
        self.view.reset();
        self.goto_position(0, false);
        self.update_view();
    }

    pub fn set_word_wrap(&mut self, enabled: bool) {
        if self.view.is_word_wrap_enabled() != enabled {
            self.view.set_wrap_enabled(enabled);
            self.primary_cursor_mut().sticky_col = 0;
            if enabled {
                self.horizontal_scroll = 0;
            }
            self.update_view();
            // Re-anchor cursor to keep it visible after the layout change.
            let pos = self.primary_cursor().pos;
            self.goto_position(pos, false);
            self.refresh_sticky_cols();
        }
    }

    pub fn set_wrap_indent(&mut self, enabled: bool) {
        if self.view.is_wrap_indent_enabled() == enabled {
            return;
        }
        if enabled {
            self.flags.set(Flags::WrapIndent);
        } else {
            self.flags.remove(Flags::WrapIndent);
        }
        self.view.set_wrap_indent(enabled);
        if self.view.is_word_wrap_enabled() {
            self.update_view();
            let pos = self.primary_cursor().pos;
            self.goto_position(pos, false);
            self.refresh_sticky_cols();
        }
    }

    pub fn set_shortcut(&mut self, command: Command, keys: &str) -> bool {
        self.shortcuts.set(command, keys)
    }

    pub fn shortcut(&self, command: Command) -> String {
        self.shortcuts.get(command)
    }

    pub fn reset_shortcuts(&mut self) {
        self.shortcuts.reset();
    }

    pub fn shortcut_commands() -> impl Iterator<Item = Command> {
        Shortcuts::commands()
    }

    pub fn set_line_comment(&mut self, prefix: &str) {
        self.line_comment = prefix.to_string();
    }

    pub fn set_undo_limit(&mut self, limit: usize) {
        self.history.set_limit(limit);
    }

    pub fn undo(&mut self) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let Some(step) = self.history.take_undo() else {
            return;
        };
        let pos = self.document.undo(&step.changes);
        (self.cursors, self.primary) = step.before.clone();
        self.history.push_redo(step);
        self.after_history(pos);
    }

    pub fn redo(&mut self) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let Some(step) = self.history.take_redo() else {
            return;
        };
        let pos = self.document.redo(&step.changes);
        (self.cursors, self.primary) = step.after.clone();
        self.history.push_undo(step);
        self.after_history(pos);
    }

    fn after_history(&mut self, pos: usize) {
        let max = self.document.chars_count();
        self.map_carets(|p| p.min(max));
        let line = self.document.position_to_line(pos);
        self.after_edit(line, u32::MAX);
    }

    fn carets_state(&self) -> (Vec<Cursor>, usize) {
        (self.cursors.clone(), self.primary)
    }

    fn record_history(&mut self, before: (Vec<Cursor>, usize), kind: EditKind) {
        let changes = self.document.take_changes();
        let after = self.carets_state();
        self.history.record(changes, before, after, kind);
    }

    pub fn show_info(&mut self, text: &str) {
        self.suggestions = None;
        self.info = InfoBox::new(text);
    }

    pub fn hide_info(&mut self) {
        self.info = None;
    }

    pub fn is_info_visible(&self) -> bool {
        self.info.is_some()
    }

    pub fn show_suggestions(&mut self, items: &[&str]) {
        self.open_suggestions(items.iter().map(|item| (item.to_string(), item.to_string())).collect());
    }

    pub fn show_suggestions_with_values(&mut self, items: &[(&str, &str)]) {
        self.open_suggestions(items.iter().map(|(item, value)| (item.to_string(), value.to_string())).collect());
    }

    pub fn hide_suggestions(&mut self) {
        self.suggestions = None;
    }

    pub fn is_suggestions_visible(&self) -> bool {
        self.suggestions.is_some()
    }

    fn close_popups(&mut self) {
        self.info = None;
        self.suggestions = None;
    }

    fn open_suggestions(&mut self, items: Vec<(String, String)>) {
        self.suggestions = None;
        self.info = None;
        let caret = self.primary_cursor();
        if items.is_empty() || self.flags.contains(Flags::ReadOnly) || self.cursors.len() != 1 || !caret.selection.is_empty() {
            return;
        }
        let pos = caret.pos;
        let mut start = pos;
        let mut iter = self.document.chars_iter(pos);
        while let Some(c) = iter.prev() {
            if CharClass::from(c) != CharClass::Word {
                break;
            }
            start -= 1;
        }
        self.suggestions = Some(Suggestions::new(items, start, pos));
        self.refresh_suggestions();
    }

    fn refresh_suggestions(&mut self) {
        let Some((start, origin)) = self.suggestions.as_ref().map(|s| (s.start(), s.origin())) else {
            return;
        };
        let caret = self.primary_cursor();
        let pos = caret.pos;
        let valid = self.cursors.len() == 1
            && caret.selection.is_empty()
            && (pos > start || pos == origin)
            && pos <= self.document.chars_count()
            && self
                .document
                .chars_iter(start)
                .take(pos - start)
                .all(|c| CharClass::from(c) == CharClass::Word);
        if !valid {
            self.suggestions = None;
            return;
        }
        let prefix = self.line_text(start, pos);
        if !self.suggestions.as_mut().is_some_and(|s| s.filter(&prefix)) {
            self.suggestions = None;
        }
    }

    fn accept_suggestion(&mut self) {
        let Some(suggestions) = self.suggestions.take() else {
            return;
        };
        let Some(value) = suggestions.selected_value().map(str::to_string) else {
            return;
        };
        let start = suggestions.start();
        let end = self.primary_cursor().pos;
        if self.flags.contains(Flags::ReadOnly) || end < start {
            return;
        }
        let before = self.carets_state();
        self.document.replace(start, end, &value);
        let cursor = self.primary_cursor_mut();
        cursor.pos = start + value.chars().count();
        cursor.selection.clear();
        let line = self.document.position_to_line(start);
        self.after_edit(line, if value.contains(['\n', '\r']) { u32::MAX } else { line });
        self.record_history(before, EditKind::Other);
    }

    fn popup_area(&self) -> Size {
        Size::new(self.size().width, self.view.size().height)
    }

    fn caret_anchor(&self) -> Option<(i32, i32)> {
        if !self.cursor_view.visible {
            return None;
        }
        let y = self.cursor_screen_y();
        if y < 0 || y >= self.view.size().height as i32 {
            return None;
        }
        let x = if self.margin.visible { self.margin.width as i32 } else { 0 };
        Some((x + self.cursor_view.column as i32, y))
    }

    fn info_rect(&self) -> Option<Rect> {
        let (x, y) = self.caret_anchor()?;
        self.info.as_ref()?.rect(x, y, self.popup_area())
    }

    fn suggestions_rect(&self) -> Option<Rect> {
        let suggestions = self.suggestions.as_ref()?;
        let (x, y) = self.caret_anchor()?;
        let typed = self.primary_cursor().pos.saturating_sub(suggestions.start()) as i32;
        suggestions.rect(x - typed - 2, y, self.popup_area())
    }

    fn move_suggestion(&mut self, delta: i32) {
        let rect = self.suggestions_rect();
        if let Some(suggestions) = self.suggestions.as_mut() {
            suggestions.move_by(delta);
            if let Some(rect) = rect {
                suggestions.scroll_into_view(rect);
            }
        }
    }

    fn on_popup_key(&mut self, key: Key) -> Option<EventProcessStatus> {
        let had_info = self.info.take().is_some();
        if self.suggestions.is_some() {
            match key.value() {
                key!("Escape") => self.suggestions = None,
                key!("Up") => self.move_suggestion(-1),
                key!("Down") => self.move_suggestion(1),
                key!("PageUp") => self.move_suggestion(-(LIST_ROWS as i32)),
                key!("PageDown") => self.move_suggestion(LIST_ROWS as i32),
                key!("Enter") | key!("Tab") => self.accept_suggestion(),
                _ => return None,
            }
            return Some(EventProcessStatus::Processed);
        }
        (had_info && key.value() == key!("Escape")).then_some(EventProcessStatus::Processed)
    }

    fn on_popup_mouse(&mut self, event: &MouseEvent) -> Option<EventProcessStatus> {
        match event {
            MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) | MouseEvent::Wheel(_) => self.info = None,
            _ => {}
        }
        let rect = self.suggestions_rect()?;
        match event {
            MouseEvent::Pressed(data) if rect.contains(Point::new(data.x, data.y)) => {
                let index = self.suggestions.as_ref().and_then(|s| s.item_at(rect, data.x, data.y));
                if let Some(index) = index {
                    if let Some(suggestions) = self.suggestions.as_mut() {
                        suggestions.select(index, rect);
                    }
                    self.accept_suggestion();
                }
                Some(EventProcessStatus::Processed)
            }
            MouseEvent::DoubleClick(data) | MouseEvent::Drag(data) if rect.contains(Point::new(data.x, data.y)) => {
                Some(EventProcessStatus::Processed)
            }
            MouseEvent::Pressed(_) => {
                self.suggestions = None;
                None
            }
            MouseEvent::Over(point) => {
                let suggestions = self.suggestions.as_mut()?;
                let index = suggestions.item_at(rect, point.x, point.y)?;
                suggestions.select(index, rect).then_some(EventProcessStatus::Processed)
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.move_suggestion(-1);
                Some(EventProcessStatus::Processed)
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.move_suggestion(1);
                Some(EventProcessStatus::Processed)
            }
            _ => None,
        }
    }

    pub fn set_block_comment(&mut self, open: &str, close: &str) {
        self.block_comment = (open.to_string(), close.to_string());
    }

    /// Returns the current caret position
    #[inline(always)]
    pub fn caret(&self) -> Caret {
        Caret {
            column: self.cursor_view.column,
            line: self.cursor_view.line,
            pos: self.primary_cursor().pos,
        }
    }
    #[inline(always)]
    pub fn carets_count(&self) -> usize {
        self.cursors.len()
    }
    /// Returns the number of lines of the document that is opened in the editor
    #[inline(always)]
    pub fn lines_count(&self) -> usize {
        self.document.lines_count()
    }

    #[inline(always)]
    fn primary_cursor(&self) -> &Cursor {
        &self.cursors[self.primary]
    }

    #[inline(always)]
    fn primary_cursor_mut(&mut self) -> &mut Cursor {
        &mut self.cursors[self.primary]
    }

    fn update_margin(&mut self) {
        if self.flags.contains(Flags::ShowLineNumbers) {
            let cnt = self.document.lines_count();
            self.margin.line_number_width = if cnt == 0 { 1 } else { (cnt.ilog10() + 1) as u8 };
        } else {
            self.margin.line_number_width = 0;
        }
        let width = self.margin.line_number_width;
        let numbers = if width > 0 { width + 1 } else { 0 };
        if self.flags.contains(Flags::ShowFoldMarkers) {
            self.margin.fold_marker_x = Some(numbers);
            self.margin.width = numbers + 2;
        } else {
            self.margin.fold_marker_x = None;
            self.margin.width = if width > 0 { width + 2 } else { 0 };
        }
        self.margin.line_number_x = if width > 0 { 1 } else { 0 };
        self.margin.visible = self.margin.width > 0;
    }

    fn ensure_line_is_cached(&mut self, line_index: u32) {
        if !self.view.contains_line(line_index) {
            if line_index < self.view.first_line() {
                self.start_line = line_index;
            } else if line_index > self.view.last_line() {
                let h = self.view.size().height.saturating_sub(1);
                self.start_line = self.document.folds().previous_visible_nth_line(line_index, h);
            }
            self.view.set_start_visual_row(0);
            self.update_view();
        }
    }

    /// Scroll vertically so that (line_index, row_in_line) is visible.
    /// Only relevant when wrap is on; otherwise `ensure_line_is_cached` is enough.
    fn ensure_visual_row_visible(&mut self, line_index: u32, row_in_line: u32) {
        if !self.view.is_word_wrap_enabled() {
            return;
        }
        // First make sure the logical line is cached.
        self.ensure_line_is_cached(line_index);

        let height = self.view.size().height;
        if height == 0 {
            return;
        }

        // Compute the screen y for this (line, row_in_line) given current scroll.
        let Some(screen_y) = self.visual_screen_y(line_index, row_in_line) else {
            return;
        };

        if screen_y < 0 {
            // Target is above the top: scroll up by adjusting start_visual_row, then start_line.
            let mut deficit = (-screen_y) as u32;
            let mut svr = self.view.start_visual_row();
            // First consume start_visual_row of the top line.
            if svr >= deficit {
                self.view.set_start_visual_row(svr - deficit);
                return;
            }
            deficit -= svr;
            // Then walk upward through logical lines.
            let mut ln = self.start_line;
            while deficit > 0 && ln > 0 {
                let prev = self.document.folds().previous_visible_nth_line(ln, 1);
                if prev == ln {
                    break;
                }
                ln = prev;
                let rows = self.line_visual_row_count(ln);
                if rows >= deficit {
                    svr = rows - deficit;
                    deficit = 0;
                } else {
                    deficit -= rows;
                    svr = 0;
                }
            }
            self.start_line = ln;
            self.update_view();
            self.view.set_start_visual_row(svr);
        } else if screen_y >= height as i32 {
            // Target is below the bottom: scroll down by one visual row at a time
            // until target_screen_y < height. Cheap because we usually need few steps.
            let mut overflow = (screen_y as u32) - height + 1;
            while overflow > 0 && self.viewport_row_down() {
                overflow -= 1;
            }
        }
    }

    fn line_visual_row_count(&self, line_number: u32) -> u32 {
        // If the line is cached, use the cached value; otherwise assume 1.
        // Lines we scroll through are cached as we go, so this stays consistent.
        self.view.cached_visual_row_count(line_number).unwrap_or(1)
    }

    /// Screen y (relative to viewport top) for a (line, row_in_line). May be negative or >= height.
    fn visual_screen_y(&self, line_number: u32, row_in_line: u32) -> Option<i32> {
        if line_number < self.start_line {
            // Not cached; the caller (ensure_visual_row_visible) handles this.
            // Return a negative sentinel based on a rough estimate.
            return Some(-((self.start_line - line_number) as i32));
        }
        Some(self.rows_above(line_number)? + row_in_line as i32)
    }

    fn rows_above(&self, line_number: u32) -> Option<i32> {
        let idx = self.view.line_number_to_index(line_number)?;
        let rows: u32 = (0..idx).map(|i| self.view.line_at(i).visual_row_count()).sum();
        Some(rows as i32 - self.view.start_visual_row() as i32)
    }

    fn goto_position(&mut self, position: usize, select: bool) {
        let new_pos = position.min(self.document.chars_count());
        let cursor = self.primary_cursor_mut();
        if select {
            cursor.selection.update(cursor.pos, new_pos);
        } else {
            cursor.selection.clear();
        }
        cursor.pos = new_pos;
        self.follow_primary();
    }

    fn follow_primary(&mut self) {
        self.reveal_carets();
        let pos_info = self.document.char_to_pos_info(self.primary_cursor().pos);
        self.ensure_line_is_cached(pos_info.line_index);

        self.cursor_view.line = pos_info.line_index;

        if !self.view.contains_line(pos_info.line_index) {
            self.cursor_view.visible = false;
            return;
        }

        if self.view.is_word_wrap_enabled() {
            // Wrap mode: compute visual position, scroll partway into line if needed.
            let Some(vp) = self.view.visual_pos(pos_info.line_index, pos_info.line_char_index) else {
                self.cursor_view.visible = false;
                return;
            };
            self.cursor_view.row_in_line = vp.row;
            self.ensure_visual_row_visible(pos_info.line_index, vp.row);
            // Recompute screen y after scroll adjustments.
            self.cursor_view.column = vp.col_in_row;
            self.cursor_view.visible = true;
        } else {
            // No wrap: horizontal scroll, single row per line.
            self.cursor_view.row_in_line = 0;
            let Some(x_offset) = self.view.unwrapped_col(pos_info.line_index, pos_info.line_char_index) else {
                self.cursor_view.column = 0;
                self.cursor_view.visible = false;
                return;
            };
            let w = self.view.size().width;
            if w > 0 {
                if x_offset < self.horizontal_scroll {
                    self.horizontal_scroll = x_offset;
                }
                if x_offset >= self.horizontal_scroll + w {
                    self.horizontal_scroll = (x_offset + 1).saturating_sub(w);
                }
            }
            self.cursor_view.column = x_offset.saturating_sub(self.horizontal_scroll);
            self.cursor_view.visible = true;
        }

        // Update sticky column on any horizontal-aware operation.
        // Callers that want to *preserve* sticky (vertical movement) save+restore around the call.
        self.primary_cursor_mut().sticky_col = self.cursor_view.column + self.horizontal_scroll;
        // update the scrollbars
        self.scrollbars
            .update(self.view.max_columns() as u64, self.document.lines_count() as u64, self.size());
        self.scrollbars.set_indexes(self.horizontal_scroll as u64, self.start_line as u64);
    }

    /// Refresh on-screen cursor state after viewport-only scroll (Ctrl+Up/Down, mouse wheel).
    /// Document position is unchanged; visibility and screen column are updated.
    fn sync_cursor_visibility(&mut self) {
        if !self.view.contains_line(self.cursor_view.line) {
            self.cursor_view.visible = false;
            return;
        }

        let height = self.view.size().height as i32;
        let screen_y = self.cursor_screen_y();
        if screen_y < 0 || screen_y >= height {
            self.cursor_view.visible = false;
            return;
        }

        let pos_info = self.document.char_to_pos_info(self.primary_cursor().pos);

        if self.view.is_word_wrap_enabled() {
            let Some(vp) = self.view.visual_pos(pos_info.line_index, pos_info.line_char_index) else {
                self.cursor_view.visible = false;
                return;
            };
            self.cursor_view.row_in_line = vp.row;
            self.cursor_view.column = vp.col_in_row;
            self.cursor_view.visible = true;
        } else {
            self.cursor_view.row_in_line = 0;
            let Some(x_offset) = self.view.unwrapped_col(pos_info.line_index, pos_info.line_char_index) else {
                self.cursor_view.visible = false;
                return;
            };
            let w = self.view.size().width;
            if w > 0 && (x_offset < self.horizontal_scroll || x_offset >= self.horizontal_scroll + w) {
                self.cursor_view.visible = false;
                return;
            }
            self.cursor_view.column = x_offset.saturating_sub(self.horizontal_scroll);
            self.cursor_view.visible = true;
        }
    }

    fn line_layout(&mut self, line: u32) -> &Line {
        if let Some(idx) = self.view.line_number_to_index(line) {
            return self.view.line_at(idx);
        }
        let attr = self.theme().editor.normal;
        self.scratch_line.update(line, &self.document, attr, self.tab_align as u32);
        if self.view.is_word_wrap_enabled() {
            self.scratch_line
                .update_wrap_points(self.view.size().width, self.view.is_wrap_indent_enabled());
        }
        &self.scratch_line
    }

    fn sticky_col_of(&mut self, pos: usize) -> u32 {
        let info = self.document.char_to_pos_info(pos);
        let wrap = self.view.is_word_wrap_enabled();
        let line = self.line_layout(info.line_index);
        if wrap {
            line.line_char_index_to_visual(info.line_char_index).col_in_row
        } else {
            line.line_char_index_to_unwrapped_col(info.line_char_index)
        }
    }

    fn motion_target(&mut self, pos: usize, sticky: u32, motion: Motion) -> (usize, Option<u32>) {
        match motion {
            Motion::Left => (self.skip_hidden(self.previous_char_pos(pos), false), None),
            Motion::Right => (self.skip_hidden(self.next_char_pos(pos), true), None),
            Motion::Rows(delta) => (self.pos_after_rows(pos, sticky, delta), Some(sticky)),
            Motion::WordLeft => (self.skip_hidden(self.previous_word_pos(pos), false), None),
            Motion::WordRight => (self.skip_hidden(self.next_word_pos(pos), true), None),
            Motion::RowStart => (self.row_edge_pos(pos, false), None),
            Motion::RowEnd => (self.row_edge_pos(pos, true), None),
            Motion::DocStart => (0, None),
            Motion::DocEnd => (self.document.chars_count(), None),
        }
    }

    fn row_edge_pos(&mut self, pos: usize, end: bool) -> usize {
        let info = self.document.char_to_pos_info(pos);
        let line = info.line_index;
        if !self.view.is_word_wrap_enabled() {
            return if end {
                self.document.line_end_position(line)
            } else {
                self.document.line_to_char(line)
            };
        }
        // VSCode-like: Home/End go to the start/end of the visual row when wrapped.
        // For End pass a huge col_in_row, Line clamps it.
        let lci = {
            let line_layout = self.line_layout(line);
            let row = line_layout.line_char_index_to_visual(info.line_char_index).row;
            line_layout.visual_to_line_char_index(row, if end { u32::MAX } else { 0 })
        };
        self.document.line_to_char(line) + lci.get() as usize
    }

    fn pos_after_rows(&mut self, pos: usize, sticky: u32, delta: i32) -> usize {
        let lines_count = self.document.lines_count() as u32;
        if lines_count == 0 {
            return pos;
        }
        let info = self.document.char_to_pos_info(pos);

        if !self.view.is_word_wrap_enabled() {
            // No wrap: visual rows == visible logical lines. Use fold-aware navigation.
            let new_line = if delta >= 0 {
                let target = self.document.folds().next_visible_nth_line(info.line_index, delta as u32);
                target.min(lines_count - 1)
            } else {
                self.document.folds().previous_visible_nth_line(info.line_index, delta.unsigned_abs())
            };
            let lci = self.line_layout(new_line).unwrapped_col_to_line_char_index(sticky);
            return self.document.line_to_char(new_line) + lci.get() as usize;
        }

        let mut line = info.line_index;
        let mut row = self.line_layout(line).line_char_index_to_visual(info.line_char_index).row;
        let mut remaining = delta;
        while remaining != 0 {
            if remaining > 0 {
                if row + 1 < self.line_layout(line).visual_row_count() {
                    row += 1;
                } else {
                    let next = self.document.folds().next_visible_nth_line(line, 1);
                    if next == line || next >= lines_count {
                        break; // end of document or no more visible lines
                    }
                    line = next;
                    row = 0;
                }
                remaining -= 1;
            } else {
                if row > 0 {
                    row -= 1;
                } else if line > 0 {
                    let prev = self.document.folds().previous_visible_nth_line(line, 1);
                    if prev == line {
                        break; // already at top visible line
                    }
                    line = prev;
                    row = self.line_layout(line).visual_row_count().saturating_sub(1);
                } else {
                    break;
                }
                remaining += 1;
            }
        }
        let lci = self.line_layout(line).visual_to_line_char_index(row, sticky);
        self.document.line_to_char(line) + lci.get() as usize
    }

    fn next_word_pos(&self, from: usize) -> usize {
        let mut iter = self.document.chars_iter(from);
        let Some(first) = iter.next() else {
            return from;
        };
        let char_class = CharClass::from(first);
        let mut pos = from + 1;
        let mut new_char_class = char_class;
        for c in iter.by_ref() {
            let cc = CharClass::from(c);
            if cc != char_class {
                new_char_class = cc;
                break;
            }
            pos += 1;
        }
        if (new_char_class != char_class) && (new_char_class == CharClass::Space) {
            iter.prev();
            for c in iter.by_ref() {
                if CharClass::from(c) != new_char_class {
                    break;
                }
                pos += 1;
            }
        }
        pos.min(self.document.chars_count())
    }

    fn previous_word_pos(&self, from: usize) -> usize {
        if from == 0 {
            return 0;
        }
        let mut iter = self.document.chars_iter(from);
        let Some(first) = iter.prev() else {
            return from;
        };
        let char_class = CharClass::from(first);
        let mut pos = from - 1;
        let mut new_char_class = char_class;
        while let Some(c) = iter.prev() {
            let cc = CharClass::from(c);
            if cc != char_class {
                new_char_class = cc;
                break;
            }
            pos -= 1;
        }
        if (new_char_class != char_class) && (char_class == CharClass::Space) {
            iter.next();
            while let Some(c) = iter.prev() {
                if CharClass::from(c) != new_char_class {
                    break;
                }
                pos -= 1;
            }
        }
        pos
    }

    fn word_bounds(&self, pos: usize) -> (usize, usize) {
        let is_break = |c: char| c == '\n' || c == '\r';
        // the char under the click, or the one before it (click at the end of a line)
        let anchor = match self.document.char(pos) {
            Some(c) if !is_break(c) => pos,
            _ => match pos.checked_sub(1).and_then(|p| self.document.char(p)) {
                Some(c) if !is_break(c) => pos - 1,
                _ => return (pos, pos),
            },
        };
        let mut iter = self.document.chars_iter(anchor);
        let Some(first) = iter.next() else {
            return (pos, pos);
        };
        let class = CharClass::from(first);
        let same = |c: char| !is_break(c) && CharClass::from(c) == class;
        let mut end = anchor + 1;
        for c in iter {
            if !same(c) {
                break;
            }
            end += 1;
        }
        let mut start = anchor;
        let mut iter = self.document.chars_iter(anchor);
        while let Some(c) = iter.prev() {
            if !same(c) {
                break;
            }
            start -= 1;
        }
        (start, end)
    }

    fn line_range(&self, pos: usize) -> (usize, usize) {
        let line = self.document.position_to_line(pos);
        let start = self.document.line_to_char(line);
        let end = if (line as usize) + 1 < self.document.lines_count() {
            self.document.line_to_char(line + 1)
        } else {
            self.document.chars_count()
        };
        (start, end)
    }

    fn select_range(&mut self, anchor: usize, active: usize) {
        self.goto_position(active, false);
        let cursor = self.primary_cursor_mut();
        if anchor != cursor.pos {
            cursor.selection.update(anchor, cursor.pos);
        }
    }

    fn move_carets(&mut self, motion: Motion, select: bool) {
        for i in 0..self.cursors.len() {
            let cursor = self.cursors[i];
            let (new_pos, keep_sticky) = self.motion_target(cursor.pos, cursor.sticky_col, motion);
            let sticky_col = match keep_sticky {
                Some(s) => s,
                None => self.sticky_col_of(new_pos),
            };
            let cursor = &mut self.cursors[i];
            if select {
                cursor.selection.update(cursor.pos, new_pos);
            } else {
                cursor.selection.clear();
            }
            cursor.pos = new_pos;
            cursor.sticky_col = sticky_col;
        }
        self.normalize_carets();
        // follow_primary recomputes the sticky column: vertical moves must keep the one set above
        let sticky_col = self.primary_cursor().sticky_col;
        self.follow_primary();
        self.primary_cursor_mut().sticky_col = sticky_col;
    }

    /// Keeps the carets sorted and unique. Where carets overlap, the primary one survives.
    fn normalize_carets(&mut self) {
        if self.cursors.len() < 2 {
            return;
        }
        let primary = *self.primary_cursor();
        self.cursors.retain(|c| c.pos != primary.pos);
        self.cursors.sort_unstable_by_key(|c| c.pos);
        self.cursors.dedup_by_key(|c| c.pos);
        self.primary = self.cursors.partition_point(|c| c.pos < primary.pos);
        self.cursors.insert(self.primary, primary);
    }

    fn keep_only_primary(&mut self) {
        let primary = *self.primary_cursor();
        self.cursors.clear();
        self.cursors.push(primary);
        self.primary = 0;
    }

    fn refresh_sticky_cols(&mut self) {
        for i in 0..self.cursors.len() {
            let pos = self.cursors[i].pos;
            self.cursors[i].sticky_col = self.sticky_col_of(pos);
        }
    }

    /// Alt+Click: removes the caret at `pos`, or adds a new one there, which becomes the primary caret.
    fn toggle_caret(&mut self, pos: usize) {
        let pos = pos.min(self.document.chars_count());
        match self.cursors.binary_search_by_key(&pos, |c| c.pos) {
            Ok(i) if i == self.primary => {}
            Ok(i) => {
                self.cursors.remove(i);
                if i < self.primary {
                    self.primary -= 1;
                }
            }
            Err(i) => {
                self.cursors.insert(i, Cursor::new(pos));
                self.primary = i;
                self.goto_position(pos, false);
            }
        }
    }

    fn screen_to_position(&self, x: i32, y: i32) -> Option<usize> {
        let text_x = x - if self.margin.visible { self.margin.width as i32 } else { 0 };
        let target = y.max(0) as usize;
        let mut found = None;
        for (i, row) in self.view.visual_rows().enumerate() {
            found = Some(row);
            if i >= target {
                break;
            }
        }
        let row = found?;
        let lci = if self.view.is_word_wrap_enabled() {
            row.line.visual_to_line_char_index(row.row_in_line, text_x.max(0) as u32)
        } else {
            row.line
                .unwrapped_col_to_line_char_index((self.horizontal_scroll as i32 + text_x).max(0) as u32)
        };
        Some(self.document.line_to_char(row.line.line_number()) + lci.get() as usize)
    }

    fn paint_line_number(&self, surface: &mut Surface, x: i32, y: i32, line_number: u32, attr: CharAttribute) {
        let mut buffer = [b' '; 12];
        let mut pos = 11;
        let mut v = line_number;
        loop {
            buffer[pos] = (v % 10 + 48) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
            pos -= 1;
        }
        surface.write_ascii(x, y, &buffer[12 - self.margin.line_number_width as usize..], attr, false);
    }

    fn paint_selection(&self, surface: &mut Surface, selection: &Selection, row: &VisualRowRef, line_start: usize, pos: Point, attr: CharAttribute) {
        let (line, row_in_line, y) = (row.line, row.row_in_line, pos.y);
        let offset = line.row_offset(row_in_line);
        let x = pos.x + offset as i32;
        let len = line.logical_len() as usize;
        if selection.is_empty() || selection.start() > line_start + len || selection.end() <= line_start {
            return;
        }
        let w = self.view.size().width;
        let from = line.line_char_index_to_unwrapped_col(LineCharIndex::new(selection.start().saturating_sub(line_start) as u32));
        let end_index = selection.end() - line_start;
        let mut to = line.line_char_index_to_unwrapped_col(LineCharIndex::new(end_index as u32));
        if end_index > len {
            to += 1;
        }
        let (row_start, row_end) = if self.view.is_word_wrap_enabled() {
            let start = line.visual_to_unwrapped_col(row_in_line, 0).unwrap_or(0);
            let end = line.visual_to_unwrapped_col(row_in_line, u32::MAX).unwrap_or(start);
            let is_last = row_in_line + 1 == line.visual_row_count();
            (start, if is_last { (end + 1).min(start + w.saturating_sub(offset)) } else { end })
        } else {
            (self.horizontal_scroll, self.horizontal_scroll + w)
        };
        for col in from.max(row_start)..to.min(row_end) {
            let cell_x = x + (col - row_start) as i32;
            let code = surface.char(cell_x, y).map_or(' ', |c| c.code);
            surface.write_char(cell_x, y, Character::with_attributes(code, attr));
        }
    }

    // ShowSpaces / ShowTabs
    fn paint_whitespace(&self, surface: &mut Surface, line: &Line, row_in_line: u32, x: i32, y: i32, back: Color) {
        let offset = line.row_offset(row_in_line);
        let margin_x = x;
        let x = x + offset as i32;
        let show_spaces = self.flags.contains(Flags::ShowSpaces);
        let show_tabs = self.flags.contains(Flags::ShowTabs);
        let width = self.view.size().width;
        let (row_start, row_end) = if self.view.is_word_wrap_enabled() {
            let start = line.visual_to_unwrapped_col(row_in_line, 0).unwrap_or(0);
            let end = line.visual_to_unwrapped_col(row_in_line, u32::MAX).unwrap_or(start);
            let is_last = row_in_line + 1 >= line.visual_row_count();
            (start, if is_last { start + width } else { end })
        } else {
            (self.horizontal_scroll, self.horizontal_scroll + width)
        };
        let tab = (self.tab_align as u32).max(1);
        let text = self.document.line(line.line_number());
        let len = line.logical_len();
        let indent_len = text.chars().take_while(|&c| c == ' ' || c == '\t').count() as u32;

        let indent_cols = if !show_tabs {
            0
        } else if indent_len >= len {
            line.line_char_index_to_unwrapped_col(LineCharIndex::new(len))
                .max(self.blank_line_indent(line.line_number()))
        } else {
            line.line_char_index_to_unwrapped_col(LineCharIndex::new(indent_len))
        };
        let mark = |surface: &mut Surface, col: u32, code: char| {
            if col >= row_start && col < row_end {
                surface.write_char(x + (col - row_start) as i32, y, Character::new(code, Color::Gray, back, CharFlags::None));
            }
        };

        let start = line.unwrapped_col_to_line_char_index(row_start).get();
        for (i, c) in (start..len).zip(text.chars_at(start as usize)) {
            let col = line.line_char_index_to_unwrapped_col(LineCharIndex::new(i));
            if col >= row_end {
                break;
            }
            match c {
                ' ' if show_spaces => mark(surface, col, '·'),
                '\t' if show_tabs && i >= indent_len => mark(surface, col, SpecialChar::ArrowRight.into()),
                _ => {}
            }
        }

        for col in (0..indent_cols).step_by(tab as usize) {
            mark(surface, col, SpecialChar::BoxVerticalSingleLine.into());
        }
        for col in (0..indent_cols.min(offset)).step_by(tab as usize) {
            let guide = Character::new(SpecialChar::BoxVerticalSingleLine, Color::Gray, back, CharFlags::None);
            surface.write_char(margin_x + col as i32, y, guide);
        }
    }

    /// Indentation width (in columns, tabs expanded) of a line; `None` when the line is blank.
    fn indent_columns(&self, line: u32) -> Option<u32> {
        let tab = (self.tab_align as u32).max(1);
        let mut cols = 0;
        for c in self.document.line(line).chars() {
            match c {
                '\t' => cols += tab - cols % tab,
                ' ' => cols += 1,
                '\n' | '\r' => return None,
                _ => return Some(cols),
            }
        }
        None
    }

    /// Bands of a blank line: the smaller indentation of the closest non-blank lines above and below.
    fn blank_line_indent(&self, line: u32) -> u32 {
        let lines_count = self.document.lines_count() as u32;
        let up = (line.saturating_sub(GUIDE_SEARCH_LINES)..line).rev().find_map(|l| self.indent_columns(l));
        let down = (line + 1..(line + 1 + GUIDE_SEARCH_LINES).min(lines_count)).find_map(|l| self.indent_columns(l));
        up.unwrap_or(0).min(down.unwrap_or(0))
    }

    fn fold_range(&self, line: u32) -> Option<(u32, u32)> {
        let indent = self.indent_columns(line)?;
        let lines_count = self.document.lines_count() as u32;
        let mut end = line;
        for l in line + 1..lines_count {
            match self.indent_columns(l) {
                None => {}
                Some(i) if i > indent => end = l,
                Some(_) => break,
            }
        }
        (end > line).then_some((line, end))
    }

    fn is_fold_header(&self, line: u32) -> bool {
        let Some(indent) = self.indent_columns(line) else {
            return false;
        };
        let lines_count = self.document.lines_count() as u32;
        (line + 1..(line + 1 + GUIDE_SEARCH_LINES).min(lines_count))
            .find_map(|l| self.indent_columns(l))
            .is_some_and(|next| next > indent)
    }

    fn enclosing_fold_range(&self, line: u32) -> Option<(u32, u32)> {
        if let Some(range) = self.fold_range(line) {
            return Some(range);
        }
        let indent = self.indent_columns(line).unwrap_or_else(|| self.blank_line_indent(line));
        let header = (0..line).rev().find(|&l| self.indent_columns(l).is_some_and(|i| i < indent))?;
        self.fold_range(header).filter(|&(_, end)| end >= line)
    }

    fn toggle_fold(&mut self) {
        let mut lines: Vec<u32> = self.cursors.iter().map(|c| self.document.position_to_line(c.pos)).collect();
        lines.dedup();
        self.toggle_folds(lines);
    }

    fn toggle_folds(&mut self, lines: Vec<u32>) {
        let mut changed = false;
        for line in lines {
            let folds = self.document.folds();
            if folds.hiding_fold(line).is_some() {
                continue;
            }
            if folds.is_folded_header(line) {
                changed |= self.document.folds_mut().remove_where(|f| f.start_line() == line);
            } else if let Some((start, end)) = self.enclosing_fold_range(line) {
                if let Some(fold) = Fold::new(start, end - start + 1, true) {
                    let folds = self.document.folds_mut();
                    changed |= folds.remove_where(|f| f.start_line() > start && f.end_line() == end);
                    changed |= folds.add(fold);
                }
            }
        }
        if !changed {
            return;
        }
        for i in 0..self.cursors.len() {
            let line = self.document.position_to_line(self.cursors[i].pos);
            if let Some(fold) = self.document.folds().hiding_fold(line) {
                let pos = self.document.line_end_position(fold.start_line());
                let cursor = &mut self.cursors[i];
                cursor.pos = pos;
                cursor.selection.clear();
            }
        }
        self.normalize_carets();
        self.update_view();
        self.follow_primary();
        self.refresh_sticky_cols();
    }

    fn reveal_carets(&mut self) {
        if self.document.folds().is_empty() {
            return;
        }
        let folds = self.document.folds();
        let hidden: Vec<u32> = self
            .cursors
            .iter()
            .map(|c| self.document.position_to_line(c.pos))
            .filter(|&line| folds.hiding_fold(line).is_some())
            .collect();
        if hidden.is_empty() {
            return;
        }
        self.document
            .folds_mut()
            .remove_where(|f| hidden.iter().any(|&line| f.start_line() < line && line <= f.end_line()));
        self.update_view();
    }

    fn skip_hidden(&self, pos: usize, forward: bool) -> usize {
        let line = self.document.position_to_line(pos);
        let Some(fold) = self.document.folds().hiding_fold(line) else {
            return pos;
        };
        if !forward {
            return self.document.line_end_position(fold.start_line());
        }
        let next = fold.end_line() + 1;
        if (next as usize) < self.document.lines_count() {
            self.document.line_to_char(next)
        } else {
            self.document.chars_count()
        }
    }

    /// A non-primary caret is painted as an inverted cell (the terminal has a single cursor).
    fn paint_secondary_caret(surface: &mut Surface, x: i32, y: i32) {
        if let Some(ch) = surface.char(x, y).copied() {
            surface.write_char(x, y, Character::new(ch.code, ch.background, ch.foreground, ch.flags));
        }
    }

    fn caret_location(&self, index: usize) -> Option<(u32, LineCharIndex)> {
        self.cursors.get(index).map(|c| {
            let info = self.document.char_to_pos_info(c.pos);
            (info.line_index, info.line_char_index)
        })
    }

    fn update_view(&mut self) {
        let col_normal = self.theme().editor.normal;
        self.view.update(self.start_line, &self.document, col_normal, self.tab_align as u32);
        // if scrollbars are enabled, update the max columns
        if self.flags.contains(Flags::ScrollBars) {
            self.view.update_max_columns();
        }
    }

    fn scroll_viewport(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        if self.view.is_word_wrap_enabled() {
            for _ in 0..delta.unsigned_abs() {
                let moved = if delta > 0 { self.viewport_row_down() } else { self.viewport_row_up() };
                if !moved {
                    break;
                }
            }
        } else {
            let new_start = if delta > 0 {
                let last = self.document.lines_count().saturating_sub(1) as u32;
                self.document.folds().next_visible_nth_line(self.start_line, delta as u32).min(last)
            } else {
                self.document.folds().previous_visible_nth_line(self.start_line, delta.unsigned_abs())
            };
            if new_start != self.start_line {
                self.start_line = new_start;
                self.update_view();
            }
        }
        self.scrollbars.set_indexes(self.horizontal_scroll as u64, self.start_line as u64);
        self.sync_cursor_visibility();
    }

    fn viewport_row_down(&mut self) -> bool {
        let top_rows = self.view.cached_visual_row_count(self.start_line).unwrap_or(1);
        let svr = self.view.start_visual_row();
        if svr + 1 < top_rows {
            self.view.set_start_visual_row(svr + 1);
            return true;
        }
        let max = self.document.lines_count() as u32;
        let next = self.document.folds().next_visible_nth_line(self.start_line, 1);
        if next == self.start_line || next >= max {
            return false;
        }
        self.start_line = next;
        self.view.set_start_visual_row(0);
        self.update_view();
        true
    }

    fn viewport_row_up(&mut self) -> bool {
        let svr = self.view.start_visual_row();
        if svr > 0 {
            self.view.set_start_visual_row(svr - 1);
            return true;
        }
        if self.start_line == 0 {
            return false;
        }
        let prev = self.document.folds().previous_visible_nth_line(self.start_line, 1);
        if prev == self.start_line {
            return false;
        }
        self.start_line = prev;
        self.update_view();
        let rows = self.view.cached_visual_row_count(self.start_line).unwrap_or(1);
        self.view.set_start_visual_row(rows.saturating_sub(1));
        true
    }

    fn scroll_from_scrollbars(&mut self) {
        let last = self.document.lines_count().saturating_sub(1) as u64;
        let new_start = self.scrollbars.vertical_index().min(last) as u32;
        if !self.view.is_word_wrap_enabled() {
            self.horizontal_scroll = self.scrollbars.horizontal_index() as u32;
        }
        if new_start != self.start_line {
            self.start_line = new_start;
            self.view.set_start_visual_row(0);
            self.update_view();
        }
        self.sync_cursor_visibility();
    }

    fn on_mouse_pressed(&mut self, data: &MouseEventData) {
        // a click right after a double-click, in the same place => triple-click
        let triple = self
            .last_double_click
            .take()
            .is_some_and(|(time, x, y)| x == data.x && y == data.y && time.elapsed() <= TRIPLE_CLICK_TIME);
        self.mouse_drag = MouseDrag::None;
        self.drag_pos = (data.x, data.y);
        let Some(pos) = self.screen_to_position(data.x, data.y) else {
            return;
        };
        if self.click_fold_marker(data.x, pos) {
            return;
        }
        if data.modifier.contains(KeyModifier::Alt) {
            self.toggle_caret(pos);
            return;
        }
        self.keep_only_primary();
        if triple {
            let (start, end) = self.line_range(pos);
            self.select_range(start, end);
            self.mouse_drag = MouseDrag::Lines { start, end };
        } else {
            self.goto_position(pos, data.modifier.contains(KeyModifier::Shift));
            self.mouse_drag = MouseDrag::Chars;
        }
    }

    fn click_fold_marker(&mut self, x: i32, pos: usize) -> bool {
        if !self.margin.visible || !self.margin.fold_marker_x.is_some_and(|mx| mx as i32 == x) {
            return false;
        }
        let line = self.document.position_to_line(pos);
        if !self.document.folds().is_folded_header(line) && !self.is_fold_header(line) {
            return false;
        }
        self.toggle_folds(vec![line]);
        true
    }

    fn on_mouse_double_click(&mut self, data: &MouseEventData) {
        self.mouse_drag = MouseDrag::None;
        let Some(pos) = self.screen_to_position(data.x, data.y) else {
            return;
        };
        if self.click_fold_marker(data.x, pos) {
            return;
        }
        if data.modifier.contains(KeyModifier::Alt) {
            // second Alt+Click in the same place (the terminal reports it as a double-click)
            self.toggle_caret(pos);
            return;
        }
        self.keep_only_primary();
        let (start, end) = self.word_bounds(pos);
        self.select_range(start, end);
        self.last_double_click = Some((Instant::now(), data.x, data.y));
    }

    fn on_mouse_drag(&mut self, data: &MouseEventData) {
        let h = self.view.size().height as i32;
        let mut y = data.y;
        if y < 0 {
            self.scroll_viewport(-1);
            y = 0;
        } else if h > 0 && y >= h {
            self.scroll_viewport(1);
            y = h - 1;
        }
        self.drag_pos = (data.x, y);
        self.extend_drag_selection();
    }

    fn on_mouse_wheel(&mut self, delta: i32) {
        self.scroll_viewport(delta);
        if self.mouse_drag != MouseDrag::None {
            self.extend_drag_selection();
        }
    }

    fn extend_drag_selection(&mut self) {
        let (x, y) = self.drag_pos;
        let Some(pos) = self.screen_to_position(x, y) else {
            return;
        };
        match self.mouse_drag {
            MouseDrag::None => {}
            MouseDrag::Chars => self.goto_position(pos, true),
            MouseDrag::Lines { start, end } => {
                let (line_start, line_end) = self.line_range(pos);
                if line_start >= start {
                    self.select_range(start, line_end);
                } else {
                    self.select_range(end, line_start);
                }
            }
        }
    }

    fn previous_char_pos(&self, pos: usize) -> usize {
        if pos >= 2 && self.document.char(pos - 1) == Some('\n') && self.document.char(pos - 2) == Some('\r') {
            pos - 2
        } else {
            pos.saturating_sub(1)
        }
    }

    fn next_char_pos(&self, pos: usize) -> usize {
        if self.document.char(pos) == Some('\r') && self.document.char(pos + 1) == Some('\n') {
            pos + 2
        } else {
            (pos + 1).min(self.document.chars_count())
        }
    }

    fn edit_carets(&mut self, texts: &[&str], range: impl Fn(&Self, usize) -> (usize, usize)) {
        if texts.is_empty() {
            return;
        }
        self.edit_carets_with(|_, i, _| texts[i % texts.len()].to_string(), range);
    }

    fn edit_carets_with(&mut self, text: impl Fn(&Self, usize, usize) -> String, range: impl Fn(&Self, usize) -> (usize, usize)) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let mut offset = 0isize;
        let mut min_start = 0usize;
        let mut first_line = u32::MAX;
        let mut last_line = 0u32;
        let mut lines_changed = false;
        for i in 0..self.cursors.len() {
            let shift = |p: usize| p.saturating_add_signed(offset);
            let cursor = &mut self.cursors[i];
            cursor.pos = shift(cursor.pos);
            cursor.selection.map(shift);
            let cursor = self.cursors[i];
            let (start, end) = if cursor.selection.is_empty() {
                range(self, cursor.pos)
            } else {
                (cursor.selection.start(), cursor.selection.end())
            };
            // overlapping selections: never touch the text already edited for a previous caret
            let start = start.max(min_start);
            let end = end.max(start);
            let text = text(self, i, start);
            let text = text.as_str();
            if start == end && text.is_empty() {
                continue;
            }
            let start_line = self.document.position_to_line(start);
            lines_changed |= start_line != self.document.position_to_line(end) || text.contains(['\n', '\r']);
            first_line = first_line.min(start_line);
            last_line = last_line.max(start_line);
            self.document.replace(start, end, text);
            let inserted = text.chars().count();
            offset += inserted as isize - (end - start) as isize;
            let cursor = &mut self.cursors[i];
            cursor.pos = start + inserted;
            cursor.selection.clear();
            min_start = cursor.pos;
        }
        if first_line != u32::MAX {
            self.after_edit(first_line, if lines_changed { u32::MAX } else { last_line });
        }
    }

    /// After the text changed on lines `first_line..=last_line` (`u32::MAX` = to the end).
    fn after_edit(&mut self, first_line: u32, last_line: u32) {
        self.view.invalidate_lines(first_line, last_line);
        self.normalize_carets();
        // the line count can gain / lose a digit => the margin and the text area change width
        let (width, visible) = (self.margin.width, self.margin.visible);
        self.update_margin();
        if self.margin.width != width {
            self.resize_view(self.size());
        } else {
            self.margin.visible = visible;
        }
        self.update_view();
        self.follow_primary();
        self.refresh_sticky_cols();
        self.notify_document_changed();
    }

    fn type_char(&mut self, ch: char) {
        let mut buf = [0u8; 4];
        let text: &str = ch.encode_utf8(&mut buf);
        let overwrite = self.overwrite;
        self.edit_carets(&[text], |ed, pos| match ed.document.char(pos) {
            Some(c) if overwrite && c != '\n' && c != '\r' => (pos, pos + 1),
            _ => (pos, pos),
        });
    }

    /// Tab: spaces up to the next tab stop (every `tab_align` columns), like Zed with `hard_tabs: false`.
    fn insert_soft_tab(&mut self) {
        self.edit_carets_with(
            |ed, _, start| {
                let tab = (ed.tab_align as usize).max(1);
                " ".repeat(tab - ed.column_of(start) % tab)
            },
            |_, pos| (pos, pos),
        );
    }

    /// Column of a position in its line, with the tabs expanded.
    fn column_of(&self, pos: usize) -> usize {
        let tab = (self.tab_align as usize).max(1);
        let line_start = self.document.line_to_char(self.document.position_to_line(pos));
        self.document
            .chars_iter(line_start)
            .take(pos - line_start)
            .fold(0, |col, c| if c == '\t' { col + tab - col % tab } else { col + 1 })
    }

    fn selection_spans_lines(&self) -> bool {
        self.cursors.iter().any(|c| {
            !c.selection.is_empty() && self.document.position_to_line(c.selection.start()) != self.document.position_to_line(c.selection.end())
        })
    }

    /// Lines touched by the carets and their selections, sorted and unique.
    /// A selection ending at the start of a line does not include that line.
    fn caret_lines(&self) -> Vec<u32> {
        let mut lines = Vec::new();
        for c in &self.cursors {
            let (first, last) = if c.selection.is_empty() {
                let l = self.document.position_to_line(c.pos);
                (l, l)
            } else {
                let first = self.document.position_to_line(c.selection.start());
                let mut last = self.document.position_to_line(c.selection.end());
                if last > first && self.document.line_to_char(last) == c.selection.end() {
                    last -= 1;
                }
                (first, last)
            };
            lines.extend(first..=last);
        }
        lines.sort_unstable();
        lines.dedup();
        lines
    }

    fn line_blocks(&self) -> Vec<(u32, u32)> {
        let mut blocks: Vec<(u32, u32)> = Vec::new();
        for line in self.caret_lines() {
            match blocks.last_mut() {
                Some((_, end)) if *end + 1 == line => *end = line,
                _ => blocks.push((line, line)),
            }
        }
        blocks
    }

    fn line_text(&self, start: usize, end: usize) -> String {
        self.document.slice(start, end).to_string()
    }

    fn line_after(&self, line: u32) -> usize {
        if (line as usize) + 1 < self.document.lines_count() {
            self.document.line_to_char(line + 1)
        } else {
            self.document.chars_count()
        }
    }

    fn map_carets(&mut self, map: impl Fn(usize) -> usize) {
        let max = self.document.chars_count();
        let map = |p: usize| map(p).min(max);
        for c in self.cursors.iter_mut() {
            c.pos = map(c.pos);
            c.selection.map(map);
        }
    }

    fn move_lines(&mut self, down: bool) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let blocks = self.line_blocks();
        let last_line = self.document.lines_count().saturating_sub(1) as u32;
        let (Some(&(first, _)), Some(&(_, last))) = (blocks.first(), blocks.last()) else {
            return;
        };
        if (down && last >= last_line) || (!down && first == 0) {
            return;
        }
        let (top, bottom) = if down { (first, last + 1) } else { (first - 1, last) };
        let owners: Vec<usize> = self
            .cursors
            .iter()
            .map(|c| {
                let line = self
                    .document
                    .position_to_line(if c.selection.is_empty() { c.pos } else { c.selection.start() });
                blocks.partition_point(|&(_, e)| e < line)
            })
            .collect();
        self.document
            .folds_mut()
            .remove_where(|f| f.start_line() <= bottom && f.end_line() >= top);
        for (index, &(s, e)) in blocks.iter().enumerate() {
            let (a, b, upper_last) = if down { (s, e + 1, e) } else { (s - 1, e, s - 1) };
            let range_start = self.document.line_to_char(a);
            let range_end = self.document.line_end_position(b);
            let upper_end = self.document.line_end_position(upper_last);
            let lower_start = self.document.line_to_char(upper_last + 1);
            let upper = self.line_text(range_start, upper_end);
            let sep = self.line_text(upper_end, lower_start);
            let lower = self.line_text(lower_start, range_end);
            let neighbour_len = if down { range_end - lower_start } else { upper_end - range_start } + sep.chars().count();
            self.document.replace(range_start, range_end, &format!("{lower}{sep}{upper}"));
            let max = self.document.chars_count();
            let shift = |p: usize| {
                if down {
                    (p + neighbour_len).min(max)
                } else {
                    p.saturating_sub(neighbour_len)
                }
            };
            for (c, _) in self.cursors.iter_mut().zip(&owners).filter(|(_, &o)| o == index) {
                c.pos = shift(c.pos);
                c.selection.map(shift);
            }
        }
        self.after_edit(top, bottom);
    }

    fn duplicate_lines(&mut self, down: bool) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let blocks = self.line_blocks();
        if blocks.is_empty() {
            return;
        }
        let line_break = self.document.line_break();
        for &(s, e) in blocks.iter().rev() {
            let block_start = self.document.line_to_char(s);
            let block_end = self.document.line_end_position(e);
            let block_after = self.line_after(e);
            let text = format!("{line_break}{}", self.line_text(block_start, block_end));
            let inserted = text.chars().count();
            self.document.replace(block_end, block_end, &text);
            self.map_carets(|p| {
                if p > block_after || (down && p >= block_start) {
                    p + inserted
                } else {
                    p
                }
            });
        }
        self.after_edit(blocks[0].0, u32::MAX);
    }

    fn delete_lines(&mut self) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let blocks = self.line_blocks();
        if blocks.is_empty() {
            return;
        }
        let columns: Vec<usize> = self
            .cursors
            .iter()
            .map(|c| c.pos - self.document.line_to_char(self.document.position_to_line(c.pos)))
            .collect();
        for &(s, e) in blocks.iter().rev() {
            let end = self.line_after(e);
            let start = if (e as usize) + 1 >= self.document.lines_count() && s > 0 {
                self.document.line_end_position(s - 1)
            } else {
                self.document.line_to_char(s)
            };
            if start == end {
                continue;
            }
            self.document.replace(start, end, "");
            let removed = end - start;
            for c in self.cursors.iter_mut() {
                c.selection.clear();
                c.pos = if c.pos >= end { c.pos - removed } else { c.pos.min(start) };
            }
        }
        for (i, col) in columns.into_iter().enumerate() {
            let line = self.document.position_to_line(self.cursors[i].pos);
            let line_start = self.document.line_to_char(line);
            let line_len = self.document.line_end_position(line) - line_start;
            self.cursors[i].pos = line_start + col.min(line_len);
        }
        self.after_edit(blocks[0].0, u32::MAX);
    }

    fn select_lines(&mut self) {
        for i in 0..self.cursors.len() {
            let c = self.cursors[i];
            let (from, to) = if c.selection.is_empty() {
                (c.pos, c.pos)
            } else {
                (c.selection.start(), c.selection.end())
            };
            let start = self.document.line_to_char(self.document.position_to_line(from));
            let end = self.line_range(to).1;
            let cursor = &mut self.cursors[i];
            cursor.selection.clear();
            cursor.selection.set(start, end);
            cursor.pos = end;
        }
        self.normalize_carets();
        self.follow_primary();
    }

    fn select_next_occurrence(&mut self) {
        let primary = *self.primary_cursor();
        if primary.selection.is_empty() {
            let (start, end) = self.word_bounds(primary.pos);
            if start < end {
                let cursor = self.primary_cursor_mut();
                cursor.selection.set(start, end);
                cursor.pos = end;
                self.follow_primary();
            }
            return;
        }
        let (start, end) = (primary.selection.start(), primary.selection.end());
        let needle = self.line_text(start, end);
        let len = end - start;
        let mut from = end;
        for _ in 0..=self.cursors.len() {
            let Some(found) = self.document.find(&needle, from) else {
                return;
            };
            if found == start {
                return;
            }
            if self.cursors.iter().any(|c| !c.selection.is_empty() && c.selection.start() == found) {
                from = found + len;
                continue;
            }
            let mut cursor = Cursor::new(found + len);
            cursor.selection.set(found, found + len);
            let index = self.cursors.partition_point(|c| c.pos < cursor.pos);
            self.cursors.insert(index, cursor);
            self.primary = index;
            self.follow_primary();
            self.refresh_sticky_cols();
            return;
        }
    }

    fn cursor_range(&self, index: usize) -> (usize, usize) {
        let c = &self.cursors[index];
        if c.selection.is_empty() {
            (c.pos, c.pos)
        } else {
            (c.selection.start(), c.selection.end())
        }
    }

    fn text_at(&self, pos: usize, text: &str) -> bool {
        let len = text.chars().count();
        pos + len <= self.document.chars_count() && self.document.chars_iter(pos).take(len).eq(text.chars())
    }

    fn splice(&mut self, start: usize, end: usize, text: &str, skip: Option<usize>) {
        self.document.replace(start, end, text);
        let added = text.chars().count();
        let map = |p: usize| {
            if p >= end {
                p - (end - start) + added
            } else if p > start {
                start
            } else {
                p
            }
        };
        for (i, c) in self.cursors.iter_mut().enumerate() {
            if Some(i) != skip {
                c.pos = map(c.pos);
                c.selection.map(map);
            }
        }
    }

    fn find_block_comment(&self, start: usize, end: usize, open: &str, close: &str) -> Option<(usize, usize, usize, usize)> {
        let (open_len, close_len) = (open.chars().count(), close.chars().count());
        let blank = |c: char| c.is_whitespace();
        let a = start + self.document.chars_iter(start).take(end - start).take_while(|&c| blank(c)).count();
        let mut d = end;
        while d > a && self.document.char(d - 1).is_some_and(blank) {
            d -= 1;
        }
        if d - a >= open_len + close_len && self.text_at(a, open) && self.text_at(d - close_len, close) {
            let mut b = a + open_len;
            let mut c = d - close_len;
            if b < c && self.document.char(b) == Some(' ') {
                b += 1;
            }
            if c > b && self.document.char(c - 1) == Some(' ') {
                c -= 1;
            }
            return Some((a, b, c, d));
        }
        let a = if start > open_len && self.document.char(start - 1) == Some(' ') && self.text_at(start - 1 - open_len, open) {
            start - 1 - open_len
        } else if start >= open_len && self.text_at(start - open_len, open) {
            start - open_len
        } else {
            return None;
        };
        let d = if self.document.char(end) == Some(' ') && self.text_at(end + 1, close) {
            end + 1 + close_len
        } else if self.text_at(end, close) {
            end + close_len
        } else {
            return None;
        };
        Some((a, start, end, d))
    }

    fn toggle_block_comment(&mut self) {
        let (open, close) = self.block_comment.clone();
        if self.flags.contains(Flags::ReadOnly) || open.is_empty() || close.is_empty() {
            return;
        }
        let mut order: Vec<usize> = (0..self.cursors.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.cursor_range(i).0));
        let (mut first, mut last) = (u32::MAX, 0u32);
        for i in order {
            let (start, end) = self.cursor_range(i);
            first = first.min(self.document.position_to_line(start));
            last = last.max(self.document.position_to_line(end));
            if let Some((a, b, c, d)) = self.find_block_comment(start, end, &open, &close) {
                self.splice(c, d, "", None);
                self.splice(a, b, "", None);
                continue;
            }
            let head = format!("{open} ");
            let added = head.chars().count();
            self.splice(end, end, &format!(" {close}"), Some(i));
            self.splice(start, start, &head, Some(i));
            let cursor = &mut self.cursors[i];
            cursor.pos = end + added;
            cursor.selection.clear();
            cursor.selection.set(start + added, end + added);
        }
        self.after_edit(first, last);
    }

    fn toggle_comment(&mut self) {
        if self.flags.contains(Flags::ReadOnly) || self.line_comment.is_empty() {
            return;
        }
        let lines: Vec<u32> = self.caret_lines().into_iter().filter(|&l| self.indent_columns(l).is_some()).collect();
        if lines.is_empty() {
            return;
        }
        let prefix = self.line_comment.clone();
        let prefix_len = prefix.chars().count();
        let indent_of = |ed: &Self, line: u32| {
            let start = ed.document.line_to_char(line);
            ed.document.chars_iter(start).take_while(|&c| c == ' ' || c == '\t').count()
        };
        let commented = |ed: &Self, line: u32| {
            let start = ed.document.line_to_char(line) + indent_of(ed, line);
            ed.document.chars_iter(start).take(prefix_len).eq(prefix.chars())
        };
        let remove = lines.iter().all(|&l| commented(self, l));
        let column = lines.iter().map(|&l| indent_of(self, l)).min().unwrap_or(0);
        for &line in lines.iter().rev() {
            let line_start = self.document.line_to_char(line);
            if remove {
                let start = line_start + indent_of(self, line);
                let mut end = start + prefix_len;
                if self.document.char(end) == Some(' ') {
                    end += 1;
                }
                self.document.replace(start, end, "");
                let removed = end - start;
                self.map_carets(|p| if p >= end { p - removed } else { p.min(start) });
            } else {
                let at = line_start + column;
                let text = format!("{prefix} ");
                let added = text.chars().count();
                self.document.replace(at, at, &text);
                self.map_carets(|p| if p >= at { p + added } else { p });
            }
        }
        self.after_edit(lines[0], lines[lines.len() - 1]);
    }

    fn run_command(&mut self, command: Command) -> EventProcessStatus {
        let page = self.view.size().height as i32;
        let (motion, select) = match command {
            Command::Left => (Motion::Left, false),
            Command::SelectLeft => (Motion::Left, true),
            Command::Right => (Motion::Right, false),
            Command::SelectRight => (Motion::Right, true),
            Command::Up => (Motion::Rows(-1), false),
            Command::SelectUp => (Motion::Rows(-1), true),
            Command::Down => (Motion::Rows(1), false),
            Command::SelectDown => (Motion::Rows(1), true),
            Command::PageUp => (Motion::Rows(-page), false),
            Command::SelectPageUp => (Motion::Rows(-page), true),
            Command::PageDown => (Motion::Rows(page), false),
            Command::SelectPageDown => (Motion::Rows(page), true),
            Command::WordLeft => (Motion::WordLeft, false),
            Command::SelectWordLeft => (Motion::WordLeft, true),
            Command::WordRight => (Motion::WordRight, false),
            Command::SelectWordRight => (Motion::WordRight, true),
            Command::LineStart => (Motion::RowStart, false),
            Command::SelectLineStart => (Motion::RowStart, true),
            Command::LineEnd => (Motion::RowEnd, false),
            Command::SelectLineEnd => (Motion::RowEnd, true),
            Command::DocumentStart => (Motion::DocStart, false),
            Command::SelectDocumentStart => (Motion::DocStart, true),
            Command::DocumentEnd => (Motion::DocEnd, false),
            Command::SelectDocumentEnd => (Motion::DocEnd, true),
            _ => {
                return self.run_edit_command(command);
            }
        };
        self.move_carets(motion, select);
        EventProcessStatus::Processed
    }

    fn run_edit_command(&mut self, command: Command) -> EventProcessStatus {
        match command {
            Command::ScrollUp => self.scroll_viewport(-1),
            Command::ScrollDown => self.scroll_viewport(1),
            Command::SelectAll => {
                self.keep_only_primary();
                let end = self.document.chars_count();
                self.goto_position(end, false);
                self.primary_cursor_mut().selection.set(0, end);
            }
            Command::KeepPrimaryCaret => {
                if self.cursors.len() == 1 {
                    return EventProcessStatus::Ignored;
                }
                self.keep_only_primary();
            }
            Command::NewLine => {
                let line_break = self.document.line_break();
                self.edit_carets(&[line_break], |_, pos| (pos, pos));
            }
            Command::Tab => {
                if self.selection_spans_lines() {
                    self.indent_lines(false);
                } else {
                    self.insert_soft_tab();
                }
            }
            Command::IndentLines => self.indent_lines(false),
            Command::OutdentLines => self.indent_lines(true),
            Command::DeleteLeft => self.edit_carets(&[""], |ed, pos| (ed.previous_char_pos(pos), pos)),
            Command::DeleteRight => self.edit_carets(&[""], |ed, pos| (pos, ed.next_char_pos(pos))),
            Command::DeleteWordLeft => self.edit_carets(&[""], |ed, pos| (ed.previous_word_pos(pos), pos)),
            Command::DeleteWordRight => self.edit_carets(&[""], |ed, pos| (pos, ed.next_word_pos(pos))),
            Command::ToggleOverwrite => self.overwrite = !self.overwrite,
            Command::Copy => {
                self.copy_to_clipboard();
            }
            Command::Cut => self.cut(),
            Command::Paste => self.paste(),
            Command::MoveLinesUp => self.move_lines(false),
            Command::MoveLinesDown => self.move_lines(true),
            Command::DuplicateLinesUp => self.duplicate_lines(false),
            Command::DuplicateLinesDown => self.duplicate_lines(true),
            Command::DeleteLines => self.delete_lines(),
            Command::SelectLines => self.select_lines(),
            Command::SelectNextOccurrence => self.select_next_occurrence(),
            Command::ToggleComment => self.toggle_comment(),
            Command::ToggleBlockComment => self.toggle_block_comment(),
            Command::ToggleFold => self.toggle_fold(),
            Command::ToggleWordWrap => self.set_word_wrap(!self.view.is_word_wrap_enabled()),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }

    fn indent_lines(&mut self, outdent: bool) {
        if self.flags.contains(Flags::ReadOnly) {
            return;
        }
        let lines = self.caret_lines();
        let mut changed = false;
        // bottom-up: an edit never moves the lines that are still to be processed
        for &line in lines.iter().rev() {
            let start = self.document.line_to_char(line);
            if outdent {
                let removed = self.indent_width(start);
                if removed == 0 {
                    continue;
                }
                self.document.replace(start, start + removed, "");
                let map = |p: usize| if p >= start + removed { p - removed } else { p.min(start) };
                for c in self.cursors.iter_mut() {
                    c.pos = map(c.pos);
                    c.selection.map(map);
                }
            } else {
                // spaces, not a tab (like Tab in the text)
                let added = (self.tab_align as usize).max(1);
                self.document.replace(start, start, &" ".repeat(added));
                for c in self.cursors.iter_mut() {
                    // a caret at the line start moves after the spaces, a selection starting there grows
                    if c.pos > start || (c.pos == start && c.selection.is_empty()) {
                        c.pos += added;
                    }
                    c.selection.map(|p| if p > start { p + added } else { p });
                }
            }
            changed = true;
        }
        if changed {
            self.after_edit(lines[0], lines[lines.len() - 1]);
        }
    }

    /// Indentation removed by Shift+Tab from the line starting at `start`.
    fn indent_width(&self, start: usize) -> usize {
        let mut it = self.document.chars_iter(start);
        if it.next() == Some('\t') {
            return 1;
        }
        let mut it = self.document.chars_iter(start);
        let mut n = 0;
        while n < self.tab_align as usize && it.next() == Some(' ') {
            n += 1;
        }
        n
    }

    fn copy_to_clipboard(&self) -> bool {
        let has_selection = self.cursors.iter().any(|c| !c.selection.is_empty());
        let line_break = self.document.line_break();
        let mut text = String::new();
        let mut last_line = u32::MAX;
        for c in &self.cursors {
            let (start, end) = if has_selection {
                if c.selection.is_empty() {
                    continue;
                }
                if !text.is_empty() {
                    text.push_str(line_break);
                }
                (c.selection.start(), c.selection.end())
            } else {
                let line = self.document.position_to_line(c.pos);
                if line == last_line {
                    continue;
                }
                last_line = line;
                self.line_range(c.pos)
            };
            for chunk in self.document.slice(start, end).chunks() {
                text.push_str(chunk);
            }
            if !has_selection && !text.ends_with(['\n', '\r']) {
                text.push_str(line_break);
            }
        }
        Clipboard::set_text(&text);
        has_selection
    }

    fn cut(&mut self) {
        if self.copy_to_clipboard() {
            self.edit_carets(&[""], |_, pos| (pos, pos));
            return;
        }
        self.keep_one_caret_per_line();
        self.edit_carets(&[""], |ed, pos| {
            let (start, end) = ed.line_range(pos);
            let line = ed.document.position_to_line(pos);
            if line > 0 && line as usize + 1 == ed.document.lines_count() {
                (ed.document.line_end_position(line - 1), end)
            } else {
                (start, end)
            }
        });
    }

    fn keep_one_caret_per_line(&mut self) {
        let primary = *self.primary_cursor();
        let doc = &self.document;
        let primary_line = doc.position_to_line(primary.pos);
        self.cursors.retain(|c| doc.position_to_line(c.pos) != primary_line);
        self.cursors.dedup_by_key(|c| doc.position_to_line(c.pos));
        self.primary = self.cursors.partition_point(|c| c.pos < primary.pos);
        self.cursors.insert(self.primary, primary);
    }

    fn paste(&mut self) {
        let Some(text) = Clipboard::text() else {
            return;
        };
        if text.is_empty() {
            return;
        }
        let line_break = self.document.line_break();
        let text = text.replace("\r\n", "\n");
        let text = if line_break == "\n" { text } else { text.replace('\n', line_break) };
        if self.cursors.len() > 1 {
            let lines: Vec<&str> = text.strip_suffix(line_break).unwrap_or(&text).split(line_break).collect();
            if lines.len() == self.cursors.len() {
                self.edit_carets(&lines, |_, pos| (pos, pos));
                return;
            }
        }
        self.edit_carets(&[&text], |_, pos| (pos, pos));
    }

    fn resize_view(&mut self, size: Size) {
        if size.width <= self.margin.width as u32 {
            self.margin.visible = false;
            self.view.resize(size);
        } else {
            self.margin.visible = self.margin.width > 0;
            self.view
                .resize(Size::new(size.width.saturating_sub(self.margin.width as u32), size.height));
        }
    }

    fn notify_document_changed(&mut self) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::Editor(EventData {
                evtype: EditorEventsType::OnDocumentChanged,
            }),
        });
    }
}

impl OnPaint for Editor {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        if (self.has_focus()) && (self.flags.contains(Flags::ScrollBars)) {
            self.scrollbars.paint(surface, theme, self);
            surface.reduce_clip_by(0, 0, 1, 1);
        }
        let x = if self.margin.visible { self.margin.width as i32 } else { 0 };
        let w = self.view.size().width;
        let h = self.view.size().height as i32;
        let wrap_enabled = self.view.is_word_wrap_enabled();
        surface.clear(Character::with_attributes(' ', theme.editor.normal));

        // Carets are sorted by position and rows are painted top-down,
        // so they are matched to rows in a single forward pass.
        let paint_carets = self.has_focus() && self.cursors.len() > 1;
        let has_selection = self.cursors.iter().any(|c| !c.selection.is_empty());
        let attr_selection = theme.editor.pressed_or_selected;
        let show_whitespace = self.flags.contains(Flags::ShowSpaces) || self.flags.contains(Flags::ShowTabs);
        let mut next_caret = 0usize;
        let mut pending: Option<(u32, LineCharIndex)> = None;

        for (y, row) in self.view.visual_rows().enumerate() {
            let y = y as i32;
            if y >= h {
                break;
            }
            let line_number = row.line.line_number();
            if self.margin.visible && row.is_first_row {
                if self.margin.line_number_width > 0 {
                    self.paint_line_number(surface, 0, y, line_number + 1, theme.editor.inactive);
                }
                if let Some(mx) = self.margin.fold_marker_x {
                    let marker = if self.document.folds().is_folded_header(line_number) {
                        Some(SpecialChar::TriangleRight)
                    } else if self.is_fold_header(line_number) {
                        Some(SpecialChar::TriangleDown)
                    } else {
                        None
                    };
                    if let Some(code) = marker {
                        surface.write_char(mx as i32, y, Character::with_attributes(code, theme.editor.inactive));
                    }
                }
            }

            let chars = if wrap_enabled {
                row.line.visual_row_chars(row.row_in_line, w)
            } else {
                row.line.unwrapped_chars(self.horizontal_scroll, self.horizontal_scroll + w)
            };
            let text_x = x + row.line.row_offset(row.row_in_line) as i32;
            match chars {
                [c] => surface.write_char(text_x, y, *c),
                _ => surface.write_chars(text_x, y, chars),
            }
            if show_whitespace {
                self.paint_whitespace(surface, row.line, row.row_in_line, x, y, theme.editor.normal.background);
            }
            if self.document.folds().is_folded_header(line_number) {
                let end = LineCharIndex::new(row.line.logical_len());
                let col = if wrap_enabled {
                    let vp = row.line.line_char_index_to_visual(end);
                    (vp.row == row.row_in_line && vp.col_in_row + 1 < w).then_some(vp.col_in_row + 1)
                } else {
                    let c = row.line.line_char_index_to_unwrapped_col(end) + 1;
                    (c >= self.horizontal_scroll && c < self.horizontal_scroll + w).then(|| c - self.horizontal_scroll)
                };
                if let Some(col) = col {
                    surface.write_char(
                        x + col as i32,
                        y,
                        Character::with_attributes(SpecialChar::ThreePointsHorizontal, theme.editor.inactive),
                    );
                }
            }

            if has_selection {
                let line_start = self.document.line_to_char(line_number);
                for cursor in &self.cursors {
                    self.paint_selection(surface, &cursor.selection, &row, line_start, Point::new(x, y), attr_selection);
                }
            }

            if paint_carets {
                if y == 0 {
                    let first_pos = self.document.line_to_char(line_number);
                    next_caret = self.cursors.partition_point(|c| c.pos < first_pos);
                    pending = self.caret_location(next_caret);
                }
                while let Some((caret_line, lci)) = pending {
                    if caret_line > line_number {
                        break;
                    }
                    if caret_line == line_number {
                        let vp = row.line.line_char_index_to_visual(lci);
                        if vp.row > row.row_in_line {
                            break;
                        }
                        // the primary caret is shown by the terminal cursor
                        if vp.row == row.row_in_line && next_caret != self.primary {
                            let col = if wrap_enabled {
                                Some(vp.col_in_row)
                            } else {
                                let c = row.line.line_char_index_to_unwrapped_col(lci);
                                (c >= self.horizontal_scroll && c < self.horizontal_scroll + w).then(|| c - self.horizontal_scroll)
                            };
                            if let Some(col) = col {
                                Self::paint_secondary_caret(surface, x + col as i32, y);
                            }
                        }
                    }
                    next_caret += 1;
                    pending = self.caret_location(next_caret);
                }
            }
        }

        let area = self.popup_area();
        if let (Some(info), Some(rect)) = (self.info.as_ref(), self.info_rect()) {
            info.paint(surface, rect, theme.tooltip.text, area);
        }
        if let (Some(suggestions), Some(rect)) = (self.suggestions.as_ref(), self.suggestions_rect()) {
            let colors = ListColors {
                normal: theme.menu.text.normal,
                selected: theme.menu.text.pressed_or_selected,
                detail: theme.menu.shortcut.normal,
                selected_detail: theme.menu.shortcut.pressed_or_selected,
            };
            suggestions.paint(surface, rect, colors);
        }

        if self.has_focus() && self.cursor_view.visible {
            // TODO: paint selection
            let cursor_y = self.cursor_screen_y();
            surface.set_cursor(self.cursor_view.column as i32 + x, cursor_y);
        }
    }
}

impl Editor {
    fn cursor_screen_y(&self) -> i32 {
        match self.rows_above(self.cursor_view.line) {
            Some(y) => y + self.cursor_view.row_in_line as i32,
            None => -1,
        }
    }
}

impl OnKeyPressed for Editor {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        if let Some(status) = self.on_popup_key(key) {
            return status;
        }
        let status = self.handle_key(key, character);
        self.refresh_suggestions();
        status
    }
}

impl Editor {
    fn handle_key(&mut self, key: Key, character: char) -> EventProcessStatus {
        if let Some(command) = self.shortcuts.command(key) {
            let before = self.carets_state();
            let status = self.run_command(command);
            let kind = match command {
                Command::DeleteLeft | Command::DeleteRight => EditKind::Deleting,
                _ => EditKind::Other,
            };
            self.record_history(before, kind);
            return status;
        }
        let ctrl_only = key.modifier.contains(KeyModifier::Ctrl) && !key.modifier.contains(KeyModifier::Alt);
        if character as u32 >= 32 && !ctrl_only {
            let before = self.carets_state();
            self.type_char(character);
            self.record_history(before, EditKind::Typing);
            return EventProcessStatus::Processed;
        }
        if key.code == KeyCode::Tab && key.modifier.contains(KeyModifier::Ctrl) {
            return EventProcessStatus::Ignored;
        }
        for m in [KeyModifier::Alt, KeyModifier::Shift, KeyModifier::Ctrl] {
            if key.modifier.contains(m) {
                let mut modifier = key.modifier;
                modifier.remove(m);
                return self.handle_key(Key::new(key.code, modifier), '\0');
            }
        }
        EventProcessStatus::Ignored
    }
}

impl OnMouseEvent for Editor {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if let Some(status) = self.on_popup_mouse(event) {
            return status;
        }
        if self.scrollbars.process_mouse_event(event) {
            self.scroll_from_scrollbars();
            return EventProcessStatus::Processed;
        }
        match event {
            MouseEvent::Pressed(data) if data.button == MouseButton::Left => {
                self.on_mouse_pressed(data);
                EventProcessStatus::Processed
            }
            MouseEvent::DoubleClick(data) if data.button == MouseButton::Left => {
                self.on_mouse_double_click(data);
                EventProcessStatus::Processed
            }
            MouseEvent::Drag(data) => {
                if self.mouse_drag == MouseDrag::None {
                    return EventProcessStatus::Ignored;
                }
                self.on_mouse_drag(data);
                EventProcessStatus::Processed
            }
            MouseEvent::Released(_) => {
                self.mouse_drag = MouseDrag::None;
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.on_mouse_wheel(-WHEEL_SCROLL_ROWS);
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.on_mouse_wheel(WHEEL_SCROLL_ROWS);
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl OnResize for Editor {
    fn on_resize(&mut self, _old_size: Size, new_size: Size) {
        self.scrollbars
            .resize(self.view.max_columns() as u64, self.document.lines_count() as u64, &self.base);
        self.resize_view(new_size);
        self.update_view();
        // Re-anchor cursor so column/row_in_line and scroll offsets stay consistent.
        let pos = self.primary_cursor().pos;
        self.goto_position(pos, false);
        self.refresh_sticky_cols();
    }
}

impl OnFocus for Editor {
    fn on_lose_focus(&mut self) {
        self.close_popups();
    }
}
