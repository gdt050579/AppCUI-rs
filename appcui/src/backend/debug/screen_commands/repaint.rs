use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct ScreenRepaintCommand;

impl ScreenRepaintCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() > 0 {
            return Err(ParserError::new("Screen.Repaint() command has no parameters !"));
        }
        Ok(Self)
    }
}
