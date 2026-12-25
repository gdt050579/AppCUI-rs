mod text;

use super::{PropertyDescriptor, Value};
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
    fn start(&mut self, prop: &'static PropertyDescriptor, value: &mut Value);
    fn paint(&self, value: &Value, surface: &mut Surface, theme: &Theme);
    fn on_key_pressed(&mut self, key: Key, character: char, value: &mut Value) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, value: &mut Value) -> EditResult;
    fn validate(&mut self, value: &mut Value) -> Result<(), String>;
}

pub(super) enum Editor {
    Text(TextEditor),
}

impl Editor {
    pub(super) fn start(&mut self, prop: &'static PropertyDescriptor, value: &mut Value) {
        match self {
            Editor::Text(editor) => editor.start(prop, value),
        }
    }

    pub(super) fn paint(&self, value: &Value, surface: &mut Surface, theme: &Theme) {
        match self {
            Editor::Text(editor) => editor.paint(value, surface, theme),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, value: &mut Value) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_key_pressed(key, character, value),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, value: &mut Value) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_mouse_event(event, value),
        }
    }

    pub(super) fn validate(&mut self, value: &mut Value) -> Result<(), String> {
        match self {
            Editor::Text(editor) => editor.validate(value),
        }
    }
}
