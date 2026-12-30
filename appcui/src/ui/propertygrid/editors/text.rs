use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;
use crate::ui::components::{TextEditComponent, TextEditFlags};
use crate::utils::ArenaIndex;

pub(in super::super) struct TextEditor {
    edit: TextEditComponent,
    slot: Option<ArenaIndex>,
}

impl Default for TextEditor {
    fn default() -> Self {
        Self {
            edit: TextEditComponent::with_string(String::new(), TextEditFlags::IgnoreUpDown),
            slot: None,
        }
    }
}

impl TextEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: 3,
            min_height: 1,
            prefered_hight: 1,
        }
    }

    fn release_text(&mut self, ctx: &EditorContext, arena: &mut StringArena) {
        let text = self.edit.take_text();
        if let StoredValue::String(index) = ctx.value {
            *arena.string_mut(index) = text;
        } else if let Some(index) = self.slot.take() {
            *arena.string_mut(index) = text;
            arena.free(index);
        }
    }
}

impl PropertyEditor for TextEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        let text = match ctx.value {
            StoredValue::String(index) => std::mem::take(arena.string_mut(index)),
            value => {
                let index = arena.alloc();
                self.slot = Some(index);
                let mut text = std::mem::take(arena.string_mut(index));
                value.edit_text(ctx.prop.kind, arena, &mut text);
                text
            }
        };
        self.edit = TextEditComponent::with_string(text, TextEditFlags::IgnoreUpDown).with_margins(1, 1);
        self.edit.set_char_filter(ctx.value.input_filter());
        self.edit.set_size(ctx.size);
        self.edit.select_all();
    }

    fn resize(&mut self, size: Size) {
        self.edit.set_size(size);
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        self.edit.paint(surface, theme.editor.focused, theme.editor.pressed_or_selected, true);
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match self.edit.on_key_pressed(key, character) {
            EventProcessStatus::Processed => EditResult::Handled,
            EventProcessStatus::Ignored => EditResult::Ignored,
        }
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match self.edit.on_mouse_event(event) {
            EventProcessStatus::Processed => EditResult::Handled,
            EventProcessStatus::Ignored => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) -> Result<(), String> {
        let value = ctx.value.parse(self.edit.text())?;
        value.check_range(ctx.prop.kind, ctx.prop.name.as_str())?;
        self.release_text(ctx, arena);
        ctx.value = value;
        Ok(())
    }

    fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        self.release_text(ctx, arena);
    }
}
