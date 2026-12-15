use super::super::{CommandParser, ParserError};

/// `Timer.Tick(n)` - delivers `n` ticks to every running timer.
///
/// In a debug script timers do not run on their own threads (they would make the
/// tests depend on real time). Each tick is a round in which every running timer
/// receives its next tick value, and every tick is processed as a separate event,
/// the same way it would be in a real run.
pub(crate) struct TimerTickCommand {
    count: u32,
}

impl TimerTickCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() != 1 {
            return Err(ParserError::new("Timer.Tick command requires one parameter (the number of ticks)"));
        }
        let count = parser.get_i32(0);
        if count.is_none() {
            return Err(ParserError::new(
                "The parameter for Timer.Tick command should be the number of ticks (a numerical value)",
            ));
        }
        let count = count.unwrap();
        if !(1..=100000).contains(&count) {
            return Err(ParserError::new(
                "The number of ticks for Timer.Tick command must be between 1 and 100000",
            ));
        }
        Ok(Self { count: count as u32 })
    }
    #[inline(always)]
    pub(crate) fn get_count(&self) -> u32 {
        self.count
    }
}
