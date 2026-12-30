use super::{panel_inner_event, panel_inner_size, paint_panel_frame, StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;
use crate::ui::components::{TextEditComponent, TextEditFlags};

const PANEL_MIN_WIDTH: u8 = 20;
const PANEL_MIN_HEIGHT: u8 = 3;
const PANEL_HEIGHT: u8 = 7;

pub(in super::super) struct CustomEditor {
    edit: TextEditComponent,
    header: Size,
    panel: Option<Size>,
}

impl Default for CustomEditor {
    fn default() -> Self {
        Self {
            edit: TextEditComponent::with_string(String::new(), TextEditFlags::None),
            header: Size::default(),
            panel: None,
        }
    }
}

impl CustomEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: PANEL_MIN_WIDTH,
            min_height: PANEL_MIN_HEIGHT,
            prefered_hight: PANEL_HEIGHT,
        }
    }

    fn release_text(&mut self, ctx: &EditorContext, arena: &mut StringArena) {
        let text = self.edit.take_text();
        if let StoredValue::String(index) = ctx.value {
            *arena.string_mut(index) = text;
        }
    }

    fn apply_size(&mut self) {
        match self.panel {
            Some(inner) => {
                self.edit.set_margins(0, 0);
                self.edit.set_size(inner);
            }
            None => {
                self.edit.set_margins(1, 1);
                self.edit.set_size(self.header);
            }
        }
    }

    fn to_result(status: EventProcessStatus) -> EditResult {
        match status {
            EventProcessStatus::Processed => EditResult::Handled,
            EventProcessStatus::Ignored => EditResult::Ignored,
        }
    }
}

impl PropertyEditor for CustomEditor {
    fn init(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        let text = match ctx.value {
            StoredValue::String(index) => std::mem::take(arena.string_mut(index)),
            _ => String::new(),
        };
        self.edit = TextEditComponent::with_string(text, TextEditFlags::None);
        self.header = ctx.size;
        self.apply_size();
        self.edit.select_all();
    }

    fn resize(&mut self, size: Size) {
        self.header = size;
        if self.panel.is_none() {
            self.edit.set_size(size);
        }
    }

    fn set_panel(&mut self, size: Option<Size>) {
        self.panel = panel_inner_size(size);
        self.apply_size();
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        if self.panel.is_some() {
            surface.write_string(1, 0, self.edit.text(), theme.editor.focused, false);
        } else {
            self.edit.paint(surface, theme.editor.focused, theme.editor.pressed_or_selected, true);
        }
    }

    fn paint_panel(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, _arena: &StringArena) {
        if self.panel.is_none() || !paint_panel_frame(surface, theme, ctx, false, false) {
            return;
        }
        surface.clear(Character::with_attributes(' ', theme.editor.focused));
        self.edit.paint(surface, theme.editor.focused, theme.editor.pressed_or_selected, true);
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        if self.panel.is_none() && matches!(key.value(), key!("Up") | key!("Down") | key!("Shift+Up") | key!("Shift+Down")) {
            return EditResult::Ignored;
        }
        Self::to_result(self.edit.on_key_pressed(key, character))
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        if self.panel.is_some() {
            return match event {
                MouseEvent::Pressed(_) | MouseEvent::DoubleClick(_) => EditResult::Handled,
                _ => EditResult::Ignored,
            };
        }
        Self::to_result(self.edit.on_mouse_event(event))
    }

    fn on_panel_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        Self::to_result(self.edit.on_mouse_event(&panel_inner_event(event)))
    }

    fn commit(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) -> Result<(), String> {
        self.release_text(ctx, arena);
        Ok(())
    }

    fn cancel(&mut self, ctx: &mut EditorContext, arena: &mut StringArena) {
        self.release_text(ctx, arena);
    }
}
