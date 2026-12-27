use super::{Arena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, PropertyKind, StoredValue};
use crate::prelude::*;

const MAX_LIST_HEIGHT: usize = 5;
const MAX_FLAGS: usize = 64;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct FlagsEditor {
    names: &'static [&'static str],
    value: u64,
    index: usize,
    top: usize,
    size: Size,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl FlagsEditor {
    pub(super) fn layout(prop: &'static PropertyDescriptor) -> EditorLayout {
        let count = Self::names_of(prop).len();
        EditorLayout {
            min_width: 7,
            min_height: 1,
            prefered_hight: count.clamp(1, MAX_LIST_HEIGHT) as u8,
        }
    }

    fn names_of(prop: &'static PropertyDescriptor) -> &'static [&'static str] {
        match prop.kind {
            PropertyKind::Flags(names) => &names[..names.len().min(MAX_FLAGS)],
            _ => &[],
        }
    }

    fn is_list(&self) -> bool {
        self.size.height > 1
    }

    fn visible_rows(&self) -> usize {
        (self.size.height as usize).max(1)
    }

    fn is_set(&self, index: usize) -> bool {
        (self.value & (1u64 << index)) != 0
    }

    fn toggle(&mut self, index: usize) {
        if index < self.names.len() {
            self.value ^= 1u64 << index;
        }
    }

    fn ensure_visible(&mut self) {
        let rows = self.visible_rows();
        if self.index < self.top {
            self.top = self.index;
        } else if self.index >= self.top + rows {
            self.top = self.index + 1 - rows;
        }
        self.top = self.top.min(self.names.len().saturating_sub(rows));
    }

    fn select(&mut self, index: usize) {
        if !self.names.is_empty() {
            self.index = index.min(self.names.len() - 1);
            self.ensure_visible();
        }
    }

    fn step(&mut self, forward: bool) {
        let count = self.names.len();
        if count > 0 {
            let index = if forward { (self.index + 1) % count } else { (self.index + count - 1) % count };
            self.select(index);
        }
    }

    fn jump_to_letter(&mut self, character: char) -> bool {
        let count = self.names.len();
        let wanted = character.to_lowercase().next().unwrap_or(character);
        for offset in 1..=count {
            let index = (self.index + offset) % count;
            let first = self.names[index].chars().next().and_then(|c| c.to_lowercase().next());
            if first == Some(wanted) {
                self.select(index);
                return true;
            }
        }
        false
    }

    fn mark(&self, index: usize, theme: &Theme) -> Character {
        if self.is_set(index) {
            Character::with_attributes(SpecialChar::CheckMark, theme.symbol.checked)
        } else {
            Character::with_attributes('x', theme.symbol.unchecked)
        }
    }

    fn paint_list(&self, surface: &mut Surface, theme: &Theme) {
        let width = self.size.width as i32;
        surface.clear(Character::with_attributes(' ', theme.menu.text.normal));
        let rows = self.visible_rows();
        for row in 0..rows {
            let index = self.top + row;
            let Some(name) = self.names.get(index) else {
                break;
            };
            let attr = if index == self.index {
                theme.menu.text.pressed_or_selected
            } else if self.hovered == Some(index) {
                theme.menu.text.hovered
            } else {
                theme.menu.text.normal
            };
            surface.fill_horizontal_line_with_size(0, row as i32, self.size.width, Character::with_attributes(' ', attr));
            surface.write_char(1, row as i32, self.mark(index, theme));
            surface.write_string(3, row as i32, name, attr, false);
        }
        if self.top > 0 {
            surface.write_char(width - 1, 0, Character::with_attributes(SpecialChar::TriangleUp, theme.menu.symbol.normal));
        }
        if self.top + rows < self.names.len() {
            surface.write_char(width - 1, rows as i32 - 1, Character::with_attributes(SpecialChar::TriangleDown, theme.menu.symbol.normal));
        }
    }

    fn paint_selector(&self, surface: &mut Surface, theme: &Theme) {
        let width = self.size.width as i32;
        let attr = theme.editor.focused;
        surface.clear(Character::with_attributes(' ', attr));
        surface.write_char(0, 0, Character::with_attributes(SpecialChar::TriangleLeft, attr));
        if let Some(name) = self.names.get(self.index) {
            surface.write_char(2, 0, self.mark(self.index, theme));
            surface.write_string(4, 0, name, attr, false);
        }
        surface.write_char(width - 1, 0, Character::with_attributes(SpecialChar::TriangleRight, attr));
    }
}

impl PropertyEditor for FlagsEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut Arena) {
        self.names = Self::names_of(ctx.prop);
        self.size = ctx.size;
        self.value = match ctx.value {
            StoredValue::Flags(value) => value,
            _ => 0,
        };
        self.index = 0;
        self.top = 0;
        self.hovered = None;
        self.pressed = None;
        self.ensure_visible();
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
        self.ensure_visible();
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &Arena) {
        if self.is_list() {
            self.paint_list(surface, theme);
        } else {
            self.paint_selector(surface, theme);
        }
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut Arena) -> EditResult {
        if self.names.is_empty() {
            return EditResult::Ignored;
        }
        match key.value() {
            key!("Enter") => return EditResult::Commit,
            key!("Escape") => return EditResult::Cancel,
            key!("Space") => {
                self.toggle(self.index);
                self.hovered = None;
                return EditResult::Handled;
            }
            _ => {}
        }
        let rows = self.visible_rows();
        let last = self.names.len() - 1;
        if self.is_list() {
            match key.value() {
                key!("Up") => self.select(self.index.saturating_sub(1)),
                key!("Down") => self.select(self.index + 1),
                key!("PageUp") => self.select(self.index.saturating_sub(rows)),
                key!("PageDown") => self.select(self.index + rows),
                key!("Home") => self.select(0),
                key!("End") => self.select(last),
                key!("Left") | key!("Right") => {}
                _ if character != '\0' => {
                    self.jump_to_letter(character);
                }
                _ => return EditResult::Ignored,
            }
        } else {
            match key.value() {
                key!("Left") => self.step(false),
                key!("Right") => self.step(true),
                key!("Home") => self.select(0),
                key!("End") => self.select(last),
                _ if character != '\0' => {
                    self.jump_to_letter(character);
                }
                _ => return EditResult::Ignored,
            }
        }
        self.hovered = None;
        EditResult::Handled
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut Arena) -> EditResult {
        let width = self.size.width as i32;
        match event {
            MouseEvent::Over(point) if self.is_list() => {
                let row = point.y.max(0) as usize;
                let index = self.top + row;
                self.hovered = if point.y >= 0 && row < self.visible_rows() && index < self.names.len() {
                    Some(index)
                } else {
                    None
                };
                EditResult::Handled
            }
            MouseEvent::Leave => {
                self.hovered = None;
                EditResult::Ignored
            }
            MouseEvent::Pressed(data) => {
                if self.is_list() {
                    let index = self.top + data.y.max(0) as usize;
                    self.pressed = None;
                    if index < self.names.len() {
                        self.select(index);
                        self.toggle(index);
                        self.pressed = Some(index);
                    }
                } else if data.x == 0 {
                    self.step(false);
                } else if data.x >= width - 1 {
                    self.step(true);
                } else {
                    self.toggle(self.index);
                }
                EditResult::Handled
            }
            MouseEvent::DoubleClick(data) => {
                if self.is_list() {
                    let index = self.top + data.y.max(0) as usize;
                    if index < self.names.len() && self.pressed.take() != Some(index) {
                        self.select(index);
                        self.toggle(index);
                    }
                }
                EditResult::Handled
            }
            MouseEvent::Wheel(direction) if self.is_list() => {
                let max_top = self.names.len().saturating_sub(self.visible_rows());
                match direction {
                    MouseWheelDirection::Up => self.top = self.top.saturating_sub(1),
                    MouseWheelDirection::Down => self.top = (self.top + 1).min(max_top),
                    _ => {}
                }
                EditResult::Handled
            }
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut Arena) -> Result<(), String> {
        ctx.value = StoredValue::Flags(self.value);
        Ok(())
    }
}
