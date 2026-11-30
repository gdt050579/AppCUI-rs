use super::ParserError;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    Key,
    Equal,
    Value,
    Separator,
}
pub(super) struct Settings {
    pub(super) paint_enabled: bool,
    pub(super) settings_secion_end_index: usize,
}
impl Settings {
    pub(super) fn new(text: &str) -> Result<Self, ParserError> {
        /* format is { key = value, key = value, ... }
           that could be separated by commas or new lines
        */
        let mut me = Self::default();
        let buf = text.as_bytes();
        let mut idx = 0;
        // skip all white-spaces and see if we have a {
        while (idx < buf.len()) && (buf[idx].is_ascii_whitespace()) {
            idx += 1;
        }
        if idx < buf.len() && buf[idx] != b'{' {
            // return the default settings
            return Ok(me);
        }
        let settings_section_start_index = idx;
        idx += 1;
        let mut expect = Expect::Key;
        let mut start_key = 0;
        let mut end_key = 0;
        while idx < buf.len() {
            let start = idx;
            match buf[idx] {
                b' ' | b'\t' => {
                    idx = Self::skip_spaces(buf, idx);
                }
                b'/' if idx + 1 < buf.len() && buf[idx + 1] == b'/' => {
                    idx = Self::skip_comment(buf, idx);
                }
                b'#' => {
                    idx = Self::skip_comment(buf, idx);
                }
                b'}' => {
                    if (expect == Expect::Separator) || (expect == Expect::Key) {
                        me.settings_secion_end_index = idx + 1;
                        return Ok(me);
                    } else {
                        return Err(ParserError::from_text(
                            "The settings section finished unexpectedly !",
                            text,
                            start,
                            start + 1,
                        ));
                    }
                }
                b'a'..=b'z' | b'A'..=b'Z' => {
                    idx = Self::parse_word(buf, idx);
                    match expect {
                        Expect::Key => {
                            start_key = start;
                            end_key = idx;
                            expect = Expect::Equal;
                        }
                        Expect::Equal => return Err(ParserError::from_text("Expected an equal sign", text, start, start + 1)),
                        Expect::Value => {
                            me.process_key_value(text, start_key, end_key, start, idx)?;
                            expect = Expect::Separator;
                        }
                        Expect::Separator => return Err(ParserError::from_text("Expected a separator (new line or comma)", text, start, start + 1)),
                    }
                }
                b'=' => {
                    if expect == Expect::Equal {
                        idx += 1;
                        expect = Expect::Value;
                    } else {
                        return Err(ParserError::from_text("Expected an equal sign", text, start, start + 1));
                    }
                }
                b',' | b'\n' | b'\r' => {
                    if expect == Expect::Separator {
                        idx = Self::skip_separator(buf, idx);
                        expect = Expect::Key;
                    } else {
                        return Err(ParserError::from_text("Expected separator (new line or comma)", text, start, start + 1));
                    }
                }
                _ => {
                    return Err(match expect {
                        Expect::Key => ParserError::from_text("Expected a key name", text, start, start + 1),
                        Expect::Equal => ParserError::from_text("Expected an equal sign", text, start, start + 1),
                        Expect::Value => ParserError::from_text("Expected a value", text, start, start + 1),
                        Expect::Separator => ParserError::from_text("Expected a separator (new line or comma)", text, start, start + 1),
                    });
                }
            }
        }
        Err(ParserError::from_text(
            "The settings section was not closed !",
            text,
            settings_section_start_index,
            settings_section_start_index + 1,
        ))
    }
    fn process_key_value(&mut self, text: &str, start_key: usize, end_key: usize, start_value: usize, end_value: usize) -> Result<(), ParserError> {
        todo!()
    }
    fn skip_comment(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && (buf[idx] != b'\n' && buf[idx] != b'\r') {
            idx += 1;
        }
        idx
    }
    fn skip_spaces(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && (buf[idx] == b' ' || buf[idx] == b'\n') {
            idx += 1;
        }
        idx
    }
    fn skip_separator(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && (buf[idx] == b',' || buf[idx] == b'\n') || buf[idx] == b'\r' {
            idx += 1;
        }
        idx
    }
    fn parse_word(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && buf[idx].is_ascii_alphabetic() {
            idx += 1;
        }
        idx
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            paint_enabled: true,
            settings_secion_end_index: 0,
        }
    }
}
