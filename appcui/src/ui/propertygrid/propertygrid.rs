use super::Flags;
use crate::prelude::*;

#[CustomControl(internal = true)]
pub struct PropertyGrid {
    flags: Flags,
}

impl PropertyGrid {
    pub fn new(layout: Layout, flags: Flags) -> Self {
        Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            flags,
        }
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }
}
