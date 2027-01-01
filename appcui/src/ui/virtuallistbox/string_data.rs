use crate::{graphics::CharAttribute, utils::{IsWideChar, TempVec}};

const TAB_WIDTH: u32 = 4;
pub(super) const NEW_LINE_MARKER: char = '↵';
pub(super) const CONTROL_CHAR_MARKER: char = '·';

type LineOffsets = TempVec<u16, 14>;

#[inline(always)]
pub(super) fn char_width(ch: char) -> u32 {
    match ch {
        '\t' => TAB_WIDTH,
        '\r' => 0,
        _ if ch.is_wide_char() => 2,
        _ => 1,
    }
}

struct LineBuilder<'a> {
    offsets: &'a mut LineOffsets,
    lines: usize,
    max_lines: usize,
    max_width: u32,
    end: Option<usize>,
}
impl LineBuilder<'_> {
    // starts a new line at byte `start`; returns false if the maximum number of lines was reached
    #[inline(always)]
    fn new_line(&mut self, previous_width: u32, start: usize) -> bool {
        self.max_width = self.max_width.max(previous_width);
        if self.lines == self.max_lines {
            self.end = Some(start);
            return false;
        }
        self.offsets.push(start as u16);
        self.lines += 1;
        true
    }
}

// computes where each display line of `text` starts (text must be at most u16::MAX bytes long)
// `offsets` is left empty for a single line; otherwise it holds the start of lines 1..N followed by the end of the last line
// returns (height, width, truncated) - truncated is true if there were more than `max_lines` lines
// `wrap_width` = 0 means no wrapping
fn layout(text: &str, multi_line: bool, wrap_width: u32, max_lines: u8, offsets: &mut LineOffsets) -> (u8, u16, bool) {
    debug_assert!(text.len() <= u16::MAX as usize);
    offsets.clear();
    let mut b = LineBuilder {
        offsets,
        lines: 1,
        max_lines: max_lines.max(1) as usize,
        max_width: 0,
        end: None,
    };
    let mut width = 0u32;
    let mut last_space: Option<(usize, u32)> = None;
    for (pos, ch) in text.char_indices() {
        if multi_line && ch == '\n' {
            if !b.new_line(width, pos + 1) {
                break;
            }
            width = 0;
            last_space = None;
            continue;
        }
        let cw = char_width(ch);
        if wrap_width > 0 && width + cw > wrap_width && width > 0 {
            if ch == ' ' {
                // the word before this space fits - the line ends here
                if !b.new_line(width, pos + 1) {
                    break;
                }
                width = 0;
                last_space = None;
                continue;
            }
            if let Some((space_pos, space_width)) = last_space.take() {
                if !b.new_line(space_width, space_pos + 1) {
                    break;
                }
                width -= space_width + 1;
            }
            if width + cw > wrap_width && width > 0 {
                if !b.new_line(width, pos) {
                    break;
                }
                width = 0;
            }
        }
        if ch == ' ' {
            last_space = Some((pos, width));
        }
        width += cw;
    }
    let truncated = b.end.is_some();
    if !truncated {
        b.max_width = b.max_width.max(width);
    }
    if b.lines > 1 || truncated {
        let end = b.end.unwrap_or(text.len());
        b.offsets.push(end as u16);
    }
    (b.lines as u8, b.max_width.min(u16::MAX as u32) as u16, truncated)
}

#[derive(Default)]
pub(super) struct StringData {
    text: String,
    lines: LineOffsets,
    truncated: bool,
    clipped: bool,
    attr: Option<CharAttribute>,
    icon: [char;2],
}

impl StringData {
    // stores (at most u16::MAX bytes of) `value` and computes its lines; returns (height, width)
    pub(super) fn set(&mut self, value: &str, attr: Option<CharAttribute>, icon: [char; 2], multi_line: bool, wrap_width: u32, max_lines: u8) -> (u8, u16) {
        self.attr = attr;
        self.icon = icon;
        let mut len = value.len().min(u16::MAX as usize);
        while !value.is_char_boundary(len) {
            len -= 1;
        }
        self.text.clear();
        self.text.push_str(&value[..len]);
        self.clipped = len < value.len();
        self.update_lines(multi_line, wrap_width, max_lines)
    }

    // recomputes the lines (e.g. after a resize) without changing the text; returns (height, width)
    pub(super) fn update_lines(&mut self, multi_line: bool, wrap_width: u32, max_lines: u8) -> (u8, u16) {
        let (height, width, truncated) = layout(&self.text, multi_line, wrap_width, max_lines, &mut self.lines);
        self.truncated = truncated;
        (height, width)
    }

    #[inline(always)]
    pub(super) fn attr(&self) -> Option<CharAttribute> {
        self.attr
    }

    #[inline(always)]
    pub(super) fn icon(&self) -> [char; 2] {
        self.icon
    }

    #[inline(always)]
    pub(super) fn lines_count(&self) -> usize {
        self.lines.len().max(1)
    }

    // true if not all of the text is shown (too many lines or longer than u16::MAX bytes)
    #[inline(always)]
    pub(super) fn is_truncated(&self) -> bool {
        self.truncated || self.clipped
    }

    // the raw text of line `index` (it may end with the separator: '\n', "\r\n" or the space where the line was wrapped)
    pub(super) fn line(&self, index: usize) -> &str {
        let offsets = self.lines.as_slice();
        if offsets.is_empty() {
            return if index == 0 { &self.text } else { "" };
        }
        if index >= offsets.len() {
            return "";
        }
        let start = if index == 0 { 0 } else { offsets[index - 1] as usize };
        &self.text[start..offsets[index] as usize]
    }
}
