use super::{panel_inner_event, panel_inner_size, paint_panel_frame, StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, PropertyKind, StoredValue};
use crate::prelude::*;

const MAX_LIST_HEIGHT: usize = 5;

#[derive(Copy, Clone, Default)]
pub(in super::super) struct EnumEditor {
    names: &'static [&'static str],
    index: usize,
    top: usize,
    size: Size,
    panel: Option<Size>,
    hovered: Option<usize>,
}

impl EnumEditor {
    pub(super) fn layout(prop: &'static PropertyDescriptor) -> EditorLayout {
        let names = Self::names_of(prop);
        let width = names.iter().map(|name| name.chars().count()).max().unwrap_or(0) + 2 + 2;
        EditorLayout {
            min_width: width.min(u8::MAX as usize) as u8,
            min_height: 3,
            prefered_hight: (names.len().clamp(1, MAX_LIST_HEIGHT) + 2) as u8,
        }
    }

    fn names_of(prop: &'static PropertyDescriptor) -> &'static [&'static str] {
        match prop.kind {
            PropertyKind::Enum(names) => names,
            _ => &[],
        }
    }

    fn is_list(&self) -> bool {
        self.panel.is_some()
    }

    fn visible_rows(&self) -> usize {
        self.panel.map(|size| size.height as usize).unwrap_or(1).max(1)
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

    fn scroll_marks(&self) -> (bool, bool) {
        if self.is_list() {
            (self.top > 0, self.top + self.visible_rows() < self.names.len())
        } else {
            (false, false)
        }
    }

    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        let width = self.panel.map(|size| size.width as i32).unwrap_or(0);
        let index = self.top + y.max(0) as usize;
        if (0..width).contains(&x) && y >= 0 && (y as usize) < self.visible_rows() && index < self.names.len() {
            Some(index)
        } else {
            None
        }
    }
}

impl PropertyEditor for EnumEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) {
        self.names = Self::names_of(ctx.prop);
        self.size = ctx.size;
        self.top = 0;
        self.hovered = None;
        let index = match ctx.value {
            StoredValue::Enum(index) => index as usize,
            _ => 0,
        };
        self.index = if index < self.names.len() { index } else { 0 };
        self.ensure_visible();
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
    }

    fn set_panel(&mut self, size: Option<Size>) {
        self.panel = panel_inner_size(size);
        self.ensure_visible();
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        let width = self.size.width as i32;
        let attr = theme.editor.focused;
        surface.clear(Character::with_attributes(' ', attr));
        surface.write_char(0, 0, Character::with_attributes(SpecialChar::TriangleLeft, attr));
        if let Some(name) = self.names.get(self.index) {
            surface.write_string(2, 0, name, attr, false);
        }
        surface.write_char(width - 1, 0, Character::with_attributes(SpecialChar::TriangleRight, attr));
    }

    fn paint_panel(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, _arena: &StringArena) {
        let Some(panel) = self.panel else {
            return;
        };
        let (scroll_up, scroll_down) = self.scroll_marks();
        if !paint_panel_frame(surface, theme, ctx, scroll_up, scroll_down) {
            return;
        }
        for row in 0..self.visible_rows() {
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
            surface.fill_horizontal_line_with_size(0, row as i32, panel.width, Character::with_attributes(' ', attr));
            surface.write_string(1, row as i32, name, attr, false);
        }
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        if self.names.is_empty() {
            return EditResult::Ignored;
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
                key!("Left") => self.step(false),
                key!("Right") => self.step(true),
                key!("Enter") => return EditResult::Commit,
                key!("Escape") => return EditResult::Cancel,
                _ => {
                    if character == '\0' {
                        return EditResult::Ignored;
                    }
                    self.jump_to_letter(character);
                }
            }
        } else {
            match key.value() {
                key!("Left") => self.step(false),
                key!("Right") => self.step(true),
                key!("Home") => self.select(0),
                key!("End") => self.select(last),
                _ => match character {
                    '-' => self.step(false),
                    '+' => self.step(true),
                    '\0' => return EditResult::Ignored,
                    _ => {
                        self.jump_to_letter(character);
                    }
                },
            }
        }
        self.hovered = None;
        EditResult::Handled
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(data) => {
                self.step(data.x != 0);
                EditResult::Handled
            }
            MouseEvent::DoubleClick(_) => EditResult::Handled,
            _ => EditResult::Ignored,
        }
    }

    fn on_panel_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match &panel_inner_event(event) {
            MouseEvent::Over(point) => {
                self.hovered = self.row_at(point.x, point.y);
                EditResult::Handled
            }
            MouseEvent::Leave => {
                self.hovered = None;
                EditResult::Ignored
            }
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => match self.row_at(data.x, data.y) {
                Some(index) => {
                    self.select(index);
                    EditResult::Commit
                }
                None => EditResult::Handled,
            },
            MouseEvent::Wheel(direction) => {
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

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        if self.names.is_empty() {
            return Err(String::from("The enum has no values"));
        }
        ctx.value = StoredValue::Enum(self.index as u32);
        Ok(())
    }
}
