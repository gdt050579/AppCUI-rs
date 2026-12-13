use crate::prelude::*;
use std::collections::HashMap;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Command {
    Left,
    SelectLeft,
    Right,
    SelectRight,
    Up,
    SelectUp,
    Down,
    SelectDown,
    PageUp,
    SelectPageUp,
    PageDown,
    SelectPageDown,
    WordLeft,
    SelectWordLeft,
    WordRight,
    SelectWordRight,
    LineStart,
    SelectLineStart,
    LineEnd,
    SelectLineEnd,
    DocumentStart,
    SelectDocumentStart,
    DocumentEnd,
    SelectDocumentEnd,
    ScrollUp,
    ScrollDown,
    SelectAll,
    KeepPrimaryCaret,
    NewLine,
    Tab,
    IndentLines,
    OutdentLines,
    DeleteLeft,
    DeleteRight,
    DeleteWordLeft,
    DeleteWordRight,
    ToggleOverwrite,
    Copy,
    Cut,
    Paste,
    MoveLinesUp,
    MoveLinesDown,
    DuplicateLinesUp,
    DuplicateLinesDown,
    DeleteLines,
    SelectLines,
    SelectNextOccurrence,
    ToggleComment,
    ToggleBlockComment,
    ToggleFold,
    ToggleWordWrap,
    Undo,
    Redo,
}

const DEFAULTS: &[(Command, &str)] = &[
    (Command::Left, "Left"),
    (Command::SelectLeft, "Shift+Left"),
    (Command::Right, "Right"),
    (Command::SelectRight, "Shift+Right"),
    (Command::Up, "Up"),
    (Command::SelectUp, "Shift+Up"),
    (Command::Down, "Down"),
    (Command::SelectDown, "Shift+Down"),
    (Command::PageUp, "PageUp"),
    (Command::SelectPageUp, "Shift+PageUp"),
    (Command::PageDown, "PageDown"),
    (Command::SelectPageDown, "Shift+PageDown"),
    (Command::WordLeft, "Ctrl+Left"),
    (Command::SelectWordLeft, "Ctrl+Shift+Left"),
    (Command::WordRight, "Ctrl+Right"),
    (Command::SelectWordRight, "Ctrl+Shift+Right"),
    (Command::LineStart, "Home"),
    (Command::SelectLineStart, "Shift+Home"),
    (Command::LineEnd, "End"),
    (Command::SelectLineEnd, "Shift+End"),
    (Command::DocumentStart, "Ctrl+Home"),
    (Command::SelectDocumentStart, "Ctrl+Shift+Home"),
    (Command::DocumentEnd, "Ctrl+End"),
    (Command::SelectDocumentEnd, "Ctrl+Shift+End"),
    (Command::ScrollUp, "Ctrl+Up"),
    (Command::ScrollDown, "Ctrl+Down"),
    (Command::SelectAll, "Ctrl+A"),
    (Command::KeepPrimaryCaret, "Escape"),
    (Command::NewLine, "Enter"),
    (Command::Tab, "Tab"),
    (Command::IndentLines, "Alt+Right"),
    (Command::OutdentLines, "Shift+Tab | Alt+Left"),
    (Command::DeleteLeft, "Backspace"),
    (Command::DeleteRight, "Delete"),
    (Command::DeleteWordLeft, "Ctrl+Backspace"),
    (Command::DeleteWordRight, "Ctrl+Delete"),
    (Command::ToggleOverwrite, "Insert"),
    (Command::Copy, "Ctrl+C | Ctrl+Insert"),
    (Command::Cut, "Ctrl+X | Shift+Delete"),
    (Command::Paste, "Ctrl+V | Ctrl+Shift+V | Shift+Insert"),
    (Command::MoveLinesUp, "Alt+Up"),
    (Command::MoveLinesDown, "Alt+Down"),
    (Command::DuplicateLinesUp, "Alt+Shift+Up"),
    (Command::DuplicateLinesDown, "Alt+Shift+Down"),
    (Command::DeleteLines, "Ctrl+Shift+K"),
    (Command::SelectLines, "Ctrl+L"),
    (Command::SelectNextOccurrence, "Ctrl+D"),
    (Command::ToggleComment, "Ctrl+K"),
    (Command::ToggleBlockComment, "Alt+Shift+A"),
    (Command::ToggleFold, "Alt+F"),
    (Command::ToggleWordWrap, "Alt+Z"),
    (Command::Undo, "Ctrl+Z"),
    (Command::Redo, "Ctrl+Y | Ctrl+Shift+Z"),
];

pub(super) struct Shortcuts {
    keys: HashMap<u16, Command>,
}

impl Shortcuts {
    pub(super) fn new() -> Self {
        let mut shortcuts = Self { keys: HashMap::new() };
        shortcuts.reset();
        shortcuts
    }

    pub(super) fn reset(&mut self) {
        self.keys.clear();
        for &(command, keys) in DEFAULTS {
            for key in parse_keys(keys).unwrap_or_default() {
                self.keys.insert(key.value(), command);
            }
        }
    }

    #[inline(always)]
    pub(super) fn command(&self, key: Key) -> Option<Command> {
        self.keys.get(&key.value()).copied()
    }

    pub(super) fn set(&mut self, command: Command, keys: &str) -> bool {
        let Some(keys) = parse_keys(keys) else {
            return false;
        };
        self.keys.retain(|_, c| *c != command);
        for key in keys {
            self.keys.insert(key.value(), command);
        }
        true
    }

    pub(super) fn get(&self, command: Command) -> String {
        let mut keys: Vec<u16> = self.keys.iter().filter(|(_, c)| **c == command).map(|(k, _)| *k).collect();
        keys.sort_unstable();
        let names: Vec<String> = keys.into_iter().map(|k| key_from_value(k).to_string()).collect();
        names.join(" | ")
    }

    pub(super) fn commands() -> impl Iterator<Item = Command> {
        DEFAULTS.iter().map(|&(command, _)| command)
    }
}

fn key_from_value(value: u16) -> Key {
    Key::new(KeyCode::from((value & 0xFF) as u8), KeyModifier::from((value >> 8) as u8))
}

fn parse_keys(text: &str) -> Option<Vec<Key>> {
    text.split('|').map(str::trim).filter(|k| !k.is_empty()).map(parse_key).collect()
}

fn parse_key(text: &str) -> Option<Key> {
    let mut modifier = KeyModifier::None;
    let mut code = None;
    for part in text.split('+').map(str::trim) {
        if part.eq_ignore_ascii_case("Ctrl") {
            modifier |= KeyModifier::Ctrl;
        } else if part.eq_ignore_ascii_case("Alt") {
            modifier |= KeyModifier::Alt;
        } else if part.eq_ignore_ascii_case("Shift") {
            modifier |= KeyModifier::Shift;
        } else if code.is_none() {
            code = (1..64u8).map(KeyCode::from).find(|c| c.name().eq_ignore_ascii_case(part));
            code?;
        } else {
            return None;
        }
    }
    Some(Key::new(code?, modifier))
}
