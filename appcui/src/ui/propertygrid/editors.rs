mod text;

use super::{PropertyDescriptor, StoredValue};
use crate::prelude::*;

pub(super) use self::text::TextEditor;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) struct EditorLayout {
    pub(super) min_width: u8,
    pub(super) min_height: u8,
    pub(super) prefered_hight: u8,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum EditResult {
    Ignored,
    Handled,
    Commit,
    Cancel,
}

pub(super) struct EditorContext {
    pub(super) prop: &'static PropertyDescriptor,
    pub(super) size: Size,
    pub(super) value: StoredValue,
    // TBD: arena should be added as well or a propertyvalue instead of a storedvalue
}

pub(super) trait PropertyEditor {
    fn init(&mut self, ctx: &mut EditorContext);
    fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext);
    fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext) -> EditResult;
    fn validate(&mut self, ctx: &mut EditorContext) -> Result<(), String>;
}

pub(super) enum Editor {
    Text(TextEditor),
}

impl Editor {
    pub(super) fn init(&mut self, ctx: &mut EditorContext) {
        match self {
            Editor::Text(editor) => editor.init(ctx),
        }
    }

    pub(super) fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext) {
        match self {
            Editor::Text(editor) => editor.paint(surface, theme, ctx),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_key_pressed(key, character, ctx),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext) -> EditResult {
        match self {
            Editor::Text(editor) => editor.on_mouse_event(event, ctx),
        }
    }

    pub(super) fn validate(&mut self, ctx: &mut EditorContext) -> Result<(), String> {
        match self {
            Editor::Text(editor) => editor.validate(ctx),
        }
    }

    pub(super) fn layout(&self, prop: &'static PropertyDescriptor) -> EditorLayout {
        match self {
            Editor::Text(_) => TextEditor::layout(prop),
        }
    }
}
