use crate::{
    graphics::*,
    input::{Key, MouseEvent},
};
use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
pub enum WidgetState {
    Visible = 1,
    Enabled = 2,
    Hovered = 4,
    Pressed = 8,
    Focused = 16,
}

pub trait Widget {
    fn base(&self) -> &WidgetBase;
    fn base_mut(&mut self) -> &mut WidgetBase;

    fn rect(&self) -> Rect {
        self.base().rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.base_mut().rect = r;
    }
    fn is_visible(&self) -> bool {
        self.base().state.contains(WidgetState::Visible)
    }
    fn set_visible(&mut self, v: bool) {
        if v {
            self.base_mut().state.set(WidgetState::Visible);
        } else {
            self.base_mut().state.remove(WidgetState::Visible);
        }
    }
    fn is_enabled(&self) -> bool {
        self.base().state.contains(WidgetState::Enabled)
    }
    fn set_enabled(&mut self, v: bool) {
        if v {
            self.base_mut().state.set(WidgetState::Enabled);
        } else {
            self.base_mut().state.remove(WidgetState::Enabled);
        }
    }

    fn is_pressed(&self) -> bool {
        self.base().state.contains(WidgetState::Pressed)
    }

    fn is_focused(&self) -> bool {
        self.base().state.contains(WidgetState::Focused)
    }
}
pub struct WidgetBase {
    pub(super) rect: Rect,
    pub(super) state: WidgetState,
}
impl WidgetBase {
    pub(super) fn set_focused(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Focused);
        } else {
            self.state.remove(WidgetState::Focused);
        }
    }
    pub(super) fn set_hovered(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Hovered);
        } else {
            self.state.remove(WidgetState::Hovered);
        }
    }
    pub(super) fn set_pressed(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Pressed);
        } else {
            self.state.remove(WidgetState::Pressed);
        }
    }
}
pub enum Input {
    Key(Key),
    KeyAndChar((Key, char)),
    Mouse(MouseEvent),
}
impl From<Key> for Input {
    fn from(key: Key) -> Self {
        Input::Key(key)
    }
}
impl From<MouseEvent> for Input {
    fn from(event: MouseEvent) -> Self {
        Input::Mouse(event)
    }
}
impl From<(Key, char)> for Input {
    fn from((key, char): (Key, char)) -> Self {
        Input::KeyAndChar((key, char))
    }
}
pub trait Painter {
    fn paint(&self, surface: &mut Surface, size: Size, state: WidgetState);
}
