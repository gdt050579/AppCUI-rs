use super::{Arena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct TextEditor {
    cursor: u32,
    scroll: u32,
}

impl TextEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout { min_width: 3, min_height: 1, prefered_hight: 1 }
    }
}
impl PropertyEditor for TextEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut Arena) {
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, arena: &Arena) {}

    fn on_key_pressed(&mut self, key: Key, character: char, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult {
        EditResult::Ignored
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, ctx: &mut EditorContext, arena: &mut Arena) -> EditResult {
        EditResult::Ignored
    }

    fn validate(&mut self, ctx: &mut EditorContext, arena: &mut Arena) -> Result<(), String> {
        Ok(())
    }
}
