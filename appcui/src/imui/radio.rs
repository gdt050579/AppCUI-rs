use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};

#[derive(Copy, Clone, Debug)]
pub struct RadioProcessResult {
    selected: bool,
    hovered: bool,
    repaint: bool,
}
impl RadioProcessResult {
    #[inline(always)]
    pub fn selected(&self) -> bool {
        self.selected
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
pub struct Radio<P: Painter> {
    base: WidgetBase,
    painter: P,
}
impl<P: Painter> Radio<P> {
    pub fn new(rect: Rect, painter: P, selected: bool) -> Self {
        let mut me = Self {
            base: WidgetBase::new(rect),
            painter,
        };
        if selected {
            me.set_selected(true);
        }
        me
    }
    pub fn set_selected(&mut self, selected: bool) {
        if selected {
            self.base.state.set(WidgetState::Checked);
        } else {
            self.base.state.remove(WidgetState::Checked);
        }
    }
    pub fn is_selected(&self) -> bool {
        self.base.state.contains(WidgetState::Checked)
    }
    pub fn process(&mut self, input: impl Into<Input>) -> RadioProcessResult {
        let old_state = self.base.state;
        let clicked = self.base.process_click(input.into());
        let hovered = self.base.state.contains(WidgetState::Hovered);
        let repaint = old_state != self.base.state;
        let selected = clicked && !self.is_selected();
        if selected { self.set_selected(true); }
        RadioProcessResult { selected, hovered, repaint }
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter);
    }
    impl_widget_methods!(base);
}
impl<P: Painter> Deref for Radio<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
impl<P: Painter> DerefMut for Radio<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
