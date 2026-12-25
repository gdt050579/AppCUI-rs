mod text;

use super::{PropertyKind, Value};
use crate::prelude::*;

pub(super) use self::text::TextEditor;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum EditResult {
    Ignored,
    Handled,
    Commit,
    Cancel,
}

pub(super) trait PropertyEditor {
    fn start(&mut self, kind: PropertyKind, value: &Value, text: &mut String);
    fn paint(&self, text: &str, surface: &mut Surface, theme: &Theme);
    fn on_key_pressed(&mut self, key: Key, character: char, text: &mut String) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, text: &mut String) -> EditResult;
    fn value(&self, text: &str) -> Result<Value, String>;
}

pub(super) enum Editor {
    Text(TextEditor),
}

impl Editor {
    pub(super) fn start(&mut self, kind: PropertyKind, value: &Value, text: &mut String) {
        match self {
            Editor::Text(editor) => editor.start(kind, value, text),
        }
    }

    pub(super) fn paint(&self, text: &str, surface: &mut Surface, theme: &Theme) {
        match self {
            Editor::Text(editor) => editor.paint(text, surface, theme),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, text: &mut String) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_key_pressed(key, character, text),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, text: &mut String) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_mouse_event(event, text),
        }
    }

    pub(super) fn value(&self, text: &str) -> Result<Value, String> {
        match self {
            Editor::Text(editor) => editor.value(text),
        }
    }
}
