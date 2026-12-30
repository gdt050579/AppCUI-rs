use super::{panel_inner_event, panel_inner_size, paint_panel_frame, StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

const LABELS: [&str; 4] = ["X", "Y", "Width", "Height"];
const FIELD_X: i32 = 8;
const FIELD_WIDTH: i32 = 12;
const MAX_DIGITS: u8 = 10;
const MAX_VALUE: u64 = i32::MAX as u64;

#[derive(Copy, Clone, Default)]
struct Field {
    digits: u64,
    len: u8,
    negative: bool,
}

impl Field {
    fn from_value(value: i64) -> Self {
        let digits = value.unsigned_abs();
        let mut len = 1;
        let mut rest = digits / 10;
        while rest > 0 {
            len += 1;
            rest /= 10;
        }
        Self {
            digits,
            len,
            negative: value < 0,
        }
    }

    fn value(&self) -> i64 {
        if self.negative {
            -(self.digits as i64)
        } else {
            self.digits as i64
        }
    }

    fn limit(&self) -> u64 {
        if self.negative {
            MAX_VALUE + 1
        } else {
            MAX_VALUE
        }
    }

    fn push(&mut self, digit: u64) {
        if self.len == 1 && self.digits == 0 {
            self.digits = digit;
            return;
        }
        let value = self.digits * 10 + digit;
        if self.len < MAX_DIGITS && value <= self.limit() {
            self.digits = value;
            self.len += 1;
        }
    }

    fn pop(&mut self) {
        if self.len > 0 {
            self.digits /= 10;
            self.len -= 1;
        } else {
            self.negative = false;
        }
    }

    fn write(&self, output: &mut String) {
        if self.negative {
            output.push('-');
        }
        if self.len > 0 {
            output.push_str(&self.digits.to_string());
        }
    }
}

#[derive(Copy, Clone, Default)]
pub(in super::super) struct RectangleEditor {
    fields: [Field; 4],
    current: usize,
    hovered: Option<usize>,
    size: Size,
    panel: Option<Size>,
}

impl RectangleEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: (FIELD_X + FIELD_WIDTH + 3) as u8,
            min_height: 6,
            prefered_hight: 6,
        }
    }

    fn field_text(&self, index: usize) -> String {
        let mut text = String::new();
        self.fields[index].write(&mut text);
        text
    }

    fn summary(&self) -> String {
        format!(
            "({}, {}) : {} x {}",
            self.fields[0].value(),
            self.fields[1].value(),
            self.fields[2].value(),
            self.fields[3].value()
        )
    }

    fn select(&mut self, index: usize) {
        self.current = index.min(LABELS.len() - 1);
    }

    fn cycle(&mut self, forward: bool) {
        let count = LABELS.len();
        self.current = if forward { (self.current + 1) % count } else { (self.current + count - 1) % count };
    }

    fn field_at(&self, x: i32, y: i32) -> Option<usize> {
        let width = self.panel.map(|size| size.width as i32).unwrap_or(0);
        if (0..width).contains(&x) && (0..LABELS.len() as i32).contains(&y) {
            Some(y as usize)
        } else {
            None
        }
    }

    fn paint_field(&self, surface: &mut Surface, origin: Point, width: i32, index: usize, attr: CharAttribute, focused: bool) {
        let (x, y) = (origin.x, origin.y);
        let text = self.field_text(index);
        surface.fill_horizontal_line_with_size(x, y, width.max(0) as u32, Character::with_attributes(' ', attr));
        surface.write_string(x + 1, y, &text, attr, false);
        if focused {
            surface.set_cursor(x + 1 + text.chars().count() as i32, y);
        }
    }
}

impl PropertyEditor for RectangleEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) {
        let rect = match ctx.value {
            StoredValue::Rectangle(rect) => rect,
            _ => Rect::default(),
        };
        self.fields = [
            Field::from_value(rect.left() as i64),
            Field::from_value(rect.top() as i64),
            Field::from_value(rect.width() as i64),
            Field::from_value(rect.height() as i64),
        ];
        self.current = 0;
        self.hovered = None;
        self.size = ctx.size;
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
    }

    fn set_panel(&mut self, size: Option<Size>) {
        self.panel = panel_inner_size(size);
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        let attr = theme.editor.focused;
        surface.clear(Character::with_attributes(' ', attr));
        if self.panel.is_some() {
            surface.write_string(1, 0, &self.summary(), attr, false);
        } else {
            let label = LABELS[self.current];
            surface.write_string(1, 0, label, attr, false);
            surface.write_char(1 + label.len() as i32, 0, Character::with_attributes(':', attr));
            let x = label.len() as i32 + 2;
            self.paint_field(surface, Point::new(x, 0), self.size.width as i32 - x, self.current, attr, true);
        }
    }

    fn paint_panel(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, _arena: &StringArena) {
        let Some(panel) = self.panel else {
            return;
        };
        if !paint_panel_frame(surface, theme, ctx, false, false) {
            return;
        }
        let field_width = panel.width as i32 - FIELD_X - 1;
        for (index, label) in LABELS.iter().enumerate() {
            let y = index as i32;
            let focused = index == self.current;
            let normal = if !focused && self.hovered == Some(index) {
                theme.menu.text.hovered
            } else {
                theme.menu.text.normal
            };
            surface.fill_horizontal_line_with_size(0, y, panel.width, Character::with_attributes(' ', normal));
            surface.write_string(1, y, label, normal, false);
            let attr = if focused { theme.editor.focused } else { normal };
            self.paint_field(surface, Point::new(FIELD_X - 1, y), field_width + 1, index, attr, focused);
        }
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Up") => self.select(self.current.saturating_sub(1)),
            key!("Down") => self.select(self.current + 1),
            key!("Tab") => self.cycle(true),
            key!("Shift+Tab") => self.cycle(false),
            key!("Back") | key!("Delete") => self.fields[self.current].pop(),
            key!("Enter") => return EditResult::Commit,
            key!("Escape") => return EditResult::Cancel,
            _ => match character {
                '0'..='9' => self.fields[self.current].push(character as u64 - '0' as u64),
                '-' => {
                    let field = &mut self.fields[self.current];
                    if self.current < 2 && field.len == 0 {
                        field.negative = !field.negative;
                    }
                }
                '\0' => return EditResult::Ignored,
                _ => {}
            },
        }
        EditResult::Handled
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) => EditResult::Handled,
            _ => EditResult::Ignored,
        }
    }

    fn on_panel_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match &panel_inner_event(event) {
            MouseEvent::Over(point) => {
                self.hovered = self.field_at(point.x, point.y);
                EditResult::Handled
            }
            MouseEvent::Leave => {
                self.hovered = None;
                EditResult::Ignored
            }
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => {
                if let Some(index) = self.field_at(data.x, data.y) {
                    self.select(index);
                }
                EditResult::Handled
            }
            MouseEvent::Wheel(direction) => {
                match direction {
                    MouseWheelDirection::Up => self.select(self.current.saturating_sub(1)),
                    MouseWheelDirection::Down => self.select(self.current + 1),
                    _ => {}
                }
                EditResult::Handled
            }
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        let [x, y, width, height] = self.fields.map(|field| field.value());
        if width <= 0 || height <= 0 {
            return Err(String::from("Width and height must be greater than 0"));
        }
        if x + width - 1 > i32::MAX as i64 || y + height - 1 > i32::MAX as i64 {
            return Err(String::from("The rectangle is too large"));
        }
        ctx.value = StoredValue::Rectangle(Rect::with_point_and_size(
            Point::new(x as i32, y as i32),
            Size::new(width as u32, height as u32),
        ));
        Ok(())
    }

    fn commit_on_leave(&self) -> bool {
        false
    }
}
