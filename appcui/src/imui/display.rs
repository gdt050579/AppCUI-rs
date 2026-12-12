use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

pub struct Display<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Display<P> {
    pub fn new(rect: Rect, painter: P) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
        }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, None);
    }
    impl_widget_methods!(base);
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
