use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Point, Surface};
use crate::input::MouseEvent;

#[derive(Copy, Clone, Debug)]
pub struct ButtonProcessResult {
    clicked: bool,
}
impl ButtonProcessResult {
    #[inline(always)]
    pub fn clicked(&self) -> bool {
        self.clicked
    }
}
pub struct Button<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Button<P> {
    impl_widget_methods!(base);

    pub fn process(&mut self, input: impl Into<Input>) -> ButtonProcessResult {
        if !self.base.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ButtonProcessResult { clicked: false };
        }
        let mut clicked = false;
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
                    clicked = self.base.state.contains(WidgetState::Pressed) && inside;
                    self.set_pressed(false);
                    self.set_hovered(inside);
                }
                _ => {}
            }
        }
        ButtonProcessResult { clicked }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter);
    }
}
impl<P: Painter> Deref for Button<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
impl<P: Painter> DerefMut for Button<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
