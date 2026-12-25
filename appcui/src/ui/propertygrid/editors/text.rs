use super::{EditResult, EditorLayout, PropertyDescriptor, PropertyEditor, Value};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct TextEditor {
    cursor: u32,
    scroll: u32,
}

impl PropertyEditor for TextEditor {
    fn start(&mut self, _prop: &'static PropertyDescriptor, _value: &mut Value, cell: Size) -> EditorLayout {
        EditorLayout { min: cell, suggested: cell }
    }

    fn paint(&self, _value: &Value, _size: Size, _surface: &mut Surface, _theme: &Theme) {}

    fn on_key_pressed(&mut self, _key: Key, _character: char, _value: &mut Value, _size: Size) -> EditResult {
        EditResult::Ignored
    }

    fn on_mouse_event(&mut self, _event: &MouseEvent, _value: &mut Value, _size: Size) -> EditResult {
        EditResult::Ignored
    }

    fn validate(&mut self, _value: &mut Value) -> Result<(), String> {
        Ok(())
    }
}
