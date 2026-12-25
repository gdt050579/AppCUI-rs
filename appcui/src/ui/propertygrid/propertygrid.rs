use std::cmp::Ordering;

use super::{Flags, Properties, PropertyDescriptor, PropertyText, Value};
use crate::prelude::*;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Row {
    Group(u32),
    Property(u32),
}

struct GroupEntry {
    name: PropertyText,
    collapsed: bool,
    count: u32,
}

struct PropertyEntry {
    descriptor: &'static PropertyDescriptor,
    group: u32,
    value: Value,
}

fn compare_text(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_lowercase()).cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

#[CustomControl(internal = true)]
pub struct PropertyGrid {
    flags: Flags,
    descriptors: &'static [PropertyDescriptor],
    groups: Vec<GroupEntry>,
    entries: Vec<PropertyEntry>,
    rows: Vec<Row>,
}

impl PropertyGrid {
    pub fn new(layout: Layout, flags: Flags) -> Self {
        Self {
            base: ControlBase::with_status_flags(layout, StatusFlags::Visible | StatusFlags::Enabled | StatusFlags::AcceptInput),
            flags,
            descriptors: &[],
            groups: Vec::new(),
            entries: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }

    pub fn set_object(&mut self, object: &dyn Properties) {
        let descriptors = object.descriptors();
        if std::ptr::eq(self.descriptors, descriptors) {
            for entry in self.entries.iter_mut() {
                entry.value = object.get(entry.descriptor.id);
            }
            return;
        }
        self.descriptors = descriptors;
        self.build_groups();
        self.entries.clear();
        self.entries.reserve(descriptors.len());
        for descriptor in descriptors {
            let group = self.group_index(&descriptor.group);
            self.entries.push(PropertyEntry {
                descriptor,
                group,
                value: object.get(descriptor.id),
            });
        }
        self.entries
            .sort_by(|a, b| a.group.cmp(&b.group).then_with(|| compare_text(&a.descriptor.name, &b.descriptor.name)));
        self.rebuild_rows();
    }

    fn build_groups(&mut self) {
        self.groups.clear();
        for descriptor in self.descriptors {
            if let Some(group) = self.groups.iter_mut().find(|g| g.name == descriptor.group) {
                group.count += 1;
            } else {
                self.groups.push(GroupEntry {
                    name: descriptor.group,
                    collapsed: false,
                    count: 1,
                });
            }
        }
        self.groups.sort_by(|a, b| compare_text(&a.name, &b.name));
    }

    fn group_index(&self, name: &PropertyText) -> u32 {
        self.groups.iter().position(|g| g.name == *name).unwrap_or(0) as u32
    }

    fn rebuild_rows(&mut self) {
        self.rows.clear();
        let mut index = 0usize;
        for (group_index, group) in self.groups.iter().enumerate() {
            let group_index = group_index as u32;
            self.rows.push(Row::Group(group_index));
            while index < self.entries.len() && self.entries[index].group == group_index {
                if !group.collapsed {
                    self.rows.push(Row::Property(index as u32));
                }
                index += 1;
            }
        }
    }
}
