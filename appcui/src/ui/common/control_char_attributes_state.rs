use crate::{graphics::CharAttribute, ui::ControlBase};
/// Character attributes for the common visual states of a control.
///
/// Stores the [`CharAttribute`] used when a control is normal, focused, hovered,
/// inactive, or pressed/selected.
#[derive(Default, Clone, Copy)]
pub struct ControlCharAttributesState {
    pub normal: CharAttribute,
    pub focused: CharAttribute,
    pub hovered: CharAttribute,
    pub inactive: CharAttribute,
    pub pressed_or_selected: CharAttribute,
}
impl ControlCharAttributesState {
    /// Get the character attribute for the control based on the control's state (if it is enabled, focused, hovered, or pressed/selected).
    #[inline(always)]
    pub fn attr_from_state(&self, enabled: bool, focused: bool, hovered: bool, pressed_or_selected: bool) -> CharAttribute {
        match () {
            _ if !enabled => self.inactive,
            _ if pressed_or_selected => self.pressed_or_selected,
            _ if focused => self.focused,
            _ if hovered => self.hovered,
            _ => self.normal,
        }
    }
    /// Get the character attribute for the control based on the control's state.
    #[inline(always)]
    pub fn attr(&self, control: &ControlBase, pressed_or_selected: bool) -> CharAttribute {
        self.attr_from_state(control.is_enabled(), control.has_focus(), control.is_mouse_over(), pressed_or_selected)
    }
}
