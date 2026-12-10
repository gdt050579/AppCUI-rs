use crate::graphics::Surface;
use super::common::*;

pub struct Button<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P> Widget for Button<P> where P: Painter {
    fn base(&self) -> &WidgetBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut WidgetBase {
        &mut self.base
    }
}
impl<P: Painter> Button<P> {
    pub fn process(&mut self, input: impl Into<Input>) {
    }
    pub fn paint(&self, surface: &mut Surface) {
        let r = self.base.rect;
        self.painter.paint(surface, r.size());
    }
}