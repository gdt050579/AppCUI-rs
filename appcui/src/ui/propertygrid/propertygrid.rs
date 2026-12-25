use super::Flags;
use crate::prelude::*;

#[CustomControl(internal = true)]
/// A control that shows the properties of an object, grouped by category, and lets the user edit them.
///
/// This is a skeleton: the property grid draws nothing, handles no input and raises no events yet.
///
/// # Example
/// ```rust, no_run
/// use appcui::prelude::*;
///
/// let grid = PropertyGrid::new(layout!("d:f"), propertygrid::Flags::ScrollBars);
/// ```
pub struct PropertyGrid {
    flags: Flags,
}

impl PropertyGrid {
    /// Creates a property grid with the given layout and flags.
    pub fn new(layout: Layout, flags: Flags) -> Self {
        Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            flags,
        }
    }

    /// The flags the property grid was created with.
    pub fn flags(&self) -> Flags {
        self.flags
    }
}
