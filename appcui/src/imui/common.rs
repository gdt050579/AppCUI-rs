use crate::{
    graphics::*,
    input::{Key, MouseEvent},
};
use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
pub(super) enum WidgetState {
    Visible = 1,
    Enabled = 2,
    Hovered = 4,
    Pressed = 8,
    Focused = 16,
    Checked = 32,
}

pub struct WidgetBase {
    pub(super) rect: Rect,
    pub(super) state: WidgetState,
}
impl WidgetBase {
   
    pub fn rect(&self) -> Rect {
        self.rect
    }
    pub fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    pub fn visible(&self) -> bool {
        self.state.contains(WidgetState::Visible)
    }
    pub fn set_visible(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Visible);
        } else {
            self.state.remove(WidgetState::Visible);
        }
    }
    pub fn enabled(&self) -> bool {
        self.state.contains(WidgetState::Enabled)
    }
    pub fn set_enabled(&mut self, v: bool) {
        if v {
            self.state.set(WidgetState::Enabled);
        } else {
            self.state.remove(WidgetState::Enabled);
        }
    }

    pub fn pressed(&self) -> bool {
        self.state.contains(WidgetState::Pressed)
    }

    pub fn focused(&self) -> bool {
        self.state.contains(WidgetState::Focused)
    }
    pub fn checked(&self) -> bool {
        self.state.contains(WidgetState::Checked)
    }    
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
    pub fn paint<P: Painter>(&self, surface: &mut Surface, painter: &P) {
        if !self.state.contains(WidgetState::Visible) {
            return;
        }
        surface.set_relative_clip(self.rect.left(), self.rect.top(), self.rect.right(), self.rect.bottom());
        surface.set_origin(self.rect.left(), self.rect.top());
        painter.paint(surface, self);
        surface.reset_clip();
        surface.reset_origin();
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
    fn paint(&self, surface: &mut Surface, base: &WidgetBase);
}
