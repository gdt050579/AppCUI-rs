use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

#[derive(Copy, Clone, Debug)]
pub struct ButtonProcessResult {
    clicked: bool,
    hovered: bool,
    repaint: bool,
}
impl ButtonProcessResult {
    #[inline(always)]
    pub fn clicked(&self) -> bool {
        self.clicked
    }
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}
pub struct Button<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Button<P> {
    pub fn new(rect: Rect, painter: P) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
        }
    }
    pub fn process(&mut self, input: impl Into<Input>) -> ButtonProcessResult {
        let old_state = self.base.state;
        let clicked = self.base.process_click(input.into());
        let hovered = self.base.state.contains(WidgetState::Hovered);
        let repaint = old_state != self.base.state;
        ButtonProcessResult { clicked, hovered, repaint }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter);
    }

    impl_widget_methods!(base);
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
