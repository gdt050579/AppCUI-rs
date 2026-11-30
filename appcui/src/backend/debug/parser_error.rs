#[derive(Debug)]
pub(super) struct ParserError {
    error: String,
    line: String,
    start: Option<usize>,
    end: Option<usize>,
}
impl ParserError {
    pub(super) fn from_parser(error: &str, line: &str, start: Option<usize>, end: Option<usize>) -> Self {
        Self {
            error: String::from(error),
            line: String::from(line),
            start,
            end,
        }
    }
    pub(super) fn from_text(error: &str, text: &str, start: usize, end: usize) -> Self {
        let mut start_line = start;
        while start_line > 0 && (text.as_bytes()[start_line-1] != b'\n') && (text.as_bytes()[start_line-1] != b'\r') {
            start_line -= 1;
        }
        let mut end_line = end;
        while end_line < text.len() && (text.as_bytes()[end_line] != b'\n') && (text.as_bytes()[end_line] != b'\r') {
            end_line += 1;
        }
        Self::from_parser(error, &text[start_line..end_line], Some(start - start_line), Some(end - start_line))
    }
    pub(super) fn new(error: &str) -> Self {
        Self {
            error: String::from(error),
            line: String::new(),
            start: None,
            end: None,
        }
    }
    pub(super) fn get_error(&self) -> &str {
        self.error.as_str()
    }
    pub(super) fn as_string(&self) -> String {
        let mut err = String::with_capacity(256);
        err.push_str("Command parsing error: ");
        err.push_str(self.get_error());
        err.push_str("\n for line: \"");
        err.push_str(self.line.as_str());
        err.push_str("\"\n");
        if let (Some(s), Some(e)) = (self.start, self.end) {
            // add 12 spaces
            for _ in 0..12 {
                err.push(' ');
            }
            for (index, _) in self.line.as_str().char_indices() {
                if (index >= s) && (index < e) {
                    err.push('^');
                } else {
                    err.push(' ');
                }
            }
            err.push('\n');
        }
        err
    }
}