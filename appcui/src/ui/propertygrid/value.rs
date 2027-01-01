use std::fmt::Write;

use crate::utils::{StringArena, ArenaIndex};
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
    Rating(u8),
    None,
}

/// A read-only view of a [`PropertyValue`], returned by [`PropertyValue::as_ref`].
///
/// The variant matches the [`PropertyKind`] of the property (`String`, `Password` and `Custom`
/// all use `ValueRef::String`). An optional property that has no value is `ValueRef::None`.
///
/// # Example
/// ```rust
/// use appcui::prelude::*;
/// use appcui::ui::propertygrid::{PropertyValue, ValueRef};
///
/// fn as_text(value: &PropertyValue<'_>) -> String {
///     match value.as_ref() {
///         ValueRef::String(text) => String::from(text),
///         ValueRef::Unsigned(v) => v.to_string(),
///         ValueRef::None => String::from("(none)"),
///         _ => String::new(),
///     }
/// }
/// ```
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum ValueRef<'a> {
    /// The value of a [`PropertyKind::Bool`] property.
    Bool(bool),
    /// The value of a [`PropertyKind::Integer`] property.
    Integer(i64),
    /// The value of a [`PropertyKind::Unsigned`] property.
    Unsigned(u64),
    /// The value of a [`PropertyKind::Float`] property.
    Float(f64),
    /// The text of a [`PropertyKind::String`], [`PropertyKind::Password`] or [`PropertyKind::Custom`] property.
    String(&'a str),
    /// The value of a [`PropertyKind::Char`] property.
    Char(char),
    /// The value of a [`PropertyKind::Color`] property.
    Color(Color),
    /// The value of a [`PropertyKind::Key`] property.
    Key(Key),
    /// The value of a [`PropertyKind::Size`] property.
    Size(Size),
    /// The value of a [`PropertyKind::Point`] property.
    Point(Point),
    /// The value of a [`PropertyKind::Rectangle`] property.
    Rectangle(Rect),
    /// The index of the selected name of a [`PropertyKind::Enum`] property.
    Enum(u32),
    /// The selected names of a [`PropertyKind::Flags`] property: bit `i` means the name at index `i`.
    Flags(u64),
    /// The score of a [`PropertyKind::Rating`] property.
    Rating(u8),
    /// An optional property that has no value.
    None,
}

impl StoredValue {
    pub(super) fn check_range(&self, kind: PropertyKind, name: &str) -> Result<(), String> {
        match (self, kind) {
            (StoredValue::Integer(v), PropertyKind::Integer { min, max, .. }) => Self::range_result(*v < min || *v > max, name, min, max, i64::MIN, i64::MAX),
            (StoredValue::Unsigned(v), PropertyKind::Unsigned { min, max, .. }) => Self::range_result(*v < min || *v > max, name, min, max, u64::MIN, u64::MAX),
            (StoredValue::Float(v), PropertyKind::Float { min, max, .. }) => {
                if v.is_nan() {
                    return Err(format!("{} must be a number", name));
                }
                Self::range_result(*v < min || *v > max, name, min, max, f64::NEG_INFINITY, f64::INFINITY)
            }
            _ => Ok(()),
        }
    }

    fn range_result<T: PartialEq + std::fmt::Display>(outside: bool, name: &str, min: T, max: T, lowest: T, highest: T) -> Result<(), String> {
        if !outside {
            return Ok(());
        }
        if max == highest {
            Err(format!("{} must be at least {}", name, min))
        } else if min == lowest {
            Err(format!("{} must be at most {}", name, max))
        } else {
            Err(format!("{} must be between {} and {}", name, min, max))
        }
    }

    pub(super) fn default_for(kind: PropertyKind, arena: &mut StringArena) -> Self {
        match kind {
            PropertyKind::Bool => StoredValue::Bool(false),
            PropertyKind::Integer { min, max, .. } => StoredValue::Integer(0.clamp(min, max.max(min))),
            PropertyKind::Unsigned { min, max, .. } => StoredValue::Unsigned(0.clamp(min, max.max(min))),
            PropertyKind::Float { min, max, .. } => StoredValue::Float(if min > 0.0 { min } else if max < 0.0 { max } else { 0.0 }),
            PropertyKind::String | PropertyKind::Password | PropertyKind::Custom => StoredValue::String(arena.alloc()),
            PropertyKind::Char => StoredValue::Char(' '),
            PropertyKind::Color => StoredValue::Color(Color::Black),
            PropertyKind::Key => StoredValue::Key(Key::default()),
            PropertyKind::Size => StoredValue::Size(Size::default()),
            PropertyKind::Point => StoredValue::Point(Point::default()),
            PropertyKind::Rectangle => StoredValue::Rectangle(Rect::default()),
            PropertyKind::Enum(_) => StoredValue::Enum(0),
            PropertyKind::Flags(_) => StoredValue::Flags(0),
            PropertyKind::Rating(_) => StoredValue::Rating(0),
        }
    }

    pub(super) fn matches(&self, kind: PropertyKind) -> bool {
        matches!(
            (self, kind),
            (StoredValue::Bool(_), PropertyKind::Bool)
                | (StoredValue::Integer(_), PropertyKind::Integer { .. })
                | (StoredValue::Unsigned(_), PropertyKind::Unsigned { .. })
                | (StoredValue::Float(_), PropertyKind::Float { .. })
                | (StoredValue::String(_), PropertyKind::String)
                | (StoredValue::String(_), PropertyKind::Password)
                | (StoredValue::String(_), PropertyKind::Custom)
                | (StoredValue::Char(_), PropertyKind::Char)
                | (StoredValue::Color(_), PropertyKind::Color)
                | (StoredValue::Key(_), PropertyKind::Key)
                | (StoredValue::Size(_), PropertyKind::Size)
                | (StoredValue::Point(_), PropertyKind::Point)
                | (StoredValue::Rectangle(_), PropertyKind::Rectangle)
                | (StoredValue::Enum(_), PropertyKind::Enum(_))
                | (StoredValue::Flags(_), PropertyKind::Flags(_))
                | (StoredValue::Rating(_), PropertyKind::Rating(_))
        )
    }

    pub(super) fn duplicate(&self, arena: &mut StringArena) -> StoredValue {
        match self {
            StoredValue::String(index) => StoredValue::String(arena.duplicate(*index)),
            other => *other,
        }
    }

    pub(super) fn release(&self, arena: &mut StringArena) {
        if let StoredValue::String(index) = self {
            arena.free(*index);
        }
    }

    pub(super) fn as_ref<'a>(&self, arena: &'a StringArena) -> ValueRef<'a> {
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
            StoredValue::Rating(v) => ValueRef::Rating(v),
            StoredValue::None => ValueRef::None,
        }
    }

    pub(super) fn edit_text(&self, kind: PropertyKind, arena: &StringArena, output: &mut String) {
        output.clear();
        match self {
            StoredValue::Char(c) => output.push(*c),
            StoredValue::Integer(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Unsigned(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Float(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Point(v) => {
                let _ = write!(output, "{}, {}", v.x, v.y);
            }
            _ => self.format(kind, arena, output),
        }
    }

    pub(super) fn input_filter(&self) -> Option<fn(char) -> bool> {
        match self {
            StoredValue::Integer(_) => Some(|c| c.is_ascii_hexdigit() || matches!(c, '_' | '-' | 'x' | 'X' | 'o' | 'O')),
            StoredValue::Unsigned(_) => Some(|c| c.is_ascii_hexdigit() || matches!(c, '_' | 'x' | 'X' | 'o' | 'O')),
            StoredValue::Float(_) => Some(|c| c.is_ascii_digit() || matches!(c, '_' | '-' | '+' | '.' | 'e' | 'E')),
            StoredValue::Size(_) => Some(|c| c.is_ascii_digit() || matches!(c, '_' | 'x' | 'X' | ',' | ' ')),
            StoredValue::Point(_) => Some(|c| c.is_ascii_digit() || matches!(c, '_' | '-' | ',' | ' ' | '(' | ')')),
            _ => None,
        }
    }

    pub(super) fn parse(&self, text: &str) -> Result<StoredValue, String> {
        match self {
            StoredValue::Integer(_) => Self::parse_integer(text)
                .map(StoredValue::Integer)
                .ok_or_else(|| format!("'{}' is not a valid integer value", text)),
            StoredValue::Unsigned(_) => Self::parse_unsigned(text)
                .map(StoredValue::Unsigned)
                .ok_or_else(|| format!("'{}' is not a valid unsigned integer value", text)),
            StoredValue::Float(_) => Self::parse_float(text)
                .map(StoredValue::Float)
                .ok_or_else(|| format!("'{}' is not a valid numeric value", text)),
            StoredValue::Size(_) => Self::parse_size(text)
                .map(StoredValue::Size)
                .ok_or_else(|| format!("'{}' is not a valid size (expected width x height)", text)),
            StoredValue::Point(_) => Self::parse_point(text)
                .map(StoredValue::Point)
                .ok_or_else(|| format!("'{}' is not a valid point (expected x, y)", text)),
            StoredValue::Char(_) => {
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Ok(StoredValue::Char(c)),
                    _ => Err(format!("'{}' is not a single character", text)),
                }
            }
            other => Ok(*other),
        }
    }

    pub(super) fn parse_unsigned(text: &str) -> Option<u64> {
        let text = text.trim();
        let (radix, digits) = match text.get(..2) {
            Some("0x") | Some("0X") => (16, &text[2..]),
            Some("0b") | Some("0B") => (2, &text[2..]),
            Some("0o") | Some("0O") => (8, &text[2..]),
            _ => (10, text),
        };
        let mut value: u64 = 0;
        let mut has_digits = false;
        for c in digits.chars() {
            if c == '_' {
                continue;
            }
            let digit = c.to_digit(radix)?;
            value = value.checked_mul(radix as u64)?.checked_add(digit as u64)?;
            has_digits = true;
        }
        has_digits.then_some(value)
    }

    pub(super) fn parse_float(text: &str) -> Option<f64> {
        let mut buffer = [0u8; 256];
        let mut len = 0;
        for &b in text.trim().as_bytes() {
            if b == b'_' {
                continue;
            }
            if !b.is_ascii() || len == buffer.len() {
                return None;
            }
            buffer[len] = b;
            len += 1;
        }
        std::str::from_utf8(&buffer[..len]).ok()?.parse::<f64>().ok()
    }

    pub(super) fn parse_size(text: &str) -> Option<Size> {
        let index = text.find(['x', 'X', ','])?;
        let width = u32::try_from(Self::parse_unsigned(&text[..index])?).ok()?;
        let height = u32::try_from(Self::parse_unsigned(&text[index + 1..])?).ok()?;
        Some(Size::new(width, height))
    }

    pub(super) fn parse_point(text: &str) -> Option<Point> {
        let text = text.trim();
        let text = match text.strip_prefix('(') {
            Some(rest) => rest.strip_suffix(')')?,
            None => text,
        };
        let index = text.find(',')?;
        let x = i32::try_from(Self::parse_integer(&text[..index])?).ok()?;
        let y = i32::try_from(Self::parse_integer(&text[index + 1..])?).ok()?;
        Some(Point::new(x, y))
    }

    pub(super) fn parse_integer(text: &str) -> Option<i64> {
        let text = text.trim();
        match text.strip_prefix('-') {
            Some(rest) => {
                let magnitude = Self::parse_unsigned(rest)?;
                if magnitude == i64::MIN.unsigned_abs() {
                    Some(i64::MIN)
                } else {
                    i64::try_from(magnitude).ok().map(|v| -v)
                }
            }
            None => i64::try_from(Self::parse_unsigned(text)?).ok(),
        }
    }

    fn number_format(kind: PropertyKind) -> FormatNumber {
        match kind {
            PropertyKind::Integer { format, .. } | PropertyKind::Unsigned { format, .. } | PropertyKind::Float { format, .. } => format,
            _ => FormatNumber::new(10),
        }
    }

    pub(super) fn format(&self, kind: PropertyKind, arena: &StringArena, output: &mut String) {
        output.clear();
        match self {
            StoredValue::Bool(v) => output.push_str(if *v { "Yes" } else { "No" }),
            StoredValue::Integer(v) => {
                let mut buffer = [0u8; 256];
                output.push_str(Self::number_format(kind).write_number(*v, &mut buffer).unwrap_or("?"));
            }
            StoredValue::Unsigned(v) => {
                let mut buffer = [0u8; 256];
                output.push_str(Self::number_format(kind).write_number(*v, &mut buffer).unwrap_or("?"));
            }
            StoredValue::Float(v) => {
                let mut buffer = [0u8; 256];
                output.push_str(Self::number_format(kind).write_float(*v, &mut buffer).unwrap_or("?"));
            }
            StoredValue::String(index) => {
                if kind == PropertyKind::Password {
                    Self::write_mask(arena.string(*index), output);
                } else {
                    output.push_str(arena.string(*index));
                }
            }
            StoredValue::Char(v) => {
                let _ = write!(output, "{} | U+{:04X}", v, *v as u32);
            }
            StoredValue::Color(v) => match v.as_rgb() {
                Some((r, g, b)) => {
                    let _ = write!(output, "#{:02X}{:02X}{:02X}", r, g, b);
                }
                None => output.push_str(v.name()),
            },
            StoredValue::None => output.push_str("None"),
            StoredValue::Key(v) => {
                let _ = write!(output, "{}", v);
            }
            StoredValue::Size(v) => {
                let _ = write!(output, "{} x {}", v.width, v.height);
            }
            StoredValue::Point(v) => {
                let _ = write!(output, "({}, {})", v.x, v.y);
            }
            StoredValue::Rectangle(v) => {
                let _ = write!(output, "({}, {}) : {} x {}", v.left(), v.top(), v.width(), v.height());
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
            StoredValue::Rating(v) => Self::write_stars(*v, kind.rating_max(), output),
        }
    }

    pub(super) fn write_mask(text: &str, output: &mut String) {
        for _ in text.chars() {
            output.push('*');
        }
    }

    pub(super) fn write_stars(value: u8, max: u8, output: &mut String) {
        for index in 0..max {
            if index > 0 {
                output.push(' ');
            }
            output.push(if index < value { '★' } else { '☆' });
        }
    }

    pub(super) fn paint(
        &self,
        prop: &PropertyDescriptor,
        arena: &StringArena,
        text: &mut String,
        surface: &mut Surface,
        theme: &Theme,
        attr: Option<CharAttribute>,
        enabled: bool,
    ) {
        let value_attr = if !enabled || prop.readonly || matches!(self, StoredValue::None) {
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
    /// Returns a view of the value, to be matched in [`Properties::set`](super::Properties::set).
    pub fn as_ref(&self) -> ValueRef<'a> {
        self.value.as_ref(self.arena)
    }
}

/// Builds the [`PropertyValue`] returned by [`Properties::get`](super::Properties::get).
///
/// The grid creates one builder for each call to `get`. Use the method that matches the
/// [`PropertyKind`] of the property, or the `optional_*` method for an optional property
/// (one whose descriptor uses [`PropertyDescriptor::optional`]).
///
/// In debug builds the builder panics when it is used in a way that does not match the
/// descriptor: an `optional_*` method on a property that is not optional, a number that does
/// not fit in `i64` / `u64`, or a rating greater than its maximum.
///
/// # Example
/// ```rust, ignore
/// fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>> {
///     match id {
///         NAME => Some(builder.string(&self.name)),
///         WIDTH => Some(builder.unsigned(self.width)),
///         COLOR => Some(builder.optional_color(self.color)),
///         _ => None,
///     }
/// }
/// ```
pub struct PropertyValueBuilder<'a> {
    arena: &'a mut StringArena,
    descriptor: &'static PropertyDescriptor,
}

impl<'a> PropertyValueBuilder<'a> {
    pub(super) fn new(arena: &'a mut StringArena, descriptor: &'static PropertyDescriptor) -> Self {
        Self { arena, descriptor }
    }

    fn build(self, value: StoredValue) -> PropertyValue<'a> {
        PropertyValue { arena: self.arena, value }
    }

    fn check_optional(&self) {
        debug_assert!(
            self.descriptor.optional,
            "property '{}' is not optional: mark its descriptor with .optional() or use a builder method without the optional_ prefix",
            self.descriptor.name.as_str()
        );
    }

    fn none(self) -> PropertyValue<'a> {
        self.build(StoredValue::None)
    }

    /// A value for a [`PropertyKind::Bool`] property.
    pub fn bool(self, value: bool) -> PropertyValue<'a> {
        self.build(StoredValue::Bool(value))
    }

    /// A value for a [`PropertyKind::Integer`] property. Any number type is accepted.
    pub fn integer(self, value: impl Number) -> PropertyValue<'a> {
        let value = value.as_i64().unwrap_or_else(|| {
            debug_assert!(false, "property '{}': value does not fit in an i64", self.descriptor.name.as_str());
            value.to_f64() as i64
        });
        self.build(StoredValue::Integer(value))
    }

    /// A value for a [`PropertyKind::Unsigned`] property. Any number type is accepted.
    pub fn unsigned(self, value: impl Number) -> PropertyValue<'a> {
        let value = value.as_u64().unwrap_or_else(|| {
            debug_assert!(false, "property '{}': value does not fit in an u64", self.descriptor.name.as_str());
            value.to_f64() as u64
        });
        self.build(StoredValue::Unsigned(value))
    }

    /// A value for a [`PropertyKind::Float`] property. Any number type is accepted.
    pub fn float(self, value: impl Number) -> PropertyValue<'a> {
        self.build(StoredValue::Float(value.to_f64()))
    }

    /// A value for a [`PropertyKind::String`], [`PropertyKind::Password`] or
    /// [`PropertyKind::Custom`] property. The text is copied.
    pub fn string(self, value: &str) -> PropertyValue<'a> {
        let index = self.arena.alloc();
        self.arena.string_mut(index).push_str(value);
        self.build(StoredValue::String(index))
    }

    /// A value for a [`PropertyKind::Char`] property.
    pub fn char(self, value: char) -> PropertyValue<'a> {
        self.build(StoredValue::Char(value))
    }

    /// A value for a [`PropertyKind::Color`] property.
    pub fn color(self, value: Color) -> PropertyValue<'a> {
        self.build(StoredValue::Color(value))
    }

    /// A value for a [`PropertyKind::Key`] property.
    pub fn key(self, value: Key) -> PropertyValue<'a> {
        self.build(StoredValue::Key(value))
    }

    /// A value for a [`PropertyKind::Size`] property.
    pub fn size(self, value: Size) -> PropertyValue<'a> {
        self.build(StoredValue::Size(value))
    }

    /// A value for a [`PropertyKind::Point`] property.
    pub fn point(self, value: Point) -> PropertyValue<'a> {
        self.build(StoredValue::Point(value))
    }

    /// A value for a [`PropertyKind::Rectangle`] property.
    pub fn rectangle(self, value: Rect) -> PropertyValue<'a> {
        self.build(StoredValue::Rectangle(value))
    }

    /// A value for a [`PropertyKind::Enum`] property: the index of the selected name
    /// (for a [`PropertyEnum`](super::PropertyEnum) type, `value.to_index()`).
    pub fn enum_index(self, value: u32) -> PropertyValue<'a> {
        self.build(StoredValue::Enum(value))
    }

    /// A value for a [`PropertyKind::Flags`] property: bit `i` selects the name at index `i`
    /// (for a [`PropertyFlags`](super::PropertyFlags) type, `value.to_u64()`).
    pub fn flags(self, value: u64) -> PropertyValue<'a> {
        self.build(StoredValue::Flags(value))
    }

    /// Like [`bool`](Self::bool), for an optional property: `None` means the property has no value.
    pub fn optional_bool(self, value: Option<bool>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.bool(value),
            None => self.none(),
        }
    }

    /// Like [`integer`](Self::integer), for an optional property: `None` means the property has no value.
    pub fn optional_integer(self, value: Option<impl Number>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.integer(value),
            None => self.none(),
        }
    }

    /// Like [`unsigned`](Self::unsigned), for an optional property: `None` means the property has no value.
    pub fn optional_unsigned(self, value: Option<impl Number>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.unsigned(value),
            None => self.none(),
        }
    }

    /// Like [`float`](Self::float), for an optional property: `None` means the property has no value.
    pub fn optional_float(self, value: Option<impl Number>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.float(value),
            None => self.none(),
        }
    }

    /// Like [`string`](Self::string), for an optional property: `None` means the property has no value.
    pub fn optional_string(self, value: Option<&str>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.string(value),
            None => self.none(),
        }
    }

    /// Like [`char`](Self::char), for an optional property: `None` means the property has no value.
    pub fn optional_char(self, value: Option<char>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.char(value),
            None => self.none(),
        }
    }

    /// Like [`color`](Self::color), for an optional property: `None` means the property has no value.
    pub fn optional_color(self, value: Option<Color>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.color(value),
            None => self.none(),
        }
    }

    /// Like [`key`](Self::key), for an optional property: `None` means the property has no value.
    pub fn optional_key(self, value: Option<Key>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.key(value),
            None => self.none(),
        }
    }

    /// Like [`size`](Self::size), for an optional property: `None` means the property has no value.
    pub fn optional_size(self, value: Option<Size>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.size(value),
            None => self.none(),
        }
    }

    /// Like [`point`](Self::point), for an optional property: `None` means the property has no value.
    pub fn optional_point(self, value: Option<Point>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.point(value),
            None => self.none(),
        }
    }

    /// Like [`rectangle`](Self::rectangle), for an optional property: `None` means the property has no value.
    pub fn optional_rectangle(self, value: Option<Rect>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.rectangle(value),
            None => self.none(),
        }
    }

    /// Like [`enum_index`](Self::enum_index), for an optional property: `None` means the property has no value.
    pub fn optional_enum_index(self, value: Option<u32>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.enum_index(value),
            None => self.none(),
        }
    }

    /// Like [`flags`](Self::flags), for an optional property: `None` means the property has no value.
    pub fn optional_flags(self, value: Option<u64>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.flags(value),
            None => self.none(),
        }
    }

    /// A value for a [`PropertyKind::Rating`] property. A value above the maximum is clamped
    /// to it (and panics in debug builds).
    pub fn rating(self, value: u8) -> PropertyValue<'a> {
        let max = self.descriptor.kind.rating_max();
        debug_assert!(value <= max, "property '{}': rating {} is greater than {}", self.descriptor.name.as_str(), value, max);
        self.build(StoredValue::Rating(value.min(max)))
    }

    /// Like [`rating`](Self::rating), for an optional property: `None` means the property has no value.
    pub fn optional_rating(self, value: Option<u8>) -> PropertyValue<'a> {
        self.check_optional();
        match value {
            Some(value) => self.rating(value),
            None => self.none(),
        }
    }
}
