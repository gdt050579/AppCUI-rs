use super::{StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

const MAX_CODE: u32 = 0x10FFFF;
const CHAR_X: i32 = 1;
const CODE_X: i32 = 5;

#[derive(Copy, Clone, PartialEq, Eq, Default)]
enum Part {
    #[default]
    Character,
    Code,
}

#[derive(Copy, Clone, Default)]
pub(in super::super) struct CharEditor {
    code: u32,
    part: Part,
}

impl CharEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: 13,
            min_height: 1,
            prefered_hight: 1,
        }
    }

    fn is_surrogate(code: u32) -> bool {
        (0xD800..=0xDFFF).contains(&code)
    }

    fn increase(&mut self, amount: u32) {
        let mut code = self.code.saturating_add(amount).min(MAX_CODE);
        if Self::is_surrogate(code) {
            code = 0xE000;
        }
        self.code = code;
    }

    fn decrease(&mut self, amount: u32) {
        let mut code = self.code.saturating_sub(amount);
        if Self::is_surrogate(code) {
            code = 0xD7FF;
        }
        self.code = code;
    }

    fn append_digit(&mut self, digit: u32) {
        let code = (self.code << 4) | digit;
        if self.code <= (MAX_CODE >> 4) && code <= MAX_CODE {
            self.code = code;
        }
    }

    fn code_digits(&self) -> usize {
        let mut digits = 1;
        let mut value = self.code >> 4;
        while value > 0 {
            digits += 1;
            value >>= 4;
        }
        digits.max(4)
    }
}

impl PropertyEditor for CharEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) {
        self.code = match ctx.value {
            StoredValue::Char(c) => c as u32,
            _ => 0,
        };
        self.part = Part::Character;
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        let (char_attr, code_attr) = match self.part {
            Part::Character => (theme.text.focused, theme.text.normal),
            Part::Code => (theme.text.normal, theme.text.focused),
        };
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        let glyph = char::from_u32(self.code).filter(|c| !c.is_control()).unwrap_or('?');
        surface.write_char(CHAR_X, 0, Character::with_attributes(glyph, char_attr));
        surface.write_string(CHAR_X + 2, 0, "|", theme.text.normal, false);
        let mut buffer = [0u8; 8];
        let text = {
            use std::io::Write;
            let mut cursor = &mut buffer[..];
            let _ = write!(cursor, "U+{:04X}", self.code);
            8 - cursor.len()
        };
        let text = std::str::from_utf8(&buffer[..text]).unwrap_or("U+?");
        surface.write_string(CODE_X, 0, text, code_attr, false);
        match self.part {
            Part::Character => surface.set_cursor(CHAR_X, 0),
            Part::Code => surface.set_cursor(CODE_X + 2 + self.code_digits() as i32, 0),
        }
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Left") => {
                self.part = Part::Character;
                return EditResult::Handled;
            }
            key!("Right") => {
                self.part = Part::Code;
                return EditResult::Handled;
            }
            key!("Enter") | key!("Escape") => return EditResult::Ignored,
            _ => {}
        }
        match self.part {
            Part::Character => {
                if character != '\0' {
                    self.code = character as u32;
                    EditResult::Handled
                } else {
                    EditResult::Ignored
                }
            }
            Part::Code => match key.value() {
                key!("Up") => {
                    self.increase(1);
                    EditResult::Handled
                }
                key!("Down") => {
                    self.decrease(1);
                    EditResult::Handled
                }
                key!("PageUp") => {
                    self.increase(256);
                    EditResult::Handled
                }
                key!("PageDown") => {
                    self.decrease(256);
                    EditResult::Handled
                }
                key!("Backspace") => {
                    self.code >>= 4;
                    EditResult::Handled
                }
                _ => match character.to_digit(16) {
                    Some(digit) => {
                        self.append_digit(digit);
                        EditResult::Handled
                    }
                    None if character != '\0' => EditResult::Handled,
                    None => EditResult::Ignored,
                },
            },
        }
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => {
                self.part = if data.x < CHAR_X + 2 { Part::Character } else { Part::Code };
                EditResult::Handled
            }
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        match char::from_u32(self.code) {
            Some(c) => {
                ctx.value = StoredValue::Char(c);
                Ok(())
            }
            None => Err(format!("U+{:04X} is not a valid character", self.code)),
        }
    }
}
