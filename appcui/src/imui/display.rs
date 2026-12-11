use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::Surface;

pub struct Display<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Display<P> {
    impl_widget_methods!(base);

    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter);
    }
}
impl<P: Painter> Deref for Display<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
impl<P: Painter> DerefMut for Display<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
