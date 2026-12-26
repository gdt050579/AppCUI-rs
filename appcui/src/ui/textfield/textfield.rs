use super::{
    events::{EventData, TextFieldEventsType},
    Flags,
};
use crate::prelude::*;
use crate::ui::components::{TextEditComponent, TextEditFlags};

#[CustomControl(overwrite=OnPaint+OnKeyPressed+OnMouseEvent+OnResize+OnFocus, internal=true)]
/// A single-line text input with selection, clipboard, and undo support.
///
/// `TextField` lets the user type, select, and edit text. Optional validation and other
/// behavior are controlled by [`Flags`]. Changes can raise text-changed events.
pub struct TextField {
    edit: TextEditComponent,
    flags: Flags,
}
impl TextField {
    /// Creates a new TextField control with the specified text, layout and flags.
    /// The flags can be a combination of the following values:
    /// * `Flags::Readonly` - if set, the text field will be readonly
    /// * `Flags::ProcessEnter` - if set, the text field will process the Enter key and raise an event
    /// * `Flags::DisableAutoSelectOnFocus` - if set, the text field will not select all text when it gets focus
    ///
    /// # Example
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// let mut textfield = TextField::new("Hello World",
    ///                                    layout!("x:1,y:1,w:20,h:1"),
    ///                                    textfield::Flags::None);
    /// ```
    pub fn new(text: &str, layout: Layout, flags: Flags) -> Self {
        let mut edit_flags = TextEditFlags::Undo;
        if flags.contains(Flags::Readonly) {
            edit_flags |= TextEditFlags::Readonly;
        }
        let mut obj = Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            edit: TextEditComponent::new(text, edit_flags).with_margins(1, 1),
            flags,
        };
        obj.set_size_bounds(3, 1, u16::MAX, u16::MAX);
        obj.edit.set_size(obj.size());
        obj
    }

    /// Returns **true** if the TextField control is readonly, **false** otherwise.
    #[inline(always)]
    pub fn is_readonly(&self) -> bool {
        self.flags.contains(Flags::Readonly)
    }

    /// Returns the text of the TextField control.
    #[inline(always)]
    pub fn text(&self) -> &str {
        self.edit.text()
    }

    /// Sets the text of the TextField control.
    #[inline(always)]
    pub fn set_text(&mut self, text: &str) {
        self.edit.set_text(text);
    }

    /// Reverts the most recent text mutation, if history is available.
    ///
    /// Undo restores text, cursor position and selection to the previous snapshot.
    /// If there is no undo entry, this method has no effect.
    pub fn undo(&mut self) {
        let version = self.edit.text_version();
        self.edit.undo();
        if self.edit.text_version() != version {
            self.notify_text_changed();
        }
    }

    /// Re-applies the most recently undone text mutation, if redo history is available.
    ///
    /// Redo restores text, cursor position and selection to the snapshot that was
    /// previously reverted by [`TextField::undo`]. If there is no redo entry, this
    /// method has no effect.
    pub fn redo(&mut self) {
        let version = self.edit.text_version();
        self.edit.redo();
        if self.edit.text_version() != version {
            self.notify_text_changed();
        }
    }

    fn notify_text_changed(&mut self) {
        self.raise_event(ControlEvent {
            emitter: self.handle,
            receiver: self.event_processor,
            data: ControlEventData::TextField(EventData {
                evtype: TextFieldEventsType::OnTextChanged,
            }),
        });
    }
}
impl OnResize for TextField {
    fn on_resize(&mut self, _old_size: Size, new_size: Size) {
        self.edit.set_size(new_size);
    }
}
impl OnPaint for TextField {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let attr = match () {
            _ if !self.is_enabled() => theme.editor.inactive,
            _ if self.has_focus() => theme.editor.focused,
            _ if self.is_mouse_over() => theme.editor.hovered,
            _ => theme.editor.normal,
        };
        surface.clear(Character::with_attributes(' ', attr));
        self.edit.paint(surface, attr, theme.editor.pressed_or_selected, self.has_focus());
    }
}
impl OnKeyPressed for TextField {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        if key.value() == key!("Enter") && self.flags.contains(Flags::ProcessEnter) {
            self.raise_event(ControlEvent {
                emitter: self.handle,
                receiver: self.event_processor,
                data: ControlEventData::TextField(EventData {
                    evtype: TextFieldEventsType::OnValidate,
                }),
            });
            return EventProcessStatus::Processed;
        }
        let version = self.edit.text_version();
        let status = self.edit.on_key_pressed(key, character);
        if self.edit.text_version() != version {
            self.notify_text_changed();
        }
        status
    }
}
impl OnFocus for TextField {
    fn on_focus(&mut self) {
        if !self.flags.contains(Flags::DisableAutoSelectOnFocus) {
            self.edit.select_all();
        }
    }
}
impl OnMouseEvent for TextField {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        self.edit.on_mouse_event(event)
    }
}
