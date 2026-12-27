use super::{Arena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;
use crate::ui::components::{TextEditComponent, TextEditFlags};
use crate::ui::propertygrid::arena::ArenaIndex;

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

    fn char_filter(value: StoredValue) -> Option<fn(char) -> bool> {
        match value {
            StoredValue::Integer(_) => Some(|c| c.is_ascii_digit() || c == '-'),
            StoredValue::Unsigned(_) => Some(|c| c.is_ascii_digit()),
            StoredValue::Float(_) => Some(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')),
            _ => None,
        }
    }

    fn parse(text: &str, value: StoredValue) -> Result<StoredValue, String> {
        match value {
            StoredValue::Integer(_) => text
                .trim()
                .parse::<i64>()
                .map(StoredValue::Integer)
                .map_err(|_| format!("'{}' is not a valid integer value", text)),
            StoredValue::Unsigned(_) => text
                .trim()
                .parse::<u64>()
                .map(StoredValue::Unsigned)
                .map_err(|_| format!("'{}' is not a valid unsigned integer value", text)),
            StoredValue::Float(_) => text
                .trim()
                .parse::<f64>()
                .map(StoredValue::Float)
                .map_err(|_| format!("'{}' is not a valid numeric value", text)),
            StoredValue::Char(_) => {
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Ok(StoredValue::Char(c)),
                    _ => Err(format!("'{}' is not a single character", text)),
                }
            }
            other => Ok(other),
        }
    }

    fn release_text(&mut self, ctx: &EditorContext, arena: &mut Arena) {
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
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut Arena) {
        let text = match ctx.value {
            StoredValue::String(index) => std::mem::take(arena.string_mut(index)),
            value => {
                let index = arena.alloc();
                self.slot = Some(index);
                let mut text = std::mem::take(arena.string_mut(index));
                match value {
                    StoredValue::Char(c) => text.push(c),
                    _ => value.format(ctx.prop.kind, arena, &mut text),
                }
                text
            }
        };
        self.edit = TextEditComponent::with_string(text, TextEditFlags::IgnoreUpDown).with_margins(1, 1);
        if let Some(filter) = Self::char_filter(ctx.value) {
            self.edit.set_char_filter(Some(filter));
        }
        self.edit.set_size(ctx.size);
        self.edit.select_all();
    }

    fn resize(&mut self, size: Size) {
        self.edit.set_size(size);
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &Arena) {
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        self.edit.paint(surface, theme.editor.focused, theme.editor.pressed_or_selected, true);
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut Arena) -> EditResult {
        match self.edit.on_key_pressed(key, character) {
            EventProcessStatus::Processed => EditResult::Handled,
            EventProcessStatus::Ignored => EditResult::Ignored,
        }
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut Arena) -> EditResult {
        match self.edit.on_mouse_event(event) {
            EventProcessStatus::Processed => EditResult::Handled,
            EventProcessStatus::Ignored => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut Arena) -> Result<(), String> {
        let value = Self::parse(self.edit.text(), ctx.value)?;
        self.release_text(ctx, arena);
        ctx.value = value;
        Ok(())
    }

    fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut Arena) {
        self.release_text(ctx, arena);
    }
}
