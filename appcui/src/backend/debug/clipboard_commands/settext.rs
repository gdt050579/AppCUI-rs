use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct ClipboardSetTextCommand {
    text: String,
}

impl ClipboardSetTextCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() != 1 {
            return Err(ParserError::new("Clipboard.SetText command must have one parameter !"));
        }

        Ok(Self {
            text: parser.get_string(0).unwrap(),
        })
    }
    pub(crate) fn get_text(&self) -> &str {
        &self.text
    }
}
