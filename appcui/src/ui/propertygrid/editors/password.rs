use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

const TEXT_X: i32 = 1;

#[derive(Default)]
pub(in super::super) struct PasswordEditor {
    text: String,
    count: usize,
    size: Size,
}

impl PasswordEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: 3,
            min_height: 1,
            prefered_hight: 1,
        }
    }

    fn release_text(&mut self, ctx: &EditorContext, arena: &mut StringArena) {
        if let StoredValue::String(index) = ctx.value {
            *arena.string_mut(index) = std::mem::take(&mut self.text);
        }
        self.count = 0;
    }
}

impl PropertyEditor for PasswordEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        self.text = match ctx.value {
            StoredValue::String(index) => std::mem::take(arena.string_mut(index)),
            _ => String::new(),
        };
        self.count = self.text.chars().count();
        self.size = ctx.size;
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        let attr = theme.editor.focused;
        surface.clear(Character::with_attributes(' ', attr));
        let room = (self.size.width as i32 - TEXT_X - 1).max(0) as usize;
        let visible = self.count.min(room);
        surface.fill_horizontal_line_with_size(TEXT_X, 0, visible as u32, Character::with_attributes('*', attr));
        surface.set_cursor(TEXT_X + visible as i32, 0);
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Enter") => return EditResult::Commit,
            key!("Escape") => return EditResult::Cancel,
            key!("Back") | key!("Delete") => {
                if self.text.pop().is_some() {
                    self.count -= 1;
                }
                return EditResult::Handled;
            }
            key!("Left") | key!("Right") | key!("Home") | key!("End") => return EditResult::Handled,
            _ => {}
        }
        if character != '\0' && !character.is_control() {
            self.text.push(character);
            self.count += 1;
            return EditResult::Handled;
        }
        EditResult::Ignored
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) => EditResult::Handled,
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) -> Result<(), String> {
        self.release_text(ctx, arena);
        Ok(())
    }

    fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        self.release_text(ctx, arena);
    }
}
