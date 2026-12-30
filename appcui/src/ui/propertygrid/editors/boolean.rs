use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct BoolEditor {}

impl BoolEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: 1,
            min_height: 1,
            prefered_hight: 1,
        }
    }

    fn toggle(ctx: &mut EditorContext) -> EditResult {
        if let StoredValue::Bool(value) = &mut ctx.value {
            *value = !*value;
            EditResult::Commit
        } else {
            EditResult::Cancel
        }
    }
}

impl PropertyEditor for BoolEditor {
    fn init(&mut self, _ctx: &mut EditorContext, _arena: &mut StringArena) {}

    fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &StringArena) {
        let mut text = String::new();
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        ctx.value.paint(ctx.prop, arena, &mut text, surface, theme, Some(theme.editor.focused), true);
    }

    fn on_key_pressed(&mut self, key: Key, _character: char, ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Space") | key!("Enter") => Self::toggle(ctx),
            key!("Escape") => EditResult::Cancel,
            _ => EditResult::Ignored,
        }
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) => Self::toggle(ctx),
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, _ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        Ok(())
    }
}
