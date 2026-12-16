use super::{Flags, Type};
use crate::prelude::*;
use crate::ui::rating::events::EventData;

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
        Rating {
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
        }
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

    /// Sets the largest value the control accepts. The value is clamped to 1..=10 and the current
    /// value is re-clamped to it. Raises no event.
    pub fn set_max(&mut self, max: u8) {
        self.max = max.clamp(1, MAX_RATING);
        self.value = self.value.min(self.max);
    }

    /// Same as [`set_value`](Self::set_value)(0).
    #[inline(always)]
    pub fn clear(&mut self) {
        self.value = 0;
    }
    fn row_width(&self) -> u16 {
        if self.flags.contains(Flags::Spaced) {
            (self.max as u16) * 2 - 1
        } else {
            self.max as u16
        }
    }
    fn mouse_to_pos(&self, x: i32, y: i32) -> Option<u8> {
        if (y != 0) || (x < 0) {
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
    fn change_value(&mut self, value: u8) -> EventProcessStatus {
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
        let step = if self.flags.contains(Flags::Spaced) { 2 } else { 1 };
        let width = self.size().width as i32;

        for glyph in 1..=self.max {
            let x = (glyph as i32 - 1) * step;
            if x >= width {
                break;
            }
            let attr = match self.hovered {
                Some(hovered) if glyph <= hovered => theme.symbol.hovered,
                Some(_) => theme.symbol.unchecked,
                None if glyph <= self.value => attr_filled,
                None => attr_empty,
            };
            let ch = if self.hovered.is_some_and(|hovered| glyph <= hovered) || glyph <= self.value {
                self.rating_type.filled()
            } else {
                self.rating_type.empty()
            };
            surface.write_char(x, 0, Character::new(ch, attr.foreground, attr.background, CharFlags::None));
            // Spaced rows leave a cell between glyphs. Fill a gap when the glyphs on
            // both sides are part of the hover preview, so the highlight is continuous.
            if step == 2 && self.hovered.is_some_and(|hovered| glyph < hovered) {
                let gap_x = x + 1;
                if gap_x < width {
                    surface.write_char(gap_x, 0, Character::new(' ', attr.foreground, attr.background, CharFlags::None));
                }
            }
        }
        if self.flags.contains(Flags::ShowValue) {
            let mut text = [0u8; 6];
            let mut len = 1;
            text[0] = b' ';
            if self.value >= 10 {
                text[len] = b'1';
                len += 1;
            }
            text[len] = b'0' + (self.value % 10);
            len += 1;
            text[len] = b'/';
            len += 1;
            if self.max >= 10 {
                text[len] = b'1';
                len += 1;
            }
            text[len] = b'0' + (self.max % 10);
            len += 1;
            let start = self.row_width() as i32;
            if width >= start + len as i32 {
                surface.write_ascii(start, 0, &text[..len], attr_text, false);
            }
        }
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
        let new_value = match key.code {
            KeyCode::Right | KeyCode::Up => self.value.saturating_add(1).min(self.max),
            KeyCode::Left | KeyCode::Down => self.value.saturating_sub(1),
            KeyCode::Home | KeyCode::Backspace | KeyCode::Delete => 0,
            KeyCode::End => self.max,
            _ => match character.to_digit(10) {
                Some(digit) if digit as u8 <= self.max => digit as u8,
                Some(_) => self.value,
                None => return EventProcessStatus::Ignored,
            },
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
                self.hovered = self.mouse_to_pos(point.x, point.y);
                EventProcessStatus::Processed
            }
            MouseEvent::Leave => {
                self.hovered = None;
                EventProcessStatus::Processed
            }
            MouseEvent::Enter => EventProcessStatus::Processed,
            MouseEvent::Pressed(data) => match self.mouse_to_pos(data.x, data.y) {
                Some(glyph) if glyph == self.value => self.change_value(0),
                Some(glyph) => self.change_value(glyph),
                None => EventProcessStatus::Processed,
            },
            MouseEvent::Drag(data) => match self.mouse_to_pos(data.x, data.y) {
                Some(glyph) => self.change_value(glyph),
                None => EventProcessStatus::Processed,
            },
            MouseEvent::Wheel(MouseWheelDirection::Up) => self.change_value(self.value.saturating_add(1).min(self.max)),
            MouseEvent::Wheel(MouseWheelDirection::Down) => self.change_value(self.value.saturating_sub(1)),
            _ => EventProcessStatus::Ignored,
        }
    }
}
