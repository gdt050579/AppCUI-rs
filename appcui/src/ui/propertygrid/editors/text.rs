use super::{EditResult, PropertyEditor, PropertyKind, Value};
use crate::prelude::*;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct TextEditor {
    cursor: u32,
    scroll: u32,
}

impl PropertyEditor for TextEditor {
    fn start(&mut self, _kind: PropertyKind, _value: &Value, _text: &mut String) {}

    fn paint(&self, _text: &str, _surface: &mut Surface, _theme: &Theme) {}

    fn on_key_pressed(&mut self, _key: Key, _character: char, _text: &mut String) -> EditResult {
        EditResult::Ignored
    }

    fn on_mouse_event(&mut self, _event: &MouseEvent, _text: &mut String) -> EditResult {
        EditResult::Ignored
    }

    fn value(&self, text: &str) -> Result<Value, String> {
        Ok(Value::String(text.to_string()))
    }
}
