use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Point, Surface};
use crate::input::MouseEvent;

#[derive(Copy, Clone, Debug)]
pub struct ToggleProcessResult {
    checked: bool,
}
impl ToggleProcessResult {
    #[inline(always)]
    pub fn checked(&self) -> bool {
        self.checked
    }
}
pub struct Toggle<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Toggle<P> {
    impl_widget_methods!(base);


    pub fn set_checked(&mut self, checked: bool) {
        if checked {
            self.base.state.set(WidgetState::Checked);
        } else {
            self.base.state.remove(WidgetState::Checked);
        }
    }
    pub fn checked(&self) -> bool {
        self.base.state.contains(WidgetState::Checked)
    }
    pub fn process(&mut self, input: impl Into<Input>) -> ToggleProcessResult {
        let mut checked = false;
        let b = &mut self.base;
        if !b.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ToggleProcessResult { checked };
        }
        if let Input::Mouse(event) = input.into() {
            let r = b.rect;
            match event {
                MouseEvent::Over(p) => self.set_hovered(r.contains(p)),
                MouseEvent::Pressed(md) | MouseEvent::DoubleClick(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    self.set_pressed(inside);
                    self.set_hovered(inside);
                }
                MouseEvent::Drag(md) => {
                    if b.state.contains(WidgetState::Pressed) {
                        self.set_hovered(r.contains(Point::new(md.x, md.y)));
                    }
                }
                MouseEvent::Released(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    if b.state.contains(WidgetState::Pressed) && inside {
                        if self.checked() {
                            self.set_checked(false);
                        } else {
                            self.set_checked(true);
                        }
                        checked = self.checked();
                    }
                    self.set_pressed(false);
                    self.set_hovered(inside);
                }
                _ => {}
            }
        }
        ToggleProcessResult { checked }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter);
    }
}
impl<P: Painter> Deref for Toggle<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
impl<P: Painter> DerefMut for Toggle<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
