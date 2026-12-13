use super::super::{CommandParser, ParserError};
use crate::system::{TimerSlotStatus, TimerStatus};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum TimerTarget {
    Slot(usize),
    All,
}

/// `Timer.Assert(state, slot)` or `Timer.Assert(state, all)`, where state is `running`, `paused` or `stopped`.
///
/// * `slot` - the timer in that slot has that state. A slot names a place, not a timer: once a timer
///   stops, its slot can be reused by the next timer that is created. `stopped` also matches an empty slot.
/// * `all` - every timer has that state. `running` and `paused` fail if there is no timer at all
///   (so a test notices a timer that was never created); `stopped` passes when there is none.
///
/// When the check fails, the error lists every timer (slot, state, tick and owner control), which is
/// also the way to find out which slot a timer uses.
pub(crate) struct TimerAssertCommand {
    state: TimerStatus,
    target: TimerTarget,
}

impl TimerAssertCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() != 2 {
            return Err(ParserError::new(
                "Timer.Assert command requires two parameters: the state (running, paused or stopped) and a slot number or 'all'",
            ));
        }
        let state = match parser.get_param(0).unwrap_or_default().to_lowercase().as_str() {
            "running" => TimerStatus::Running,
            "paused" => TimerStatus::Paused,
            "stopped" => TimerStatus::Stopped,
            _ => {
                return Err(ParserError::new(
                    "The first parameter of Timer.Assert command must be 'running', 'paused' or 'stopped'",
                ))
            }
        };
        let target = parser.get_param(1).unwrap_or_default();
        let target = if target.eq_ignore_ascii_case("all") {
            TimerTarget::All
        } else {
            match parser.get_i32(1) {
                Some(slot) if (0..=255).contains(&slot) => TimerTarget::Slot(slot as usize),
                _ => {
                    return Err(ParserError::new(
                        "The second parameter of Timer.Assert command must be a slot number (between 0 and 255) or 'all'",
                    ))
                }
            }
        };
        Ok(Self { state, target })
    }

    /// Checks the timers; on failure returns the error message (with the list of all timers).
    pub(crate) fn check(&self, timers: &[TimerSlotStatus]) -> Result<(), String> {
        let problem = match self.target {
            TimerTarget::Slot(slot) => match timers.iter().find(|t| t.slot == slot) {
                None if self.state == TimerStatus::Stopped => None,
                None => Some(format!("slot {slot} is empty")),
                Some(t) if t.status == self.state => None,
                Some(t) => Some(format!("slot {slot} is {}", t.status.name())),
            },
            TimerTarget::All => {
                if timers.is_empty() {
                    if self.state == TimerStatus::Stopped {
                        None
                    } else {
                        Some("there is no timer".to_string())
                    }
                } else {
                    let wrong: Vec<String> = timers
                        .iter()
                        .filter(|t| t.status != self.state)
                        .map(|t| format!("slot {} is {}", t.slot, t.status.name()))
                        .collect();
                    if wrong.is_empty() {
                        None
                    } else {
                        Some(wrong.join(", "))
                    }
                }
            }
        };
        match problem {
            None => Ok(()),
            Some(problem) => Err(format!(
                "Timer.Assert({}, {}) failed: {}. Timers: {}",
                self.state.name(),
                match self.target {
                    TimerTarget::Slot(slot) => slot.to_string(),
                    TimerTarget::All => "all".to_string(),
                },
                problem,
                Self::describe(timers)
            )),
        }
    }

    fn describe(timers: &[TimerSlotStatus]) -> String {
        if timers.is_empty() {
            return "none".to_string();
        }
        timers
            .iter()
            .map(|t| {
                let owner = match t.control {
                    Some(index) => format!("control {index}"),
                    None => "no control yet".to_string(),
                };
                format!("slot {} = {}, tick {}, {}", t.slot, t.status.name(), t.tick, owner)
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}
