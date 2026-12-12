use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Point, Surface};
use crate::input::MouseEvent;

#[derive(Copy, Clone, Debug)]
pub struct ToggleProcessResult {
    changed: bool,
    checked: bool,
}
impl ToggleProcessResult {
    #[inline(always)]
    pub fn checked(&self) -> bool {
        self.checked
    }
    #[inline(always)]
    pub fn changed(&self) -> bool {
        self.changed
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
        if !self.base.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ToggleProcessResult { changed: false, checked: self.checked() };
        }
        let mut changed = false;
        if let Input::Mouse(event) = input.into() {
            let r = self.base.rect;
            match event {
                MouseEvent::Over(p) => self.set_hovered(r.contains(p)),
                MouseEvent::Pressed(md) | MouseEvent::DoubleClick(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    self.set_pressed(inside);
                    self.set_hovered(inside);
                }
                MouseEvent::Drag(md) => {
                    if self.base.state.contains(WidgetState::Pressed) {
                        self.set_hovered(r.contains(Point::new(md.x, md.y)));
                    }
                }
                MouseEvent::Released(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    if self.base.state.contains(WidgetState::Pressed) && inside {
                        if self.checked() {
                            self.set_checked(false);
                        } else {
                            self.set_checked(true);
                        }
                        changed = true;
                    }
                    self.set_pressed(false);
                    self.set_hovered(inside);
                }
                _ => {}
            }
        }
        ToggleProcessResult { changed, checked: self.checked() }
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
