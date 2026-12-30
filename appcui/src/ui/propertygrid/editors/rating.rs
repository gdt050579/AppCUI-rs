use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

const STARS_X: i32 = 1;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct RatingEditor {
    value: u8,
    max: u8,
}

impl RatingEditor {
    pub(super) fn layout(prop: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: prop.kind.rating_max() * 2 + 1,
            min_height: 1,
            prefered_hight: 1,
        }
    }

    fn set_from_mouse(&mut self, x: i32) -> EditResult {
        if x < 0 {
            return EditResult::Handled;
        }
        let x = x - STARS_X;
        if x < 0 {
            self.value = 0;
        } else if x < self.max as i32 * 2 {
            self.value = (x / 2) as u8 + 1;
        } else {
            return EditResult::Handled;
        }
        EditResult::Commit
    }
}

impl PropertyEditor for RatingEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) {
        self.max = ctx.prop.kind.rating_max();
        self.value = match ctx.value {
            StoredValue::Rating(value) => value.min(self.max),
            _ => 0,
        };
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        let attr = theme.editor.focused;
        let mut text = String::new();
        StoredValue::write_stars(self.value, self.max, &mut text);
        surface.clear(Character::with_attributes(' ', attr));
        surface.write_string(STARS_X, 0, &text, attr, false);
    }

    fn on_key_pressed(&mut self, key: Key, _character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Left") => self.value = self.value.saturating_sub(1),
            key!("Right") => self.value = (self.value + 1).min(self.max),
            key!("Home") => self.value = 0,
            key!("End") => self.value = self.max,
            key!("Enter") => return EditResult::Commit,
            key!("Escape") => return EditResult::Cancel,
            _ => return EditResult::Ignored,
        }
        EditResult::Handled
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => self.set_from_mouse(data.x),
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        ctx.value = StoredValue::Rating(self.value);
        Ok(())
    }
}
