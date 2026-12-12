use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::Surface;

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
        ButtonProcessResult { clicked: self.base.process_click(input.into()) }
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
