use super::ParserError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AssertPolicy {
    Panic,
    Print,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScreenOutputFormat {
    Ansi,
    Text
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    Key,
    Equal,
    Value,
    Separator,
}
pub(super) struct Settings {
    pub(super) screen_visible: bool,
    pub(super) screen_output_format: ScreenOutputFormat,
    pub(super) assert_policy: AssertPolicy,
    pub(super) settings_section_end_index: usize,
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
        if idx >= buf.len() {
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
                b'#' | b';' => {
                    idx = Self::skip_comment(buf, idx);
                }
                b'}' => {
                    if (expect == Expect::Separator) || (expect == Expect::Key) {
                        me.settings_section_end_index = idx + 1;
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
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => {
                    idx = Self::parse_word(buf, idx);
                    match expect {
                        Expect::Key => {
                            start_key = start;
                            end_key = idx;
                            expect = Expect::Equal;
                        }
                        Expect::Value => {
                            me.process_key_value(text, start_key, end_key, start, idx)?;
                            expect = Expect::Separator;
                        }
                        _ => return Self::error_expected(expect, text, start),
                    }
                }
                b'=' => match expect {
                    Expect::Equal => {
                        idx += 1;
                        expect = Expect::Value;
                    }
                    _ => return Self::error_expected(expect, text, start),
                },
                b',' | b'\n' | b'\r' => match expect {
                    Expect::Separator | Expect::Key => {
                        idx = Self::skip_separator(buf, idx);
                        expect = Expect::Key;
                    }
                    _ => return Self::error_expected(expect, text, start),
                },
                _ => return Self::error_expected(expect, text, start),
            }
        }
        Err(ParserError::from_text(
            "The settings section was not closed !",
            text,
            settings_section_start_index,
            settings_section_start_index + 1,
        ))
    }
    fn error_expected(expect: Expect, text: &str, start: usize) -> Result<Self, ParserError> {
        match expect {
            Expect::Key => Err(ParserError::from_text("Expected a key name", text, start, start + 1)),
            Expect::Equal => Err(ParserError::from_text("Expected an equal sign", text, start, start + 1)),
            Expect::Value => Err(ParserError::from_text("Expected a value", text, start, start + 1)),
            Expect::Separator => Err(ParserError::from_text("Expected a separator (new line or comma)", text, start, start + 1)),
        }
    }
    fn process_key_value(&mut self, text: &str, start_key: usize, end_key: usize, start_value: usize, end_value: usize) -> Result<(), ParserError> {
        let key = &text[start_key..end_key];
        let value = &text[start_value..end_value];
        if key.eq_ignore_ascii_case("screen.visible") {
            if value.eq_ignore_ascii_case("true") {
                self.screen_visible = true;
                return Ok(());
            }
            if value.eq_ignore_ascii_case("false") {
                self.screen_visible = false;
                return Ok(());
            }
            return Err(ParserError::from_text("Invalid 'screen.visible' value (should be true or false)", text, start_value, end_value));
        }
        if key.eq_ignore_ascii_case("assert.policy") {
            if value.eq_ignore_ascii_case("panic") {
                self.assert_policy = AssertPolicy::Panic;
                return Ok(());
            }
            if value.eq_ignore_ascii_case("print") {
                self.assert_policy = AssertPolicy::Print;
                return Ok(());
            }
            if value.eq_ignore_ascii_case("ignore") {
                self.assert_policy = AssertPolicy::Ignore;
                return Ok(());
            }
            return Err(ParserError::from_text("Invalid 'assert.policy' value (should be panic, print or ignore)", text, start_value, end_value));
        }
        if key.eq_ignore_ascii_case("screen.output") {
            if value.eq_ignore_ascii_case("ansi") {
                self.screen_output_format = ScreenOutputFormat::Ansi;
                return Ok(());
            }
            if value.eq_ignore_ascii_case("text") {
                self.screen_output_format = ScreenOutputFormat::Text;
                return Ok(());
            }
            return Err(ParserError::from_text("Invalid 'screen.output' value (should be ansi or text)", text, start_value, end_value));
        }
        Err(ParserError::from_text("Invalid settings key (accepted keys are 'screen.visible', 'assert.policy' or 'screen.output')", text, start_key, end_key))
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
        while idx < buf.len() && (buf[idx] == b' ' || buf[idx] == b'\t') {
            idx += 1;
        }
        idx
    }
    fn skip_separator(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && (buf[idx] == b',' || buf[idx] == b'\n' || buf[idx] == b'\r') {
            idx += 1;
        }
        idx
    }
    fn parse_word(buf: &[u8], idx: usize) -> usize {
        let mut idx = idx;
        while idx < buf.len() && (buf[idx].is_ascii_alphanumeric() || buf[idx] == b'_' || buf[idx] == b'-' || buf[idx] == b':' || buf[idx] == b'.') {
            idx += 1;
        }
        idx
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            screen_visible: true,
            assert_policy: AssertPolicy::Panic,
            screen_output_format: ScreenOutputFormat::Ansi,
            settings_section_end_index: 0,
        }
    }
}
