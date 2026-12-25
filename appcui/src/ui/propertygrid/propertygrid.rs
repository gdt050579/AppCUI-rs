use super::{Flags, Properties, PropertyDescriptor, Value};
use crate::prelude::*;

struct PropertyEntry {
    descriptor: &'static PropertyDescriptor,
    value: Value,
}

#[CustomControl(internal = true)]
pub struct PropertyGrid {
    flags: Flags,
    entries: Vec<PropertyEntry>,
    visible: Vec<u32>,
}

impl PropertyGrid {
    pub fn new(layout: Layout, flags: Flags) -> Self {
        Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            flags,
            entries: Vec::new(),
            visible: Vec::new(),
        }
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }

    pub fn set_object(&mut self, object: &dyn Properties) {
        let descriptors = object.descriptors();
        let same_layout = self.entries.len() == descriptors.len()
            && self.entries.iter().zip(descriptors).all(|(e, d)| std::ptr::eq(e.descriptor, d));
        if same_layout {
            for entry in self.entries.iter_mut() {
                entry.value = object.get(entry.descriptor.id);
            }
        } else {
            self.entries.clear();
            self.entries.reserve(descriptors.len());
            for descriptor in descriptors {
                self.entries.push(PropertyEntry {
                    descriptor,
                    value: object.get(descriptor.id),
                });
            }
            self.visible.clear();
            self.visible.extend(0..self.entries.len() as u32);
        }
    }
}
