use flat_string::FlatString;
use super::{StringArena, StoredValue, PropertyValueBuilder};
use crate::utils::FormatNumber;
/// The text used for the name and the group of a property: at most 22 bytes, stored inline.
///
/// Longer text is cut at the last whole character that fits.
pub type PropertyText = FlatString<22>;

/// Identifies a property of an object.
///
/// The id is chosen by the object: the grid only passes it back to [`Properties::get`] and
/// [`Properties::set`] and to the events. Ids must be unique among the descriptors of one object.
/// `#[derive(Properties)]` numbers the properties from 0 and adds a constant for each one
/// (a field `start_key` gets `Self::START_KEY`).
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropertyId(u32);

impl PropertyId {
    /// Creates a property id from a number.
    ///
    /// # Example
    /// ```rust
    /// use appcui::prelude::*;
    ///
    /// const WIDTH: propertygrid::PropertyId = propertygrid::PropertyId::new(0);
    /// const HEIGHT: propertygrid::PropertyId = propertygrid::PropertyId::new(1);
    /// assert_ne!(WIDTH, HEIGHT);
    /// ```
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    #[inline(always)]
    #[cfg(test)]
    pub(super) fn index(&self) -> usize {
        self.0 as usize
    }
}

/// The type of a property: how its value is stored, displayed and edited.
///
/// The value of a property (built with [`PropertyValueBuilder`] and read with
/// [`PropertyValue::as_ref`](super::PropertyValue::as_ref)) must match its kind. The
/// [`ValueRef`](super::ValueRef) variant for each kind is given below.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PropertyKind {
    /// A boolean, shown as a check mark (`√ (Yes)` / `x (No)`). Space, Enter or a click toggles it.
    /// Value: `ValueRef::Bool`.
    Bool,
    /// A signed integer, edited as text. Decimal, `0x` (hexadecimal), `0b` (binary) and `0o`
    /// (octal) are accepted, and `_` can be used to group digits. Values outside `min..=max`
    /// are rejected. `format` controls how the value is displayed. Value: `ValueRef::Integer`.
    Integer {
        /// How the value is displayed (base, digit grouping, prefix, suffix, ...).
        format: FormatNumber,
        /// The smallest accepted value.
        min: i64,
        /// The largest accepted value.
        max: i64,
    },
    /// An unsigned integer, edited like [`Integer`](Self::Integer) but without a sign.
    /// Value: `ValueRef::Unsigned`.
    Unsigned {
        /// How the value is displayed (base, digit grouping, prefix, suffix, ...).
        format: FormatNumber,
        /// The smallest accepted value.
        min: u64,
        /// The largest accepted value.
        max: u64,
    },
    /// A floating point number, edited as text (`1.5`, `-2e3`, `1_000.25`). NaN and values
    /// outside `min..=max` are rejected. Value: `ValueRef::Float`.
    Float {
        /// How the value is displayed (number of decimals, digit grouping, prefix, suffix, ...).
        format: FormatNumber,
        /// The smallest accepted value.
        min: f64,
        /// The largest accepted value.
        max: f64,
    },
    /// A single line of text. Value: `ValueRef::String`.
    String,
    /// A secret text, shown as one `*` per character. The editor only appends characters
    /// and removes the last one (Backspace). Value: `ValueRef::String`.
    Password,
    /// A text that the object converts to and from its own type (for example a list of
    /// numbers or a 3D point). It is edited in a 7-row panel with wrapping; the object's
    /// `set` method parses it and returns an error if the text is not valid.
    /// Value: `ValueRef::String`.
    Custom,
    /// A character, shown as `A | U+0041`. The editor accepts a character or its code (in
    /// hexadecimal). Value: `ValueRef::Char`.
    Char,
    /// A color, picked from the 16 colors palette, `Transparent`, or (with the `TRUE_COLORS`
    /// feature) any RGB value. Value: `ValueRef::Color`.
    Color,
    /// A key combination (for example `Ctrl+F2`). The editor waits for the next key that is
    /// pressed. Value: `ValueRef::Key`.
    Key,
    /// A size, shown and edited as `width x height`. Value: `ValueRef::Size`.
    Size,
    /// A point, shown as `(x, y)` and edited as `x, y`. Value: `ValueRef::Point`.
    Point,
    /// A rectangle, shown as `(x, y) : width x height` and edited in a panel with four
    /// fields. Width and height must be greater than 0. Value: `ValueRef::Rectangle`.
    Rectangle,
    /// One value from a list of names, shown as the name and picked from a list.
    /// The value is the index in the list. Usually filled from [`PropertyEnum::NAMES`].
    /// Value: `ValueRef::Enum`.
    Enum(&'static [&'static str]),
    /// Any combination of a list of names, shown as the selected names separated by `, `
    /// (or `None`). Bit `i` of the value means the name at index `i`. Usually filled from
    /// [`PropertyFlags::NAMES`]. Value: `ValueRef::Flags`.
    Flags(&'static [&'static str]),
    /// A score from 0 to the given maximum (clamped to 1..=10), shown as stars
    /// (`★ ★ ★ ☆ ☆`). Value: `ValueRef::Rating`.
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

/// A Rust enum that can be shown as a [`PropertyKind::Enum`] property.
///
/// The variants are identified by their position in [`NAMES`](Self::NAMES). Use
/// `#[derive(PropertyEnum)]` to implement this trait for an enum with no fields.
///
/// # Example
/// ```rust
/// use appcui::prelude::*;
///
/// #[derive(Copy, Clone, PartialEq, Debug)]
/// enum Align {
///     Left,
///     Center,
///     Right,
/// }
///
/// impl propertygrid::PropertyEnum for Align {
///     const NAMES: &'static [&'static str] = &["Left", "Center", "Right"];
///     fn to_index(&self) -> u32 {
///         *self as u32
///     }
///     fn from_index(index: u32) -> Option<Self> {
///         match index {
///             0 => Some(Align::Left),
///             1 => Some(Align::Center),
///             2 => Some(Align::Right),
///             _ => None,
///         }
///     }
/// }
/// ```
pub trait PropertyEnum: Copy {
    /// The names shown in the grid, one for each variant, in the order of their index.
    const NAMES: &'static [&'static str];
    /// The index of the variant in [`NAMES`](Self::NAMES).
    fn to_index(&self) -> u32;
    /// The variant at `index`, or `None` if `index` is not a valid position in [`NAMES`](Self::NAMES).
    fn from_index(index: u32) -> Option<Self>;
}

/// A set of bit flags that can be shown as a [`PropertyKind::Flags`] property.
///
/// The grid works with positions, not with the real values of the flags: bit `i` of the
/// `u64` means the flag named `NAMES[i]`. A type whose flags are `1`, `4` and `8` uses bits
/// `0`, `1` and `2`. [`EnumBitFlags`](https://crates.io/crates/EnumBitFlags) (version 1.1 or
/// newer) implements this trait with `#[EnumBitFlags(property_flags = true)]`.
pub trait PropertyFlags: Copy {
    /// The names shown in the grid, one for each flag.
    const NAMES: &'static [&'static str];
    /// The flags that are set, as bit positions in [`NAMES`](Self::NAMES).
    fn to_u64(&self) -> u64;
    /// The flags for the bit positions in `value`, or `None` if `value` has a bit that does
    /// not match a name.
    fn from_u64(value: u64) -> Option<Self>;
}

/// The result of a setter method used with `#[derive(Properties)]` (`set: method`).
///
/// A setter can return `()` (it always succeeds) or `Result<(), String>` (the error message is
/// shown to the user and sent to
/// [`on_property_update_error`](super::events::PropertyGridEvents::on_property_update_error)).
pub trait PropertySetResult {
    /// Converts the setter result into a `Result`.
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

/// Describes one property of an object: its id, name, group and kind.
///
/// The descriptors of an object are returned by [`Properties::descriptors`], usually from a
/// `static` array. The grid shows the properties sorted by name, inside groups sorted by name.
///
/// # Example
/// ```rust
/// use appcui::prelude::*;
/// use appcui::ui::propertygrid::{PropertyDescriptor, PropertyId, PropertyKind};
///
/// static DESCRIPTORS: [PropertyDescriptor; 2] = [
///     PropertyDescriptor::new(PropertyId::new(0), "General", "Name", PropertyKind::String, false),
///     PropertyDescriptor::new(PropertyId::new(1), "General", "Color", PropertyKind::Color, false).optional(),
/// ];
/// ```
#[derive(Copy, Clone, Debug)]
pub struct PropertyDescriptor {
    /// The id passed to [`Properties::get`] and [`Properties::set`].
    pub id: PropertyId,
    /// The name of the group the property is shown in.
    pub group: PropertyText,
    /// The name shown in the first column.
    pub name: PropertyText,
    /// The type of the property.
    pub kind: PropertyKind,
    /// If `true`, the value is shown but can not be changed from the grid.
    pub readonly: bool,
    /// If `true`, the property can have no value (`None`). The grid shows a toggle on the right
    /// side of the value, and Delete clears the value.
    pub optional: bool,
}

impl PropertyDescriptor {
    /// Creates a descriptor for a property that always has a value.
    ///
    /// `group` and `name` are cut to 22 bytes (see [`PropertyText`]). Use
    /// [`optional`](Self::optional) for a property that can be `None`.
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

    /// Marks the property as optional: its value can be `None`. The object returns the value
    /// with the `optional_*` methods of [`PropertyValueBuilder`].
    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// The value of a property, as it is passed between an object and a [`struct@super::PropertyGrid`].
///
/// [`Properties::get`] creates it with a [`PropertyValueBuilder`], and [`Properties::set`]
/// receives it and reads it with [`as_ref`](Self::as_ref).
pub struct PropertyValue<'a> {
    pub(super) arena: &'a StringArena,
    pub(super) value: StoredValue,
}

/// An object whose properties can be shown and edited in a [`struct@super::PropertyGrid`].
///
/// Usually implemented with `#[derive(Properties)]`. A manual implementation returns the same
/// `static` descriptors every time: the grid compares the slice (by address) to know whether
/// an object is the one it shows.
///
/// # Example
/// ```rust
/// use appcui::prelude::*;
/// use appcui::ui::propertygrid::*;
///
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// const NAME: PropertyId = PropertyId::new(0);
/// const AGE: PropertyId = PropertyId::new(1);
///
/// static DESCRIPTORS: [PropertyDescriptor; 2] = [
///     PropertyDescriptor::new(NAME, "General", "Name", PropertyKind::String, false),
///     PropertyDescriptor::new(
///         AGE,
///         "General",
///         "Age",
///         PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: 150 },
///         false,
///     ),
/// ];
///
/// impl Properties for Person {
///     fn descriptors(&self) -> &'static [PropertyDescriptor] {
///         &DESCRIPTORS
///     }
///     fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>> {
///         match id {
///             NAME => Some(builder.string(&self.name)),
///             AGE => Some(builder.unsigned(self.age)),
///             _ => None,
///         }
///     }
///     fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String> {
///         match (id, value.as_ref()) {
///             (NAME, ValueRef::String(text)) if text.is_empty() => Err(String::from("The name can not be empty")),
///             (NAME, ValueRef::String(text)) => {
///                 self.name = String::from(text);
///                 Ok(())
///             }
///             (AGE, ValueRef::Unsigned(age)) => {
///                 self.age = age as u32;
///                 Ok(())
///             }
///             _ => Err(String::from("Unknown property")),
///         }
///     }
/// }
/// ```
pub trait Properties {
    /// The descriptors of all the properties of the object. The slice must be `'static` and
    /// the same for every call.
    fn descriptors(&self) -> &'static [PropertyDescriptor];

    /// Returns the current value of the property `id`, built with `builder`.
    ///
    /// The value must match the kind of the property. Returning `None` (or a `None` value for a
    /// property that is not optional) shows the default value of the kind.
    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>>;
    /// Stores a new value for the property `id`. It is called by
    /// [`PropertyGrid::apply_change`](super::PropertyGrid::apply_change).
    ///
    /// The value has the kind of the property, or is `ValueRef::None` for an optional property.
    /// Return an error to reject it: the message is shown to the user.
    fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String>;
}
