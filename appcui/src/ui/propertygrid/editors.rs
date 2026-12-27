mod boolean;
mod char;
mod color;
mod enumeration;
mod flags;
mod key;
mod text;

use super::{Arena, PropertyDescriptor, PropertyKind, StoredValue};
use crate::prelude::*;

pub(super) use self::boolean::BoolEditor;
pub(super) use self::char::CharEditor;
pub(super) use self::color::ColorEditor;
pub(super) use self::enumeration::EnumEditor;
pub(super) use self::flags::FlagsEditor;
pub(super) use self::key::KeyEditor;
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

#[derive(Copy, Clone)]
pub(super) struct EditorContext {
    pub(super) prop: &'static PropertyDescriptor,
    pub(super) size: Size,
    pub(super) value: StoredValue,
}

pub(super) trait PropertyEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut Arena);
    fn resize(&mut self, _size: Size) {}
    fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &Arena);
    fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult;
    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut Arena) -> Result<(), String>;
    fn cancel(&mut self, _ctx: &mut EditorContext, _arena: &mut Arena) {}
}

pub(super) enum Editor {
    Bool(BoolEditor),
    Char(CharEditor),
    Color(ColorEditor),
    Enum(EnumEditor),
    Flags(FlagsEditor),
    Key(KeyEditor),
    Text(TextEditor),
}

impl Editor {
    pub(super) fn new(kind: PropertyKind) -> Option<Editor> {
        match kind {
            PropertyKind::Bool => Some(Editor::Bool(BoolEditor::default())),
            PropertyKind::Char => Some(Editor::Char(CharEditor::default())),
            PropertyKind::Color => Some(Editor::Color(ColorEditor::default())),
            PropertyKind::Enum(_) => Some(Editor::Enum(EnumEditor::default())),
            PropertyKind::Flags(_) => Some(Editor::Flags(FlagsEditor::default())),
            PropertyKind::Key => Some(Editor::Key(KeyEditor::default())),
            PropertyKind::String | PropertyKind::Integer(_) | PropertyKind::Unsigned(_) | PropertyKind::Float(_) | PropertyKind::Size | PropertyKind::Point => Some(Editor::Text(TextEditor::default())),
            _ => None,
        }
    }

    pub(super) fn init(&mut self, ctx: &mut EditorContext, arena: &mut Arena) {
        match self {
            Editor::Bool(editor) => editor.init(ctx, arena),
            Editor::Char(editor) => editor.init(ctx, arena),
            Editor::Color(editor) => editor.init(ctx, arena),
            Editor::Enum(editor) => editor.init(ctx, arena),
            Editor::Flags(editor) => editor.init(ctx, arena),
            Editor::Key(editor) => editor.init(ctx, arena),
            Editor::Text(editor) => editor.init(ctx, arena),
        }
    }

    pub(super) fn resize(&mut self, size: Size) {
        match self {
            Editor::Bool(editor) => editor.resize(size),
            Editor::Char(editor) => editor.resize(size),
            Editor::Color(editor) => editor.resize(size),
            Editor::Enum(editor) => editor.resize(size),
            Editor::Flags(editor) => editor.resize(size),
            Editor::Key(editor) => editor.resize(size),
            Editor::Text(editor) => editor.resize(size),
        }
    }

    pub(super) fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &Arena) {
        match self {
            Editor::Bool(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Char(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Color(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Enum(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Flags(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Key(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Text(editor) => editor.paint(surface, theme, ctx, arena),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult {
        match self {
            Editor::Bool(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Char(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Color(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Enum(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Flags(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Key(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Text(editor) => editor.on_key_pressed(key, character, ctx, arena),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult {
        match self {
            Editor::Bool(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Char(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Color(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Enum(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Flags(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Key(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Text(editor) => editor.on_mouse_event(event, ctx, arena),
        }
    }

    pub(super) fn commit(&mut self, ctx: &mut EditorContext, arena: &mut Arena) -> Result<(), String> {
        match self {
            Editor::Bool(editor) => editor.commit(ctx, arena),
            Editor::Char(editor) => editor.commit(ctx, arena),
            Editor::Color(editor) => editor.commit(ctx, arena),
            Editor::Enum(editor) => editor.commit(ctx, arena),
            Editor::Flags(editor) => editor.commit(ctx, arena),
            Editor::Key(editor) => editor.commit(ctx, arena),
            Editor::Text(editor) => editor.commit(ctx, arena),
        }
    }

    pub(super) fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut Arena) {
        match self {
            Editor::Bool(editor) => editor.cancel(ctx, arena),
            Editor::Char(editor) => editor.cancel(ctx, arena),
            Editor::Color(editor) => editor.cancel(ctx, arena),
            Editor::Enum(editor) => editor.cancel(ctx, arena),
            Editor::Flags(editor) => editor.cancel(ctx, arena),
            Editor::Key(editor) => editor.cancel(ctx, arena),
            Editor::Text(editor) => editor.cancel(ctx, arena),
        }
    }

    pub(super) fn layout(&self, prop: &'static PropertyDescriptor) -> EditorLayout {
        match self {
            Editor::Bool(_) => BoolEditor::layout(prop),
            Editor::Char(_) => CharEditor::layout(prop),
            Editor::Color(_) => ColorEditor::layout(prop),
            Editor::Enum(_) => EnumEditor::layout(prop),
            Editor::Flags(_) => FlagsEditor::layout(prop),
            Editor::Key(_) => KeyEditor::layout(prop),
            Editor::Text(_) => TextEditor::layout(prop),
        }
    }

    pub(super) const fn forward_trigger_event(&self)->bool {
        match self {
            Editor::Bool(_) => true,
            Editor::Char(_) => false,
            Editor::Color(_) => false,
            Editor::Enum(_) => false,
            Editor::Flags(_) => false,
            Editor::Key(_) => false,
            Editor::Text(_) => false,
        }
    }
}
