use std::fmt::Write;

use super::arena::{Arena, ArenaIndex};
use super::{PropertyDescriptor, PropertyKind, PropertyValue};
use crate::prelude::*;

#[derive(Copy, Clone, PartialEq, Debug)]
pub(super) enum StoredValue {
    Bool(bool),
    Integer(i64),
    Unsigned(u64),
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

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum ValueRef<'a> {
    Bool(bool),
    Integer(i64),
    Unsigned(u64),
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

impl StoredValue {
    pub(super) fn default_for(kind: PropertyKind, arena: &mut Arena) -> Self {
        match kind {
            PropertyKind::Bool => StoredValue::Bool(false),
            PropertyKind::Integer => StoredValue::Integer(0),
            PropertyKind::Unsigned => StoredValue::Unsigned(0),
            PropertyKind::Float => StoredValue::Float(0.0),
            PropertyKind::String => StoredValue::String(arena.alloc()),
            PropertyKind::Char => StoredValue::Char(' '),
            PropertyKind::Color => StoredValue::Color(Color::Black),
            PropertyKind::Key => StoredValue::Key(Key::default()),
            PropertyKind::Size => StoredValue::Size(Size::default()),
            PropertyKind::Point => StoredValue::Point(Point::default()),
            PropertyKind::Rectangle => StoredValue::Rectangle(Rect::default()),
            PropertyKind::Enum(_) => StoredValue::Enum(0),
            PropertyKind::Flags(_) => StoredValue::Flags(0),
        }
    }

    pub(super) fn matches(&self, kind: PropertyKind) -> bool {
        matches!(
            (self, kind),
            (StoredValue::Bool(_), PropertyKind::Bool)
                | (StoredValue::Integer(_), PropertyKind::Integer)
                | (StoredValue::Unsigned(_), PropertyKind::Unsigned)
                | (StoredValue::Float(_), PropertyKind::Float)
                | (StoredValue::String(_), PropertyKind::String)
                | (StoredValue::Char(_), PropertyKind::Char)
                | (StoredValue::Color(_), PropertyKind::Color)
                | (StoredValue::Key(_), PropertyKind::Key)
                | (StoredValue::Size(_), PropertyKind::Size)
                | (StoredValue::Point(_), PropertyKind::Point)
                | (StoredValue::Rectangle(_), PropertyKind::Rectangle)
                | (StoredValue::Enum(_), PropertyKind::Enum(_))
                | (StoredValue::Flags(_), PropertyKind::Flags(_))
        )
    }

    pub(super) fn duplicate(&self, arena: &mut Arena) -> StoredValue {
        match self {
            StoredValue::String(index) => StoredValue::String(arena.duplicate(*index)),
            other => *other,
        }
    }

    pub(super) fn release(&self, arena: &mut Arena) {
        if let StoredValue::String(index) = self {
            arena.free(*index);
        }
    }

    pub(super) fn as_ref<'a>(&self, arena: &'a Arena) -> ValueRef<'a> {
        match *self {
            StoredValue::Bool(v) => ValueRef::Bool(v),
            StoredValue::Integer(v) => ValueRef::Integer(v),
            StoredValue::Unsigned(v) => ValueRef::Unsigned(v),
            StoredValue::Float(v) => ValueRef::Float(v),
            StoredValue::String(index) => ValueRef::String(arena.string(index)),
            StoredValue::Char(v) => ValueRef::Char(v),
            StoredValue::Color(v) => ValueRef::Color(v),
            StoredValue::Key(v) => ValueRef::Key(v),
            StoredValue::Size(v) => ValueRef::Size(v),
            StoredValue::Point(v) => ValueRef::Point(v),
            StoredValue::Rectangle(v) => ValueRef::Rectangle(v),
            StoredValue::Enum(v) => ValueRef::Enum(v),
            StoredValue::Flags(v) => ValueRef::Flags(v),
        }
    }

    pub(super) fn format(&self, kind: PropertyKind, arena: &Arena, output: &mut String) {
        output.clear();
        match self {
            StoredValue::Bool(v) => output.push_str(if *v { "Yes" } else { "No" }),
            StoredValue::Integer(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Unsigned(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Float(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::String(index) => output.push_str(arena.string(*index)),
            StoredValue::Char(v) => {
                let _ = write!(output, "{} | 0x{:04X}", v, *v as u32);
            }
            StoredValue::Color(v) => output.push_str(v.name()),
            StoredValue::Key(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Size(v) => {
                let _ = write!(output, "{} x {}", v.width, v.height);
            }
            StoredValue::Point(v) => {
                let _ = write!(output, "{}, {}", v.x, v.y);
            }
            StoredValue::Rectangle(v) => {
                let _ = write!(output, "{}, {} - {} x {}", v.left(), v.top(), v.width(), v.height());
            }
            StoredValue::Enum(v) => {
                if let PropertyKind::Enum(names) = kind {
                    output.push_str(names.get(*v as usize).copied().unwrap_or("?"));
                } else {
                    let _ = write!(output, "{}", v);
                }
            }
            StoredValue::Flags(v) => {
                if let PropertyKind::Flags(names) = kind {
                    for (index, name) in names.iter().enumerate().take(64) {
                        if (*v & (1u64 << index)) != 0 {
                            if !output.is_empty() {
                                output.push_str(", ");
                            }
                            output.push_str(name);
                        }
                    }
                    if output.is_empty() {
                        output.push_str("None");
                    }
                } else {
                    let _ = write!(output, "0x{:X}", v);
                }
            }
        }
    }

    pub(super) fn paint(
        &self,
        prop: &PropertyDescriptor,
        arena: &Arena,
        text: &mut String,
        surface: &mut Surface,
        theme: &Theme,
        attr: Option<CharAttribute>,
        enabled: bool,
    ) {
        let value_attr = if !enabled || prop.readonly {
            theme.text.inactive
        } else {
            attr.unwrap_or(theme.text.highlighted)
        };
        surface.write_char(0, 0, Character::with_attributes(' ', value_attr));
        let mut x = 1;
        match self {
            StoredValue::Bool(v) => {
                let (glyph, glyph_attr) = if *v {
                    (SpecialChar::CheckMark.into(), theme.symbol.checked)
                } else {
                    ('x', theme.symbol.unchecked)
                };
                let symbol = Character::with_attributes(glyph, if enabled { glyph_attr } else { theme.text.inactive });
                surface.write_char(x, 0, symbol);
                x += 2;
            }
            StoredValue::Color(c) => {
                let symbol = if enabled {
                    Character::new(SpecialChar::BlockCentered, *c, Color::Transparent, CharFlags::None)
                } else {
                    Character::with_attributes(SpecialChar::BlockCentered, theme.text.inactive)
                };
                surface.write_char(x, 0, symbol);
                x += 2;
            }
            _ => {}
        }
        self.format(prop.kind, arena, text);
        if let StoredValue::Bool(_) = self {
            text.insert(0, '(');
            text.push(')');
        }
        surface.write_string(x, 0, text, value_attr, false);
    }
}

impl<'a> PropertyValue<'a> {
    pub fn as_ref(&self) -> ValueRef<'a> {
        self.value.as_ref(self.arena)
    }
}

pub struct PropertyValueBuilder<'a> {
    arena: &'a mut Arena,
}

impl<'a> PropertyValueBuilder<'a> {
    pub(super) fn new(arena: &'a mut Arena) -> Self {
        Self { arena }
    }

    fn build(self, value: StoredValue) -> PropertyValue<'a> {
        PropertyValue { arena: self.arena, value }
    }

    pub fn bool(self, value: bool) -> PropertyValue<'a> {
        self.build(StoredValue::Bool(value))
    }

    pub fn integer(self, value: i64) -> PropertyValue<'a> {
        self.build(StoredValue::Integer(value))
    }

    pub fn unsigned(self, value: u64) -> PropertyValue<'a> {
        self.build(StoredValue::Unsigned(value))
    }

    pub fn float(self, value: f64) -> PropertyValue<'a> {
        self.build(StoredValue::Float(value))
    }

    pub fn string(self, value: &str) -> PropertyValue<'a> {
        let index = self.arena.alloc();
        self.arena.string_mut(index).push_str(value);
        self.build(StoredValue::String(index))
    }

    pub fn char(self, value: char) -> PropertyValue<'a> {
        self.build(StoredValue::Char(value))
    }

    pub fn color(self, value: Color) -> PropertyValue<'a> {
        self.build(StoredValue::Color(value))
    }

    pub fn key(self, value: Key) -> PropertyValue<'a> {
        self.build(StoredValue::Key(value))
    }

    pub fn size(self, value: Size) -> PropertyValue<'a> {
        self.build(StoredValue::Size(value))
    }

    pub fn point(self, value: Point) -> PropertyValue<'a> {
        self.build(StoredValue::Point(value))
    }

    pub fn rectangle(self, value: Rect) -> PropertyValue<'a> {
        self.build(StoredValue::Rectangle(value))
    }

    pub fn enum_index(self, value: u32) -> PropertyValue<'a> {
        self.build(StoredValue::Enum(value))
    }

    pub fn flags(self, value: u64) -> PropertyValue<'a> {
        self.build(StoredValue::Flags(value))
    }
}
