use super::{Fold, Folds, LineCharIndex};
use ropey::iter::Chars;
use ropey::{Rope, RopeSlice};

pub(super) struct PosInfo {
    pub(super) line_index: u32,
    pub(super) line_char_index: LineCharIndex,
}
pub(super) struct Document {
    rope: ropey::Rope,
    folds: Folds,
    line_break: &'static str,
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
    #[inline(always)]
    pub(super) fn folds(&self) -> &Folds {
        &self.folds
    }
    pub(super) fn folds_mut(&mut self) -> &mut Folds {
        &mut self.folds
    }
}
