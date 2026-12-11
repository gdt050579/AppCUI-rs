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
        if let Input::Mouse(event) = input.into() {
            let rect = self.base.rect;
            match event {
                MouseEvent::Enter | MouseEvent::Leave => {}
                MouseEvent::Over(point) => self.base.set_hovered(rect.contains(point)),
                MouseEvent::Pressed(md) => {
                    if rect.contains(Point::new(md.x, md.y)) {
                        self.base.set_pressed(true);
                    }
                }
                MouseEvent::Released(md) | MouseEvent::DoubleClick(md) => {
                    self.base.set_pressed(false);
                    clicked = rect.contains(Point::new(md.x, md.y));
                }
                MouseEvent::Drag(md) => {
                    self.base.set_hovered(rect.contains(Point::new(md.x, md.y)));
                }
                MouseEvent::Wheel(_) => {}
            }
        }
        ButtonProcessResult { clicked }
    }
    pub fn paint(&self, surface: &mut Surface) {
        if !Widget::is_visible(self) {
            return;
        }
        let r = self.base.rect;
        surface.set_clip(r.left(), r.top(), r.right(), r.bottom());
        surface.set_origin(r.left(), r.top());
        self.painter.paint(surface, r.size(), self.base.state);
        surface.reset_clip();
        surface.reset_origin();
    }
}
