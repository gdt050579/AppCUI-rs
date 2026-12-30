mod boolean;
mod char;
mod color;
mod custom;
mod enumeration;
mod flags;
mod key;
mod password;
mod rating;
mod rectangle;
mod text;

use super::{StringArena, PropertyDescriptor, PropertyKind, StoredValue};
use crate::prelude::*;

pub(super) use self::boolean::BoolEditor;
pub(super) use self::char::CharEditor;
pub(super) use self::color::ColorEditor;
pub(super) use self::custom::CustomEditor;
pub(super) use self::enumeration::EnumEditor;
pub(super) use self::flags::FlagsEditor;
pub(super) use self::key::KeyEditor;
pub(super) use self::password::PasswordEditor;
pub(super) use self::rating::RatingEditor;
pub(super) use self::rectangle::RectangleEditor;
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
    pub(super) panel: Option<Rect>,
}

pub(super) trait PropertyEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut StringArena);
    fn resize(&mut self, _size: Size) {}
    fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &StringArena);
    fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext, arena: &mut StringArena) -> EditResult;
    fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut StringArena) -> EditResult;
    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) -> Result<(), String>;
    fn cancel(&mut self, _ctx: &mut EditorContext, _arena: &mut StringArena) {}
    fn set_panel(&mut self, _size: Option<Size>) {}
    fn commit_on_leave(&self) -> bool {
        true
    }
    fn paint_panel(&self, _surface: &mut Surface, _theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {}
    fn on_panel_mouse_event(&mut self, _event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        EditResult::Ignored
    }
}

pub(super) fn paint_panel_frame(surface: &mut Surface, theme: &Theme, ctx: &EditorContext, scroll_up: bool, scroll_down: bool) -> bool {
    let Some(panel) = ctx.panel else {
        return false;
    };
    let attr = theme.menu.text.normal;
    let width = panel.width() as i32;
    let height = panel.height() as i32;
    surface.clear(Character::with_attributes(' ', attr));
    surface.draw_rect(Rect::with_size(0, 0, panel.width() as u16, panel.height() as u16), LineType::Single, attr);
    if scroll_up {
        surface.write_char(width - 1, 1, Character::with_attributes(SpecialChar::TriangleUp, theme.menu.symbol.normal));
    }
    if scroll_down {
        surface.write_char(width - 1, height - 2, Character::with_attributes(SpecialChar::TriangleDown, theme.menu.symbol.normal));
    }
    surface.set_relative_clip(panel.left() + 1, panel.top() + 1, panel.right() - 1, panel.bottom() - 1);
    surface.set_origin(panel.left() + 1, panel.top() + 1);
    true
}

pub(super) fn panel_inner_size(size: Option<Size>) -> Option<Size> {
    size.map(|size| Size::new(size.width.saturating_sub(2), size.height.saturating_sub(2)))
}

pub(super) fn panel_inner_event(event: &MouseEvent) -> MouseEvent {
    let inner = |data: &MouseEventData| MouseEventData { x: data.x - 1, y: data.y - 1, ..*data };
    match event {
        MouseEvent::Over(point) => MouseEvent::Over(Point::new(point.x - 1, point.y - 1)),
        MouseEvent::Pressed(data) => MouseEvent::Pressed(inner(data)),
        MouseEvent::Released(data) => MouseEvent::Released(inner(data)),
        MouseEvent::DoubleClick(data) => MouseEvent::DoubleClick(inner(data)),
        MouseEvent::Drag(data) => MouseEvent::Drag(inner(data)),
        other => *other,
    }
}

pub(super) enum Editor {
    Bool(BoolEditor),
    Char(CharEditor),
    Color(ColorEditor),
    Custom(CustomEditor),
    Enum(EnumEditor),
    Flags(FlagsEditor),
    Key(KeyEditor),
    Password(PasswordEditor),
    Rating(RatingEditor),
    Rectangle(RectangleEditor),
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
            PropertyKind::Password => Some(Editor::Password(PasswordEditor::default())),
            PropertyKind::Custom => Some(Editor::Custom(CustomEditor::default())),
            PropertyKind::Rating(_) => Some(Editor::Rating(RatingEditor::default())),
            PropertyKind::Rectangle => Some(Editor::Rectangle(RectangleEditor::default())),
            PropertyKind::String | PropertyKind::Integer { .. } | PropertyKind::Unsigned { .. } | PropertyKind::Float { .. } | PropertyKind::Size | PropertyKind::Point => Some(Editor::Text(TextEditor::default())),
        }
    }

    pub(super) fn init(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        match self {
            Editor::Bool(editor) => editor.init(ctx, arena),
            Editor::Char(editor) => editor.init(ctx, arena),
            Editor::Color(editor) => editor.init(ctx, arena),
            Editor::Enum(editor) => editor.init(ctx, arena),
            Editor::Flags(editor) => editor.init(ctx, arena),
            Editor::Key(editor) => editor.init(ctx, arena),
            Editor::Custom(editor) => editor.init(ctx, arena),
            Editor::Password(editor) => editor.init(ctx, arena),
            Editor::Rating(editor) => editor.init(ctx, arena),
            Editor::Rectangle(editor) => editor.init(ctx, arena),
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
            Editor::Custom(editor) => editor.resize(size),
            Editor::Password(editor) => editor.resize(size),
            Editor::Rating(editor) => editor.resize(size),
            Editor::Rectangle(editor) => editor.resize(size),
            Editor::Text(editor) => editor.resize(size),
        }
    }

    pub(super) fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &StringArena) {
        match self {
            Editor::Bool(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Char(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Color(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Enum(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Flags(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Key(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Custom(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Password(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Rating(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Rectangle(editor) => editor.paint(surface, theme, ctx, arena),
            Editor::Text(editor) => editor.paint(surface, theme, ctx, arena),
        }
    }

    pub(super) fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext, arena: &mut StringArena) -> EditResult {
        match self {
            Editor::Bool(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Char(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Color(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Enum(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Flags(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Key(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Custom(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Password(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Rating(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Rectangle(editor) => editor.on_key_pressed(key, character, ctx, arena),
            Editor::Text(editor) => editor.on_key_pressed(key, character, ctx, arena),
        }
    }

    pub(super) fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut StringArena) -> EditResult {
        match self {
            Editor::Bool(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Char(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Color(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Enum(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Flags(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Key(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Custom(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Password(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Rating(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Rectangle(editor) => editor.on_mouse_event(event, ctx, arena),
            Editor::Text(editor) => editor.on_mouse_event(event, ctx, arena),
        }
    }

    pub(super) fn commit(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) -> Result<(), String> {
        match self {
            Editor::Bool(editor) => editor.commit(ctx, arena),
            Editor::Char(editor) => editor.commit(ctx, arena),
            Editor::Color(editor) => editor.commit(ctx, arena),
            Editor::Enum(editor) => editor.commit(ctx, arena),
            Editor::Flags(editor) => editor.commit(ctx, arena),
            Editor::Key(editor) => editor.commit(ctx, arena),
            Editor::Custom(editor) => editor.commit(ctx, arena),
            Editor::Password(editor) => editor.commit(ctx, arena),
            Editor::Rating(editor) => editor.commit(ctx, arena),
            Editor::Rectangle(editor) => editor.commit(ctx, arena),
            Editor::Text(editor) => editor.commit(ctx, arena),
        }
    }

    pub(super) fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        match self {
            Editor::Bool(editor) => editor.cancel(ctx, arena),
            Editor::Char(editor) => editor.cancel(ctx, arena),
            Editor::Color(editor) => editor.cancel(ctx, arena),
            Editor::Enum(editor) => editor.cancel(ctx, arena),
            Editor::Flags(editor) => editor.cancel(ctx, arena),
            Editor::Key(editor) => editor.cancel(ctx, arena),
            Editor::Custom(editor) => editor.cancel(ctx, arena),
            Editor::Password(editor) => editor.cancel(ctx, arena),
            Editor::Rating(editor) => editor.cancel(ctx, arena),
            Editor::Rectangle(editor) => editor.cancel(ctx, arena),
            Editor::Text(editor) => editor.cancel(ctx, arena),
        }
    }

    pub(super) fn set_panel(&mut self, size: Option<Size>) {
        match self {
            Editor::Bool(editor) => editor.set_panel(size),
            Editor::Char(editor) => editor.set_panel(size),
            Editor::Color(editor) => editor.set_panel(size),
            Editor::Enum(editor) => editor.set_panel(size),
            Editor::Flags(editor) => editor.set_panel(size),
            Editor::Key(editor) => editor.set_panel(size),
            Editor::Custom(editor) => editor.set_panel(size),
            Editor::Password(editor) => editor.set_panel(size),
            Editor::Rating(editor) => editor.set_panel(size),
            Editor::Rectangle(editor) => editor.set_panel(size),
            Editor::Text(editor) => editor.set_panel(size),
        }
    }

    pub(super) fn paint_panel(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &StringArena) {
        match self {
            Editor::Bool(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Char(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Color(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Enum(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Flags(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Key(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Custom(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Password(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Rating(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Rectangle(editor) => editor.paint_panel(surface, theme, ctx, arena),
            Editor::Text(editor) => editor.paint_panel(surface, theme, ctx, arena),
        }
    }

    pub(super) fn on_panel_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut StringArena) -> EditResult {
        match self {
            Editor::Bool(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Char(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Color(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Enum(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Flags(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Key(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Custom(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Password(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Rating(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Rectangle(editor) => editor.on_panel_mouse_event(event, ctx, arena),
            Editor::Text(editor) => editor.on_panel_mouse_event(event, ctx, arena),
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
            Editor::Custom(_) => CustomEditor::layout(prop),
            Editor::Password(_) => PasswordEditor::layout(prop),
            Editor::Rating(_) => RatingEditor::layout(prop),
            Editor::Rectangle(_) => RectangleEditor::layout(prop),
            Editor::Text(_) => TextEditor::layout(prop),
        }
    }

    pub(super) fn commit_on_leave(&self) -> bool {
        match self {
            Editor::Bool(editor) => editor.commit_on_leave(),
            Editor::Char(editor) => editor.commit_on_leave(),
            Editor::Color(editor) => editor.commit_on_leave(),
            Editor::Enum(editor) => editor.commit_on_leave(),
            Editor::Flags(editor) => editor.commit_on_leave(),
            Editor::Key(editor) => editor.commit_on_leave(),
            Editor::Custom(editor) => editor.commit_on_leave(),
            Editor::Password(editor) => editor.commit_on_leave(),
            Editor::Rating(editor) => editor.commit_on_leave(),
            Editor::Rectangle(editor) => editor.commit_on_leave(),
            Editor::Text(editor) => editor.commit_on_leave(),
        }
    }

    pub(super) const fn forward_key_trigger(&self) -> bool {
        matches!(self, Editor::Bool(_))
    }

    pub(super) const fn forward_mouse_trigger(&self) -> bool {
        matches!(self, Editor::Bool(_) | Editor::Rating(_))
    }
}
