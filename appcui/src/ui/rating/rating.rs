use super::{Flags, Type};
use crate::prelude::*;
use crate::ui::rating::events::EventData;

/// The largest `max` a [`Rating`](super::Rating) accepts. It matches the `MAX_RATING_STARS`
/// cap that `ListView`'s rating format already uses.
const MAX_RATING: u8 = 10;

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent, internal = true)]
/// A one-line, focusable control that lets the user pick a whole-number score from 0 to `max`.
///
/// The score is drawn as a row of glyphs (stars by default), filled up to the value. The visual
/// style is controlled by [`Type`] and the extra decorations by [`Flags`]. Every input that
/// changes the value raises `on_value_changed` once.
///
/// # Example
/// ```rust, no_run
/// use appcui::prelude::*;
///
/// let r1 = Rating::new(3, 5, layout!("x:1,y:1,w:12,h:1"));
/// let r2 = Rating::with_type(3, 5, layout!("x:1,y:2,w:12,h:1"),
///                            rating::Type::Hearts,
///                            rating::Flags::ShowValue | rating::Flags::Spaced);
/// ```
pub struct Rating {
    value: u8,
    max: u8,
    rating_type: Type,
    flags: Flags,
    hovered: Option<u8>,
}

impl Rating {
    /// Creates a rating control with stars, `max` points and no flags.
    ///
    /// `max` is clamped to 1..=10 and `value` to 0..=max.
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let rating = Rating::new(3, 5, layout!("x:1,y:1,w:12,h:1"));
    /// ```
    pub fn new(value: u8, max: u8, layout: Layout) -> Self {
        Self::with_type(value, max, layout, Type::Stars, Flags::None)
    }

    /// Creates a rating control with the specified visual style and flags.
    ///
    /// `max` is clamped to 1..=10 and `value` to 0..=max.
    pub fn with_type(value: u8, max: u8, layout: Layout, rating_type: Type, flags: Flags) -> Self {
        let max = max.clamp(1, MAX_RATING);
        let value = value.min(max);
        let mut r = Rating {
            base: ControlBase::with_status_flags(
                layout,
                if flags.contains(Flags::ReadOnly) {
                    StatusFlags::Visible | StatusFlags::Enabled
                } else {
                    StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput
                },
            ),
            value,
            max,
            rating_type,
            flags,
            hovered: None,
        };
        r.update_size_bounds();
        r
    }

    /// The current value, between 0 and [`max`](Self::max).
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value
    }

    /// Sets the value. The value is clamped to 0..=max. Like `CheckBox::set_checked`,
    /// this changes the state only and raises no event.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) {
        self.value = value.min(self.max);
    }

    /// The largest value the control accepts, between 1 and 10.
    #[inline(always)]
    pub fn max(&self) -> u8 {
        self.max
    }

    /// Sets the largest value the control accepts. The value is clamped to 1..=10, the current
    /// value is re-clamped to it, and the size bounds follow the new glyph row. Raises no event.
    pub fn set_max(&mut self, max: u8) {
        self.max = max.clamp(1, MAX_RATING);
        self.value = self.value.min(self.max);
        self.update_size_bounds();
    }

    /// Same as [`set_value`](Self::set_value)(0).
    #[inline(always)]
    pub fn clear(&mut self) {
        self.value = 0;
    }

    /// The width of the glyph row: `max` glyphs, plus `max - 1` spaces with `Flags::Spaced`.
    fn row_width(&self) -> u16 {
        if self.flags.contains(Flags::Spaced) {
            (self.max as u16) * 2 - 1
        } else {
            self.max as u16
        }
    }

    fn update_size_bounds(&mut self) {
        let row_width = self.row_width();
        self.set_size_bounds(row_width, 1, u16::MAX, u16::MAX);
    }

    /// The glyph under column `x` (control-relative), 1-based: `x + 1` without spacing; with
    /// `Flags::Spaced`, `x / 2 + 1` for an even `x` and no glyph for an odd one. Columns past the
    /// glyph row (the value text counts as no glyph) hold no glyph either.
    fn glyph_at(&self, x: i32) -> Option<u8> {
        if x < 0 {
            return None;
        }
        let glyph = if self.flags.contains(Flags::Spaced) {
            if x % 2 == 1 {
                return None;
            }
            x / 2 + 1
        } else {
            x + 1
        };
        u8::try_from(glyph).ok().filter(|g| (1..=self.max).contains(g))
    }

    /// Sets a new value and raises `on_value_changed` once, or leaves everything as it was.
    fn change_value(&mut self, new_value: Option<u8>) -> EventProcessStatus {
        if let Some(value) = new_value {
            if value != self.value {
                self.value = value;
                let emitter = self.handle;
                let receiver = self.event_processor;
                self.raise_event(ControlEvent {
                    emitter,
                    receiver,
                    data: ControlEventData::Rating(EventData { value: self.value }),
                });
            }
            EventProcessStatus::Processed
        } else {
            EventProcessStatus::Processed
        }
    }
}

impl OnPaint for Rating {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let enabled = self.is_enabled();
        let (attr_filled, attr_empty, attr_text) = if !enabled {
            (theme.symbol.inactive, theme.symbol.inactive, theme.text.inactive)
        } else {
            let attr_text = if self.has_focus() {
                theme.text.focused
            } else if self.is_mouse_over() {
                theme.text.hovered
            } else {
                theme.text.normal
            };
            (theme.symbol.checked, theme.symbol.unchecked, attr_text)
        };
        let step: i32 = if self.flags.contains(Flags::Spaced) { 2 } else { 1 };
        let width = self.size().width as i32;

        for glyph in 1..=self.max {
            let x = (glyph as i32 - 1) * step;
            if x >= width {
                break;
            }
            // A hover previews the value under the pointer: the glyphs up to it draw in the
            // hovered symbol color, the rest stay empty-looking.
            let attr = match self.hovered {
                Some(hovered) if glyph <= hovered => theme.symbol.hovered,
                Some(_) => theme.symbol.unchecked,
                None if glyph <= self.value => attr_filled,
                None => attr_empty,
            };
            let ch = if self.hovered.map_or(false, |hovered| glyph <= hovered) || glyph <= self.value {
                self.rating_type.filled()
            } else {
                self.rating_type.empty()
            };
            surface.write_char(x, 0, Character::new(ch, attr.foreground, attr.background, CharFlags::None));
        }

        // The value text follows the row and is dropped (not the glyphs) when it does not fit.
        if self.flags.contains(Flags::ShowValue) {
            let text = format!(" {}/{}", self.value, self.max);
            let start = self.row_width() as i32;
            if width >= start + text.chars().count() as i32 {
                let format = TextFormatBuilder::new()
                    .position(start, 0)
                    .attribute(attr_text)
                    .align(TextAlignment::Left)
                    .build();
                surface.write_text(&text, &format);
            }
        }

        // The cursor sits on the glyph for the current value, or on the first glyph when the
        // value is 0.
        if self.has_focus() {
            let cursor_value = if self.value == 0 { 1 } else { self.value };
            surface.set_cursor((cursor_value as i32 - 1) * step, 0);
        }
    }
}

impl OnKeyPressed for Rating {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        if !self.is_enabled() || self.flags.contains(Flags::ReadOnly) {
            return EventProcessStatus::Processed;
        }
        if key.modifier != KeyModifier::None {
            return EventProcessStatus::Ignored;
        }
        // A key that leaves the value as it was (Right at max, a digit above max) still
        // counts as processed: nothing is raised, but the parent does not get it either.
        let new_value = match key.code {
            KeyCode::Right | KeyCode::Up => Some(self.value.saturating_add(1).min(self.max)),
            KeyCode::Left | KeyCode::Down => Some(self.value.saturating_sub(1)),
            KeyCode::Home | KeyCode::Backspace | KeyCode::Delete => Some(0),
            KeyCode::End => Some(self.max),
            _ => {
                let digit = match character.to_digit(10) {
                    Some(d) => d as u8,
                    None => return EventProcessStatus::Ignored,
                };
                if digit > self.max {
                    Some(self.value)
                } else {
                    Some(digit)
                }
            }
        };
        self.change_value(new_value)
    }
}

impl OnMouseEvent for Rating {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if !self.is_enabled() || self.flags.contains(Flags::ReadOnly) {
            return EventProcessStatus::Processed;
        }
        match event {
            MouseEvent::Over(point) => {
                if point.y == 0 {
                    self.hovered = self.glyph_at(point.x);
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Leave => {
                if self.hovered.is_some() {
                    self.hovered = None;
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Enter => EventProcessStatus::Processed,
            // A press on the current value's glyph clears the value: click again to reset.
            MouseEvent::Pressed(data) => {
                let new_value = match self.glyph_at(data.x) {
                    Some(glyph) if glyph == self.value && data.y == 0 => Some(0),
                    other if data.y == 0 => other,
                    _ => None,
                };
                self.change_value(new_value)
            }
            // A drag follows the glyph under the pointer, like a slider, without the
            // clear-on-same-glyph rule.
            MouseEvent::Drag(data) => {
                let new_value = if data.y == 0 { self.glyph_at(data.x) } else { None };
                self.change_value(new_value)
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.change_value(Some(self.value.saturating_add(1).min(self.max)))
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.change_value(Some(self.value.saturating_sub(1)))
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}
