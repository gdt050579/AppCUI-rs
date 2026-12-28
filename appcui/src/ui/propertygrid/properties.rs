use flat_string::FlatString;
use super::{Arena, StoredValue, PropertyValueBuilder};
use crate::utils::FormatNumber;
pub type PropertyText = FlatString<22>;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropertyId(u32);

impl PropertyId {
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    #[inline(always)]
    #[cfg(test)]
    pub(super) fn index(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PropertyKind {
    Bool,
    Integer { format: FormatNumber, min: i64, max: i64 },
    Unsigned { format: FormatNumber, min: u64, max: u64 },
    Float { format: FormatNumber, min: f64, max: f64 },
    String,
    Password,
    Custom,
    Char,
    Color,
    Key,
    Size,
    Point,
    Rectangle,
    Enum(&'static [&'static str]),
    Flags(&'static [&'static str]),
    Rating(u8),
}

impl PropertyKind {
    pub(super) fn rating_max(&self) -> u8 {
        match self {
            PropertyKind::Rating(max) => (*max).clamp(1, 10),
            _ => 10,
        }
    }
}

pub trait PropertyEnum: Copy {
    const NAMES: &'static [&'static str];
    fn to_index(&self) -> u32;
    fn from_index(index: u32) -> Option<Self>;
}

pub trait PropertyFlags: Copy {
    const NAMES: &'static [&'static str];
    fn to_u64(&self) -> u64;
    fn from_u64(value: u64) -> Option<Self>;
}

pub trait PropertySetResult {
    fn into_result(self) -> Result<(), String>;
}

impl PropertySetResult for () {
    fn into_result(self) -> Result<(), String> {
        Ok(())
    }
}

impl PropertySetResult for Result<(), String> {
    fn into_result(self) -> Result<(), String> {
        self
    }
}

#[derive(Copy, Clone, Debug)]
pub struct PropertyDescriptor {
    pub id: PropertyId,
    pub group: PropertyText,
    pub name: PropertyText,
    pub kind: PropertyKind,
    pub readonly: bool,
    pub optional: bool,
}

impl PropertyDescriptor {
    pub const fn new(id: PropertyId, group: &str, name: &str, kind: PropertyKind, readonly: bool) -> Self {
        Self {
            id,
            group: PropertyText::from_str(group),
            name: PropertyText::from_str(name),
            kind,
            readonly,
            optional: false,
        }
    }

    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

pub struct PropertyValue<'a> {
    pub(super) arena: &'a Arena,
    pub(super) value: StoredValue,
}

pub trait Properties {
    fn descriptors(&self) -> &'static [PropertyDescriptor];

    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>>;
    fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String>;
}
