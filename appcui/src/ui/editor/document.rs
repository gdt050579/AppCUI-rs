use super::{Fold, Folds, LineCharIndex};
use ropey::iter::Chars;
use ropey::{Rope, RopeSlice};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const GROUP_TIME: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub(super) struct Change {
    pos: usize,
    removed: String,
    inserted: String,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum EditKind {
    Typing,
    Deleting,
    Other,
}

pub(super) struct Step<T> {
    pub(super) changes: Vec<Change>,
    pub(super) before: T,
    pub(super) after: T,
    kind: EditKind,
    time: Instant,
}

pub(super) struct History<T> {
    undo: VecDeque<Step<T>>,
    redo: Vec<Step<T>>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    pub(super) fn new(limit: usize) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            limit,
        }
    }

    pub(super) fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub(super) fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        while self.undo.len() > limit {
            self.undo.pop_front();
        }
        if limit == 0 {
            self.redo.clear();
        }
    }

    pub(super) fn record(&mut self, changes: Vec<Change>, before: T, after: T, kind: EditKind) {
        if changes.is_empty() || self.limit == 0 {
            return;
        }
        self.redo.clear();
        let now = Instant::now();
        if let Some(last) = self.undo.back_mut() {
            let word_ends = kind == EditKind::Typing
                && last
                    .changes
                    .last()
                    .and_then(|c| c.inserted.chars().last())
                    .is_some_and(|c| !c.is_whitespace())
                && changes.first().and_then(|c| c.inserted.chars().next()).is_some_and(char::is_whitespace);
            if kind != EditKind::Other && last.kind == kind && last.after == before && now.duration_since(last.time) < GROUP_TIME && !word_ends {
                last.changes.extend(changes);
                last.after = after;
                last.time = now;
                return;
            }
        }
        self.undo.push_back(Step {
            changes,
            before,
            after,
            kind,
            time: now,
        });
        if self.undo.len() > self.limit {
            self.undo.pop_front();
        }
    }

    pub(super) fn take_undo(&mut self) -> Option<Step<T>> {
        self.undo.pop_back()
    }

    pub(super) fn take_redo(&mut self) -> Option<Step<T>> {
        self.redo.pop()
    }

    pub(super) fn push_redo(&mut self, step: Step<T>) {
        self.redo.push(step);
    }

    pub(super) fn push_undo(&mut self, mut step: Step<T>) {
        step.kind = EditKind::Other;
        self.undo.push_back(step);
    }
}

pub(super) struct PosInfo {
    pub(super) line_index: u32,
    pub(super) line_char_index: LineCharIndex,
}
pub(super) struct Document {
    rope: ropey::Rope,
    folds: Folds,
    line_break: &'static str,
    changes: Vec<Change>,
}

impl Document {
    pub(super) fn new(text: &str) -> Self {
        let line_break = match text.find('\n') {
            Some(i) if i > 0 && text.as_bytes()[i - 1] == b'\r' => "\r\n",
            _ => "\n",
        };
        Self {
            rope: Rope::from(text),
            folds: Folds::new(),
            line_break,
            changes: Vec::new(),
        }
    }
    #[inline(always)]
    pub(super) fn line_break(&self) -> &'static str {
        self.line_break
    }
    pub(super) fn insert(&mut self, pos: usize, text: &str) {
        if !text.is_empty() {
            self.rope.insert(pos, text);
        }
    }
    pub(super) fn remove(&mut self, start: usize, end: usize) {
        if start < end {
            self.rope.remove(start..end);
        }
    }
    pub(super) fn replace(&mut self, start: usize, end: usize, text: &str) {
        if start < end || !text.is_empty() {
            self.changes.push(Change {
                pos: start,
                removed: self.slice(start, end).to_string(),
                inserted: text.to_string(),
            });
        }
        if self.folds.is_empty() {
            self.remove(start, end);
            self.insert(start, text);
            return;
        }
        let folds: Vec<(usize, usize, Fold)> = self
            .folds
            .folds()
            .into_iter()
            .map(|f| (self.line_to_char(f.start_line()), self.line_end_position(f.end_line()), f))
            .collect();
        self.remove(start, end);
        self.insert(start, text);
        let inserted = text.chars().count();
        let moved = |pos: usize| pos - (end - start) + inserted;
        self.folds.clear();
        for (header, line_end, fold) in folds {
            let first = if header >= end {
                self.position_to_line(moved(header))
            } else if header <= start {
                fold.start_line()
            } else {
                continue;
            };
            let last = if line_end >= end {
                self.position_to_line(moved(line_end))
            } else if line_end < start {
                fold.end_line()
            } else {
                self.position_to_line((start + inserted).saturating_sub(1))
            };
            if last <= first {
                continue;
            }
            if let Some(f) = Fold::new(first, last - first + 1, fold.is_folded()) {
                self.folds.add(f);
            }
        }
    }
    pub(super) fn slice(&self, start: usize, end: usize) -> RopeSlice<'_> {
        self.rope.slice(start..end)
    }
    pub(super) fn lines_count(&self) -> usize {
        self.rope.len_lines()
    }
    pub(super) fn line(&self, line_index: u32) -> RopeSlice<'_> {
        self.rope.line(line_index as usize)
    }
    pub(super) fn line_to_char(&self, line_index: u32) -> usize {
        self.rope.line_to_char(line_index as usize)
    }
    pub(super) fn chars_count(&self) -> usize {
        self.rope.len_chars()
    }
    pub(super) fn char(&self, char_index: usize) -> Option<char> {
        self.rope.get_char(char_index)
    }
    pub(super) fn chars_iter(&self, char_index: usize) -> Chars<'_> {
        self.rope.chars_at(char_index)
    }
    pub(super) fn position_to_line(&self, char_index: usize) -> u32 {
        self.rope.char_to_line(char_index) as u32
    }
    pub(super) fn line_end_position(&self, line: u32) -> usize {
        let start = self.line_to_char(line);
        let ln = self.line(line);
        let mut len = ln.len_chars();
        let mut it = ln.chars_at(len);
        match it.prev() {
            Some('\n') => {
                len -= 1;
                if it.prev() == Some('\r') {
                    len -= 1;
                }
            }
            Some('\r') => len -= 1,
            _ => {}
        }
        start + len
    }
    pub(super) fn char_to_pos_info(&self, char_index: usize) -> PosInfo {
        let line_index = self.position_to_line(char_index);
        let start = self.rope.line_to_char(line_index as usize);
        debug_assert!(char_index >= start);
        let line_char_index = LineCharIndex::new((char_index - start) as u32);
        PosInfo { line_index, line_char_index }
    }
    pub(super) fn find(&self, needle: &str, from: usize) -> Option<usize> {
        if needle.is_empty() {
            return None;
        }
        let from = from.min(self.chars_count());
        let tail = self.rope.slice(from..);
        if let Some(byte) = tail.to_string().find(needle) {
            return Some(from + tail.byte_to_char(byte));
        }
        let head = self.rope.slice(..from);
        head.to_string().find(needle).map(|byte| head.byte_to_char(byte))
    }
    pub(super) fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }
    pub(super) fn undo(&mut self, changes: &[Change]) -> usize {
        for c in changes.iter().rev() {
            self.replace(c.pos, c.pos + c.inserted.chars().count(), &c.removed);
        }
        self.changes.clear();
        changes.iter().map(|c| c.pos).min().unwrap_or(0).min(self.chars_count())
    }
    pub(super) fn redo(&mut self, changes: &[Change]) -> usize {
        for c in changes {
            self.replace(c.pos, c.pos + c.removed.chars().count(), &c.inserted);
        }
        self.changes.clear();
        changes.iter().map(|c| c.pos).min().unwrap_or(0).min(self.chars_count())
    }
    #[inline(always)]
    pub(super) fn folds(&self) -> &Folds {
        &self.folds
    }
    pub(super) fn folds_mut(&mut self) -> &mut Folds {
        &mut self.folds
    }
}
