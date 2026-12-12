use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

#[derive(Copy, Clone, Debug)]
pub struct ToggleProcessResult {
    changed: bool,
    checked: bool,
    hovered: bool,
    repaint: bool,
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
    #[inline(always)]
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    #[inline(always)]
    pub fn should_repaint(&self) -> bool {
        self.repaint
    }
}
pub struct Toggle<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Toggle<P> {
    pub fn new(rect: Rect, painter: P, checked: bool) -> Self {
        let mut me = Self {
            base: WidgetBase::new(rect),
            painter,
        };
        if checked {
            me.set_checked(true);
        }
        me
    }
    pub fn set_checked(&mut self, checked: bool) {
        if checked {
            self.base.state.set(WidgetState::Checked);
        } else {
            self.base.state.remove(WidgetState::Checked);
        }
    }
    pub fn is_checked(&self) -> bool {
        self.base.state.contains(WidgetState::Checked)
    }
    pub fn process(&mut self, input: impl Into<Input>) -> ToggleProcessResult {
        let r = self.base.process_input(input.into());
        let checked = self.is_checked();
        if r.clicked {
            self.set_checked(!checked);
            ToggleProcessResult {
                changed: true,
                checked: !checked,
                hovered: r.hovered,
                repaint: true,
            }
        } else {
            ToggleProcessResult {
                changed: false,
                checked,
                hovered: r.hovered,
                repaint: r.repaint,
            }
        }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, None);
    }
    impl_widget_methods!(base);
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
