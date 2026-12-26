use super::arena::{ArenaIndex, Arena};
use super::PropertyValue;
use crate::prelude::*;

#[derive(Copy, Clone, PartialEq, Debug)]
pub(super) enum StoredValue {
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(ArenaIndex),
    Char(char),
    Color(Color),
    Key(Key),
    Size(Size),
    Point(Point),
    Rectangle(Rect),
    Enum(u32),
    Flags(u64),
}

pub enum ValueRef<'a> {
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(&'a str),
    Char(char),
    Color(Color),
    Key(Key),
    Size(Size),
    Point(Point),
    Rectangle(Rect),
    Enum(u32),
    Flags(u64),   
}

pub struct PropertyValueBuilder<'a> {
    arena: &'a mut Arena,
}
impl<'a> PropertyValueBuilder<'a> {
    pub fn bool(self, value: bool) -> PropertyValue<'a> {
        PropertyValue {
            arena: self.arena,
            value: StoredValue::Bool(value),
        }
    }
}