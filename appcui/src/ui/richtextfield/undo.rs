use crate::prelude::*;
use crate::ui::components::{CharClass, TextFieldSelection};

pub(super) const MAX_UNDO_DEPTH: usize = 200;

#[derive(Clone)]
pub(super) enum UndoOp {
    Insert {
        pos: usize,
        chars: Vec<Character>,
    },
    Delete {
        pos: usize,
        chars: Vec<Character>,
    },
    Replace {
        pos: usize,
        old_chars: Vec<Character>,
        new_chars: Vec<Character>,
    },
}

#[derive(Clone)]
pub(super) struct UndoEntry {
    pub op: UndoOp,
    pub cursor_before: usize,
    pub cursor_after: usize,
    pub selection_before: TextFieldSelection,
    pub selection_after: TextFieldSelection,
}

#[derive(Clone, PartialEq)]
pub(super) enum LastAction {
    None,
    AddChar(CharClass),
    Delete,
    Other,
}
