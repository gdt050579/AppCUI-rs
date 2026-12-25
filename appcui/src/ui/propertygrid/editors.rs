mod text;

use super::{PropertyDescriptor, Value};
use crate::prelude::*;

pub(super) use self::text::TextEditor;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) struct EditorLayout {
    pub(super) min: Size,
    pub(super) suggested: Size,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum EditResult {
    Ignored,
    Handled,
    Commit,
    Cancel,
}

pub(super) trait PropertyEditor {
    fn start(&mut self, prop: &'static PropertyDescriptor, value: &mut Value, cell: Size) -> EditorLayout;
    fn paint(&self, value: &Value, size: Size, surface: &mut Surface, theme: &Theme);
    fn on_key_pressed(&mut self, key: Key, character: char, value: &mut Value, size: Size) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, value: &mut Value, size: Size) -> EditResult;
    fn validate(&mut self, value: &mut Value) -> Result<(), String>;
}

pub(super) enum Editor {
    Text(TextEditor),
}

impl Editor {
    pub(super) fn start(&mut self, prop: &'static PropertyDescriptor, value: &mut Value, cell: Size) -> EditorLayout {
        match self {
            Editor::Text(editor) => editor.start(prop, value, cell),
        }
    }

    pub(super) fn paint(&self, value: &Value, size: Size, surface: &mut Surface, theme: &Theme) {
        match self {
            Editor::Text(editor) => editor.paint(value, size, surface, theme),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, value: &mut Value, size: Size) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_key_pressed(key, character, value, size),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, value: &mut Value, size: Size) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_mouse_event(event, value, size),
        }
    }

    pub(super) fn validate(&mut self, value: &mut Value) -> Result<(), String> {
        match self {
            Editor::Text(editor) => editor.validate(value),
        }
    }
}
