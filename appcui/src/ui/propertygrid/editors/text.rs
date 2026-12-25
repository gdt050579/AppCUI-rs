use super::{EditResult, PropertyDescriptor, PropertyEditor, Value};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct TextEditor {
    cursor: u32,
    scroll: u32,
}

impl PropertyEditor for TextEditor {
    fn start(&mut self, _prop: &'static PropertyDescriptor, _value: &mut Value) {}

    fn paint(&self, _value: &Value, _surface: &mut Surface, _theme: &Theme) {}

    fn on_key_pressed(&mut self, _key: Key, _character: char, _value: &mut Value) -> EditResult {
        EditResult::Ignored
    }

    fn on_mouse_event(&mut self, _event: &MouseEvent, _value: &mut Value) -> EditResult {
        EditResult::Ignored
    }

    fn validate(&mut self, _value: &mut Value) -> Result<(), String> {
        Ok(())
    }
}
