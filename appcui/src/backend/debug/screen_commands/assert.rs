use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct ScreenAssertCommand {
    value: u64,
}

impl ScreenAssertCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() != 1 {
            return Err(ParserError::new("Screen.Assert command has one parameters !"));
        }
        if let Some(hash) = parser.get_hash(0) {
            Ok(Self { value: hash })
        } else {
            Err(ParserError::new("Screen.Assert (invalid hash) --> use a hexadecimal format 0x...."))
        }
    }
    pub(crate) fn get_hash(&self) -> u64 {
        self.value
    }
}
