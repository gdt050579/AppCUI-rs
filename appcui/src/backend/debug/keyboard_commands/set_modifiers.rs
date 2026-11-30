use std::collections::VecDeque;

use crate::{
    input::KeyModifier,
    system::{KeyModifierChangedEvent, SystemEvent},
};

use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct KeyboardSetModifiersCommand {
    modifier: KeyModifier,
}

impl KeyboardSetModifiersCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        let pcount = parser.get_params_count();
        if pcount != 1 {
            return Err(ParserError::new(
                "Keyboard.SetModifiers command requires one parameter - a string that is a combination between `'Ctrl'`, `'Alt'`, `'Shift'` separated by `+` or `'None'`",
            ));
        }
        let k = parser.get_keymodifier(0);
        if let Some(modifier) = k {
            Ok(Self { modifier })
        } else {
            Err(ParserError::new(
                "First parameter for Keyboard.SetModifiers is not a valid combination (it must be a combination between `'Ctrl'`, `'Alt'`, `'Shift'` separated by `+` or `'None'`)",
            ))
        }
    }
    pub(crate) fn generate_event(&self, sys_events: &mut VecDeque<SystemEvent>, old_state: KeyModifier) {
        sys_events.push_back(SystemEvent::KeyModifierChanged(KeyModifierChangedEvent {
            new_state: self.modifier,
            old_state,
        }));
    }
}
