use super::common::*;
use crate::graphics::{Point, Surface};
use crate::input::MouseEvent;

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
impl<P> Widget for Button<P>
where
    P: Painter,
{
    fn base(&self) -> &WidgetBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut WidgetBase {
        &mut self.base
    }
}
impl<P: Painter> Button<P> {
    pub fn process(&mut self, input: impl Into<Input>) -> ButtonProcessResult {
        let mut clicked = false;
        let b = &mut self.base;
        if !b.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return ButtonProcessResult { clicked };
        }
        if let Input::Mouse(event) = input.into() {
            let r = b.rect;
            match event {
                MouseEvent::Over(p) => b.set_hovered(r.contains(p)),
                MouseEvent::Pressed(md) | MouseEvent::DoubleClick(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    b.set_pressed(inside);
                    b.set_hovered(inside);
                }
                MouseEvent::Drag(md) => {
                    if b.state.contains(WidgetState::Pressed) {
                        b.set_hovered(r.contains(Point::new(md.x, md.y)));
                    }
                }
                MouseEvent::Released(md) => {
                    let inside = r.contains(Point::new(md.x, md.y));
                    clicked = b.state.contains(WidgetState::Pressed) && inside;
                    b.set_pressed(false);
                    b.set_hovered(inside);
                }
                _ => {}
            }
        }
        ButtonProcessResult { clicked }
    }
    pub fn paint(&self, surface: &mut Surface) {
        if !Widget::is_visible(self) {
            return;
        }
        let r = self.base.rect;
        surface.set_relative_clip(r.left(), r.top(), r.right(), r.bottom());
        surface.set_origin(r.left(), r.top());
        self.painter.paint(surface, r.size(), self.base.state);
        surface.reset_clip();
        surface.reset_origin();
    }
}
