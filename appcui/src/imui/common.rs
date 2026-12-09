use crate::graphics::*;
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
    rect: Rect,
    state: WidgetState,
}
