use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct KeyEditor {
    captured: bool,
}

impl KeyEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: 3,
            min_height: 1,
            prefered_hight: 1,
        }
    }
}

impl PropertyEditor for KeyEditor {
    fn init(&mut self, _ctx: &mut EditorContext, _arena: &mut StringArena) {
        self.captured = false;
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        surface.write_string(1, 0, "Press a key...", theme.editor.focused, false);
    }

    fn on_key_pressed(&mut self, key: Key, _character: char, ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        if key.value() == key!("Escape") {
            return EditResult::Cancel;
        }
        if key.code == KeyCode::None {
            return EditResult::Handled;
        }
        ctx.value = StoredValue::Key(key);
        self.captured = true;
        EditResult::Commit
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) => EditResult::Handled,
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, _ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        if self.captured {
            Ok(())
        } else {
            Err(String::from("No key was pressed"))
        }
    }
}
