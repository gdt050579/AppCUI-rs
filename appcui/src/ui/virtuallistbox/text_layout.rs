use crate::utils::IsWideChar;

const TAB_WIDTH: u32 = 4;
pub(super) const NEW_LINE_MARKER: char = '↵';
pub(super) const CONTROL_CHAR_MARKER: char = '·';

#[inline(always)]
pub(super) fn char_width(ch: char) -> u32 {
    match ch {
        '\t' => TAB_WIDTH,
        '\r' => 0,
        _ if ch.is_wide_char() => 2,
        _ => 1,
    }
}

#[inline(always)]
fn str_width(text: &str) -> u32 {
    text.chars().map(char_width).sum()
}

// calls `f` with every display line of `text` and its width; `f` returns false to stop
// `wrap_width` = 0 means no wrapping
pub(super) fn visit_lines<F>(text: &str, multi_line: bool, wrap_width: u32, mut f: F)
where
    F: FnMut(&str, u32) -> bool,
{
    if multi_line {
        for line in text.split('\n') {
            if !visit_logical_line(line, wrap_width, &mut f) {
                return;
            }
        }
    } else {
        visit_logical_line(text, wrap_width, &mut f);
    }
}

fn visit_logical_line<F>(line: &str, wrap_width: u32, f: &mut F) -> bool
where
    F: FnMut(&str, u32) -> bool,
{
    if wrap_width == 0 {
        return f(line, str_width(line));
    }
    let mut start = 0;
    let mut width = 0;
    let mut last_space: Option<(usize, u32)> = None;
    for (pos, ch) in line.char_indices() {
        let cw = char_width(ch);
        if width + cw > wrap_width && width > 0 {
            if let Some((space_pos, space_width)) = last_space.take() {
                if !f(&line[start..space_pos], space_width) {
                    return false;
                }
                start = space_pos + 1;
                width -= space_width + 1;
            }
            if width + cw > wrap_width && width > 0 {
                if !f(&line[start..pos], width) {
                    return false;
                }
                start = pos;
                width = 0;
            }
        }
        if ch == ' ' {
            last_space = Some((pos, width));
        }
        width += cw;
    }
    f(&line[start..], width)
}

// returns (height, width, truncated) of `text`, with at most `max_lines` lines
pub(super) fn measure(text: &str, multi_line: bool, wrap_width: u32, max_lines: u8) -> (u8, u16, bool) {
    let max_lines = max_lines.max(1) as u32;
    let mut lines = 0u32;
    let mut width = 0u32;
    let mut truncated = false;
    visit_lines(text, multi_line, wrap_width, |_, w| {
        if lines == max_lines {
            truncated = true;
            return false;
        }
        lines += 1;
        width = width.max(w);
        true
    });
    (lines.max(1) as u8, width.min(u16::MAX as u32) as u16, truncated)
}
