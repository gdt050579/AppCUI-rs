use crate::{graphics::*, input::{Key, MouseEvent}};
use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8)]
enum WidgetState {
    Visible = 1,
    Enabled = 2,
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
}
pub struct WidgetBase {
    pub(super) rect: Rect,
    pub(super) state: WidgetState,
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
    fn paint(&self, surface: &mut Surface, size: Size);
}