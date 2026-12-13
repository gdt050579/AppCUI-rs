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
pub struct State<'a> {
    pub(super) flags: WidgetState,
    pub(super) text: Option<&'a str>,
}
impl<'a> State<'a> {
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
    pub fn text(&self) -> Option<&'a str> {
        self.text
    }
}
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StateAttr {
    hovered: CharAttribute,
    inactive: CharAttribute,
    pressed: CharAttribute,
    normal: CharAttribute,
}
impl StateAttr {
    pub const fn new(attr: CharAttribute) -> Self {
        Self {
            hovered: attr,
            inactive: attr,
            pressed: attr,
            normal: attr,
        }
    }
    pub const fn with_hovered(mut self, attr: CharAttribute) -> Self {
        self.hovered = attr;
        self
    }
    pub const fn with_inactive(mut self, attr: CharAttribute) -> Self {
        self.inactive = attr;
        self
    }
    pub const fn with_pressed(mut self, attr: CharAttribute) -> Self {
        self.pressed = attr;
        self
    }
    pub fn get(&self, state: State) -> CharAttribute {
        if !state.enabled() { return self.inactive; }
        if state.hovered() {
            if state.pressed() { self.pressed } else { self.hovered }
        } else {
            self.normal
        }
    }
}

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
        pub fn is_visible(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Visible)
        }
        pub fn set_visible(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Visible);
            } else {
                self.$($prefix)*state.remove(WidgetState::Visible);
                self.$($prefix)*state.remove(WidgetState::Pressed | WidgetState::Hovered);
            }
        }
        pub fn is_enabled(&self) -> bool {
            self.$($prefix)*state.contains(WidgetState::Enabled)
        }
        pub fn set_enabled(&mut self, v: bool) {
            if v {
                self.$($prefix)*state.set(WidgetState::Enabled);
            } else {
                self.$($prefix)*state.remove(WidgetState::Enabled);
                self.$($prefix)*state.remove(WidgetState::Pressed | WidgetState::Hovered);
            }
        }
    };
}
pub(super) use impl_widget_methods;

pub(super) struct ProcessInputResult {
    pub(super) clicked: bool,
    pub(super) hovered: bool,
    pub(super) repaint: bool,
}

pub struct WidgetBase {
    pub(super) rect: Rect,
    pub(super) state: WidgetState,
}
impl WidgetBase {
    pub(super) fn new(rect: Rect) -> Self {
        Self { rect, state: WidgetState::Visible | WidgetState::Enabled }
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
    pub(super) fn process_input(&mut self, input: Input) -> ProcessInputResult {
        if !self.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ProcessInputResult {
                clicked: false,
                hovered: false,
                repaint: false,
            };
        }
        let old_state = self.state;
        let clicked = self.process_mouse_input(input);
        ProcessInputResult {
            clicked,
            hovered: self.state.contains(WidgetState::Hovered),
            repaint: old_state != self.state,
        }
    }
    fn process_mouse_input(&mut self, input: Input) -> bool {
        let mut clicked = false;
        if let Input::Mouse(event) = input {
            let r = self.rect;
            match event {
                MouseEvent::Over(p) => self.set_hovered(r.contains(p)),
                MouseEvent::Pressed(md) | MouseEvent::DoubleClick(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    self.set_pressed(inside);
                    self.set_hovered(inside);
                }
                MouseEvent::Drag(md) => {
                    if self.state.contains(WidgetState::Pressed) {
                        self.set_hovered(r.contains(Point::new(md.x, md.y)));
                    }
                }
                MouseEvent::Released(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    clicked = self.state.contains(WidgetState::Pressed) && inside;
                    self.set_pressed(false);
                    self.set_hovered(inside);
                }
                MouseEvent::Leave => {
                    // the pointer left the app (for example, a dialog opened on top of it):
                    // nothing is hovered any more, and a press in progress will not become a click
                    self.set_hovered(false);
                    self.set_pressed(false);
                }
                _ => {}
            }
        }
        clicked
    }
    pub(super) fn paint<P: Painter>(&self, surface: &mut Surface, painter: &P, text: Option<&str>) {
        if !self.state.contains(WidgetState::Visible) {
            return;
        }
        surface.set_relative_clip(self.rect.left(), self.rect.top(), self.rect.right(), self.rect.bottom());
        surface.set_origin(self.rect.left(), self.rect.top());
        painter.paint(surface, self.rect.size(), State { flags: self.state, text });
        surface.reset_clip();
        surface.reset_origin();
    }
}
#[derive(Copy, Clone, Debug)]
pub enum Input {
    Key(Key),
    KeyAndChar(Key, char),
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
        Input::KeyAndChar(key, char)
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
