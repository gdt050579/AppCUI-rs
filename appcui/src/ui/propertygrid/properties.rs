use flat_string::FlatString;

use crate::graphics::{Color, Point, Rect, Size};
use crate::input::Key;

pub type PropertyText = FlatString<22>;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropertyId(u32);

impl PropertyId {
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    #[inline(always)]
    pub(super) fn index(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PropertyKind {
    Bool,
    Integer,
    Float,
    String,
    Char,
    Color,
    Key,
    Size,
    Point,
    Rectangle,
    Enum(&'static [&'static str]),
    Flags(&'static [&'static str]),
}

#[derive(Copy, Clone, Debug)]
pub struct PropertyDescriptor {
    pub id: PropertyId,
    pub group: PropertyText,
    pub name: PropertyText,
    pub kind: PropertyKind,
    pub readonly: bool,
}

impl PropertyDescriptor {
    pub const fn new(id: PropertyId, group: &str, name: &str, kind: PropertyKind, readonly: bool) -> Self {
        Self {
            id,
            group: PropertyText::from_str(group),
            name: PropertyText::from_str(name),
            kind,
            readonly,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Char(char),
    Color(Color),
    Key(Key),
    Size(Size),
    Point(Point),
    Rectangle(Rect),
    Enum(u32),
    Flags(u64),
}

impl Value {
    pub(super) fn copy_from(&mut self, other: &Value, arena: &mut Arena) {
        match (&mut *self, other) {
            (Value::String(destination), Value::String(source)) => {
                destination.clear();
                destination.push_str(source);
            }
            (_, Value::String(source)) => {
                let mut s = arena.temp_string.take().unwrap_or_default();
                s.clear();
                s.push_str(source);
                *self = Value::String(s);
            }
            _ => {
                if let Value::String(old) = std::mem::replace(self, other.clone()) {
                    arena.temp_string = Some(old);
                }
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Arena {
    temp_string: Option<String>,
}

pub trait Properties {
    fn descriptors(&self) -> &'static [PropertyDescriptor];

    fn get(&self, id: PropertyId) -> Value;

    fn set(&mut self, id: PropertyId, value: Value) -> Result<(), String>;
}
