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

#[derive(Copy, Clone, Debug)]
pub struct State {
    pub(super) flags: WidgetState,
}
impl State {
    pub fn visible(&self) -> bool {
        self.flags.contains(WidgetState::Visible)
    }
    pub fn enabled(&self) -> bool {
        self.flags.contains(WidgetState::Enabled)
    }
    pub fn hovered(&self) -> bool {
        self.flags.contains(WidgetState::Hovered)
    }
    pub fn pressed(&self) -> bool {
        self.flags.contains(WidgetState::Pressed)
    }
    pub fn focused(&self) -> bool {
        self.flags.contains(WidgetState::Focused)
    }
    pub fn checked(&self) -> bool {
        self.flags.contains(WidgetState::Checked)
    }
}

/// `rect`/`set_rect`, `visible`/`set_visible`, and `enabled`/`set_enabled`.
///
/// Call it inside the struct's `impl`. The path is the value that holds `rect` and `state`.
/// `impl_widget_methods!()` uses `self`. `impl_widget_methods!(base)` uses `self.base`.
macro_rules! impl_widget_methods {
    () => {
        impl_widget_methods!(@emit);
    };
    ($($base:ident).+) => {
        impl_widget_methods!(@emit $($base).+ .);
    };
    (@emit $($prefix:tt)*) => {
        pub fn rect(&self) -> $crate::graphics::Rect {
            self.$($prefix)*rect
        }
        pub fn set_rect(&mut self, r: $crate::graphics::Rect) {
            self.$($prefix)*rect = r;
        }
        pub fn visible(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Visible)
        }
        pub fn set_visible(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Visible);
            } else {
                self.$($prefix)*state.remove(WidgetState::Visible);
            }
        }
        pub fn enabled(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Enabled)
        }
        pub fn set_enabled(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Enabled);
            } else {
                self.$($prefix)*state.remove(WidgetState::Enabled);
            }
        }
        // non public
        pub(super) fn set_hovered(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Hovered);
            } else {
                self.$($prefix)*state.remove(WidgetState::Hovered);
            }
        }
        pub(super) fn set_pressed(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Pressed);
            } else {
                self.$($prefix)*state.remove(WidgetState::Pressed);
            }
        }
    };
}
pub(super) use impl_widget_methods;

pub struct WidgetBase {
    pub(super) rect: Rect,
    pub(super) state: WidgetState,
}
impl WidgetBase {
    pub fn paint<P: Painter>(&self, surface: &mut Surface, painter: &P) {
        if !self.state.contains(WidgetState::Visible) {
            return;
        }
        surface.set_relative_clip(self.rect.left(), self.rect.top(), self.rect.right(), self.rect.bottom());
        surface.set_origin(self.rect.left(), self.rect.top());
        painter.paint(surface, self.rect.size(), State { flags: self.state });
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
    fn paint(&self, surface: &mut Surface, size: Size, state: State);
}

impl<T> Painter for T
where
    T: Fn(&mut Surface, Size, State),
{
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        self(surface, size, state);
    }
}
