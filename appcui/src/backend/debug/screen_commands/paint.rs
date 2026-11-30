use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct ScreenPaintCommand {
    title: String,
}

impl ScreenPaintCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() > 1 {
            return Err(ParserError::new("Screen.Paint command has one optional parameter (the title) !"));
        }
        if parser.get_params_count() == 1 {
            Ok(Self {
                title: String::from(parser.get_param(0).unwrap()),
            })
        } else {
            Ok(Self {
                title: String::new(),
            })
        }
    }
    pub(crate) fn get_title(&self) -> &str {
        &self.title
    }
}
