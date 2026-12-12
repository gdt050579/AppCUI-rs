use std::ops::{Deref, DerefMut};

use super::common::{impl_widget_methods, *};
use crate::graphics::{Rect, Surface};
use crate::input::{KeyCode, KeyModifier};

#[derive(Copy, Clone, Debug)]
pub struct EditProcessResult {
    changed: bool,
    submitted: bool,
    focus_requested: bool,
    hovered: bool,
    repaint: bool,
}
impl EditProcessResult {
    #[inline(always)]
    pub fn changed(&self) -> bool {
        self.changed
    }
    #[inline(always)]
    pub fn submitted(&self) -> bool {
        self.submitted
    }
    #[inline(always)]
    pub fn focus_requested(&self) -> bool {
        self.focus_requested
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

fn accept_any(ch: char) -> bool {
    !ch.is_control()
}

pub struct Edit<P: Painter> {
    base: WidgetBase,
    painter: P,
    text: String,
    max_len: Option<usize>,
    filter: fn(char) -> bool,
}
impl<P: Painter> Edit<P> {
    pub fn new(rect: Rect, painter: P, text: &str) -> Self {
        Self {
            base: WidgetBase::new(rect),
            painter,
            text: text.to_string(),
            max_len: None,
            filter: accept_any,
        }
    }
    pub fn with_max_len(mut self, max_len: usize) -> Self {
        self.max_len = Some(max_len);
        self.truncate_to_max_len();
        self
    }
    pub fn with_filter(mut self, filter: fn(char) -> bool) -> Self {
        self.filter = filter;
        self
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
        self.truncate_to_max_len();
    }
    pub fn clear(&mut self) {
        self.text.clear();
    }
    pub fn is_focused(&self) -> bool {
        self.base.state.contains(WidgetState::Focused)
    }
    pub fn set_focused(&mut self, focused: bool) {
        if focused {
            self.base.state.set(WidgetState::Focused);
        } else {
            self.base.state.remove(WidgetState::Focused);
        }
    }
    pub fn process(&mut self, input: impl Into<Input>) -> EditProcessResult {
        let input = input.into();
        let r = self.base.process_input(input);
        let mut result = EditProcessResult {
            changed: false,
            submitted: false,
            focus_requested: r.clicked && !self.is_focused(),
            hovered: r.hovered,
            repaint: r.repaint,
        };
        if !self.is_focused() || !self.base.state.contains(WidgetState::Visible | WidgetState::Enabled) {
            return result;
        }
        let (key, ch) = match input {
            Input::Key(key) => (key, '\0'),
            Input::KeyAndChar((key, ch)) => (key, ch),
            Input::Mouse(_) => return result,
        };
        if key.modifier.contains_one(KeyModifier::Ctrl | KeyModifier::Alt) {
            return result;
        }
        match key.code {
            KeyCode::Backspace => result.changed = self.text.pop().is_some(),
            KeyCode::Enter => result.submitted = true,
            _ => {
                if ch != '\0' && !ch.is_control() && (self.filter)(ch) && !self.is_full() {
                    self.text.push(ch);
                    result.changed = true;
                }
            }
        }
        result.repaint |= result.changed;
        result
    }
    #[inline(always)]
    pub fn paint(&self, surface: &mut Surface) {
        self.base.paint(surface, &self.painter, Some(&self.text));
    }
    impl_widget_methods!(base);

    fn is_full(&self) -> bool {
        self.max_len.is_some_and(|max| self.text.chars().count() >= max)
    }
    fn truncate_to_max_len(&mut self) {
        if let Some(max) = self.max_len {
            if let Some((index, _)) = self.text.char_indices().nth(max) {
                self.text.truncate(index);
            }
        }
    }
}
impl<P: Painter> Deref for Edit<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.painter
    }
}
impl<P: Painter> DerefMut for Edit<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.painter
    }
}
