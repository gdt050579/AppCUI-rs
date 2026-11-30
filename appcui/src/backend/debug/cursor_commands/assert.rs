use super::super::command_parser::{CommandParser, ParserError};
use crate::graphics::Point;

pub(crate) struct CursorAssertCommand {
    point: Point,
}
impl CursorAssertCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() == 1 {
            let param = parser.get_param(0).unwrap_or("");
            if !param.eq_ignore_ascii_case("hidden") {
                return Err(ParserError::new("Cursor.Assert can be used in two forms: Cursor.Assert(hidden) or Cursor.Assert(false) - to check if a cursor is hidden, or Cursor.Assert(x,y) to check if a cursor is at a specified position. In this case, Cursor.Assert it is used with one parameter that is neither 'false' nor 'hidden'"));
            }
            return Ok(Self { point: Point::new(-1,-1) });
        }
        if parser.get_params_count() == 2 {
            let x = parser.get_i32(0);
            let y = parser.get_i32(1);
            if x.is_none() {
                return Err(ParserError::new("Invalid numerical value for the 'x' coordonate of the cursor !"));
            }
            if y.is_none() {
                return Err(ParserError::new("Invalid numerical value for the 'y' coordonate of the cursor !"));
            }
            return Ok(Self {
                point: Point::new(x.unwrap(), y.unwrap()),
            });
        }
        Err(ParserError::new("Cursor.Assert can be used in two forms: Cursor.Assert(hidden) or Cursor.Assert(false) - to check if a cursor is hidden, or Cursor.Assert(x,y) to check if a cursor is at a specified position."))
    }
    pub(crate) fn get_point(&self) -> Point {
        self.point
    }
}
