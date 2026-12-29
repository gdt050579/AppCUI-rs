# Properties

The `Properties` trait describes an object whose properties can be shown and edited in a [PropertyGrid](../stock-controls/propertygrid.md). In most cases it is implemented with `#[derive(Properties)]`, but it can also be implemented by hand.

## The derive macro

`#[derive(Properties)]` turns every field that has a `#[Property(...)]` attribute into a property. Fields without the attribute are not shown.

```rs
#[derive(Properties)]
struct Shape {
    #[Property(group: "General")]
    name: String,
    #[Property(group: "Layout", min: 1, max: 100)]
    width: u32,
    #[Property(group: "Layout", min: 1, max: 100)]
    height: u32,
    #[Property(name: "Fill color", group: "Look")]
    fill: Option<Color>,
    #[Property(group: "Look", type: enum)]
    border: BorderType,
    // not a property (no attribute)
    id: u64,
}
```

The `#[Property(...)]` attribute accepts the following parameters (all of them are optional for a field):

| Parameter  | Purpose                                                                                                                                                                       |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`     | The name shown in the property grid. By default the field name is used, with `_` replaced by spaces and the first letter in upper case (`start_key` becomes `Start key`)      |
| `group`    | The group the property is shown in. By default `General`                                                                                                                       |
| `type`     | The type of the property (see below). It can be left out for most field types, as it is worked out from the type of the field                                                  |
| `readonly` | The value is shown but can not be changed from the property grid                                                                                                               |
| `format`   | How a number is displayed (see below)                                                                                                                                          |
| `min`      | The smallest value accepted for a number. By default the smallest value of the field type                                                                                      |
| `max`      | The largest value accepted for a number. By default the largest value of the field type                                                                                        |
| `get`      | A method `fn(&self) -> T` that returns the value, used in place of the field                                                                                                   |
| `set`      | A method `fn(&mut self, value: T)` that stores the value, used in place of the field (for text properties `value` is a `&str`). It can return `()` or `Result<(), String>` (an error is shown to the user) |

### Types

The `type` parameter can have one of the following values. For the types in the second column it does not have to be written, since it is worked out from the type of the field:

| `type`      | Field type that does not need `type`                       | Shown and edited as                                                     |
| ----------- | ---------------------------------------------------------- | ----------------------------------------------------------------------- |
| `bool`      | `bool`                                                     | A check mark, toggled with Space, Enter or a click                      |
| `integer`   | `i8`, `i16`, `i32`, `i64`, `isize`                         | A number (decimal, `0x`, `0b` or `0o`), limited by `min` / `max`         |
| `unsigned`  | `u8`, `u16`, `u32`, `u64`, `usize`                         | A number without a sign, limited by `min` / `max`                        |
| `float`     | `f32`, `f64`                                               | A real number, limited by `min` / `max`                                  |
| `string`    | `String`                                                   | A line of text                                                          |
| `password`  | -                                                          | A secret text (shown as `*`). Use it on a `String` field                 |
| `custom`    | -                                                          | A text edited in a larger panel (see below)                             |
| `char`      | `char`                                                     | A character and its code                                                |
| `color`     | `Color`                                                    | A color picked from a palette                                           |
| `key`       | `Key`                                                      | A key combination                                                       |
| `size`      | `Size`                                                     | `width x height`                                                        |
| `point`     | `Point`                                                    | `(x, y)`                                                                |
| `rect`      | `Rect`                                                     | `(x, y) : width x height`, edited in a panel with four fields           |
| `rating(n)` | -                                                          | A score from 0 to `n` stars (`n` is between 1 and 10). Use it on a `u8` field |
| `enum`      | -                                                          | A list of names. The field type must implement [PropertyEnum](propertyenum.md) |
| `flags`     | -                                                          | A set of check boxes. The field type must implement [PropertyFlags](propertyenum.md#propertyflags) |

A field of type `Option<T>` is an **optional** property: it can be `None`. The property grid shows a toggle on the right side of the value, and `Delete` sets it to `None`. The type of the property is worked out from `T`:

```rs
#[derive(Properties)]
struct Text {
    #[Property]
    fore: Option<Color>,       // a color or None
    #[Property(type: enum)]
    align: Option<Alignment>,  // an enum value or None
}
```

### Number formats

The `format` parameter sets how a number is displayed. It takes a list of `key: value` pairs:

| Key         | Purpose                                                                 | Example                      |
| ----------- | ----------------------------------------------------------------------- | ---------------------------- |
| `base`      | The base: 2, 8, 10 (default) or 16                                      | `format(base: 16)`           |
| `group`     | Groups the digits from the right, in blocks of 3 or 4                   | `format(group: 3)`           |
| `separator` | The character placed between groups of digits (default `,`)             | `format(group: 4, separator: '_')` |
| `fill`      | Pads the number on the left to this many characters                     | `format(fill: 8)`            |
| `fill_char` | The character used for padding (default a space)                        | `format(fill: 8, fill_char: '0')` |
| `digits`    | The minimum number of digits (padded with `0` on the left)              | `format(base: 16, digits: 4)` |
| `decimals`  | The number of decimals, at most 8 (for `float`)                         | `format(decimals: 2)`        |
| `prefix`    | A text shown before the number                                          | `format(base: 16, prefix: "0x")` |
| `suffix`    | A text shown after the number                                           | `format(suffix: " px")`      |

```rs
#[derive(Properties)]
struct Device {
    #[Property(format(base: 16, digits: 8, prefix: "0x"))]
    address: u32,
    #[Property(format(decimals: 1, suffix: " °C"), min: -40.0, max: 125.0)]
    temperature: f32,
    #[Property(format(group: 3), min: 1, max: 1_000_000)]
    buffer_size: u32,
}
```

The format only changes how the value looks. When the value is edited, it is shown as a plain number.

### Getters and setters

`get` and `set` name methods of the structure that are used in place of the field. They are useful when a value has to be checked or converted:

```rs
#[derive(Properties)]
struct Account {
    #[Property(set: set_email)]
    email: String,
}

impl Account {
    fn set_email(&mut self, value: &str) -> Result<(), String> {
        if !value.contains('@') {
            return Err(String::from("An email address must contain '@'"));
        }
        self.email = String::from(value);
        Ok(())
    }
}
```

If `set` returns an error, the property grid shows it to the user and the field is not changed.

### Computed properties

A property that is not stored in a field is declared with a `#[Property(...)]` attribute on the structure itself. For such a property `name`, `type` and `get` are required. Without `set`, the property is read-only:

```rs
#[derive(Properties)]
#[Property(name: "Area", group: "Layout", type: unsigned, get: area)]
struct Shape {
    #[Property(group: "Layout", min: 1, max: 100)]
    width: u32,
    #[Property(group: "Layout", min: 1, max: 100)]
    height: u32,
}

impl Shape {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}
```

After every change, the property grid reads all the values again, so `Area` is updated as soon as `width` or `height` changes.

On the structure, `enum` and `flags` take the type as an argument: `type: enum(BorderType)`.

### Custom properties

A `custom` property is shown and edited as text, but stored in any type. The text is edited in a panel of 7 rows (with word wrapping). For a field that is not a `String`, `get` converts the value to a `String` and `set` (that receives a `&str`) parses the text and returns an error if it is not valid:

```rs
#[derive(Properties)]
struct Path {
    #[Property(type: custom, get: points_text, set: set_points)]
    points: Vec<Point>,
}

impl Path {
    fn points_text(&self) -> String {
        self.points.iter().map(|p| format!("{},{}", p.x, p.y)).collect::<Vec<_>>().join(" ")
    }
    fn set_points(&mut self, text: &str) -> Result<(), String> {
        let mut points = Vec::new();
        for item in text.split_whitespace() {
            let (x, y) = item.split_once(',').ok_or_else(|| format!("'{}' is not x,y", item))?;
            let x = x.parse().map_err(|_| format!("'{}' is not a number", x))?;
            let y = y.parse().map_err(|_| format!("'{}' is not a number", y))?;
            points.push(Point::new(x, y));
        }
        self.points = points;
        Ok(())
    }
}
```

<img src="../stock-controls/img/propertygrid_custom.png" width=500/>

### Property ids

For every property, the derive macro adds a constant with its `PropertyId` to the structure. The name of the constant is the name of the field in upper case (`start_key` becomes `START_KEY`). For a computed property, it is made from its name (`Area` becomes `AREA`). These ids are used with `PropertyGrid::update_property(...)` and in the property grid events:

```rs
impl PropertyGridEvents for MyWin {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut self.shape, |g, s| g.apply_change(id, s));
        if id == Shape::WIDTH {
            // the width was changed
        }
        EventProcessStatus::Processed
    }
}
```

## Implementing the trait by hand

The trait has three methods:

```rs
pub trait Properties {
    fn descriptors(&self) -> &'static [PropertyDescriptor];
    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>>;
    fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String>;
}
```

These methods have the following purpose:

* `descriptors()` - returns the description of every property: its id, name, group, type, and whether it is read-only or optional. The result has to be a `'static` slice (usually a `static` array), the same one for every call: the property grid uses it to know whether an object is the one it shows.
* `get(id, builder)` - returns the current value of a property, created with `builder` (a `PropertyValueBuilder`). The value has to match the type of the property. Returning `None` shows the default value of the type.
* `set(id, value)` - stores a new value. `value.as_ref()` returns a `ValueRef` that can be matched. Returning an error rejects the value: the message is shown to the user.

A property is described by a `PropertyDescriptor`:

```rs
pub struct PropertyDescriptor {
    pub id: PropertyId,
    pub group: PropertyText,
    pub name: PropertyText,
    pub kind: PropertyKind,
    pub readonly: bool,
    pub optional: bool,
}
```

It is created with `PropertyDescriptor::new(id, group, name, kind, readonly)`, and `.optional()` marks a property that can be `None`. Both are `const` functions, so descriptors can be stored in a `static` array. The name and the group are stored in a `PropertyText` (at most 22 bytes; longer text is cut).

The type of a property is a `PropertyKind`:

| `PropertyKind`                        | `PropertyValueBuilder` method | `ValueRef` variant      |
| ------------------------------------- | ----------------------------- | ----------------------- |
| `Bool`                                | `bool(...)`                   | `ValueRef::Bool`        |
| `Integer { format, min, max }`        | `integer(...)`                | `ValueRef::Integer`     |
| `Unsigned { format, min, max }`       | `unsigned(...)`               | `ValueRef::Unsigned`    |
| `Float { format, min, max }`          | `float(...)`                  | `ValueRef::Float`       |
| `String`, `Password`, `Custom`        | `string(...)`                 | `ValueRef::String`      |
| `Char`                                | `char(...)`                   | `ValueRef::Char`        |
| `Color`                               | `color(...)`                  | `ValueRef::Color`       |
| `Key`                                 | `key(...)`                    | `ValueRef::Key`         |
| `Size`                                | `size(...)`                   | `ValueRef::Size`        |
| `Point`                               | `point(...)`                  | `ValueRef::Point`       |
| `Rectangle`                           | `rectangle(...)`              | `ValueRef::Rectangle`   |
| `Enum(names)`                         | `enum_index(...)`             | `ValueRef::Enum`        |
| `Flags(names)`                        | `flags(...)`                  | `ValueRef::Flags`       |
| `Rating(max)`                         | `rating(...)`                 | `ValueRef::Rating`      |

For an optional property the builder has an `optional_...` version of every method (`optional_color(Option<Color>)`, `optional_integer(...)`, and so on), and `set` receives `ValueRef::None` when the user clears the value. `integer(...)`, `unsigned(...)` and `float(...)` accept any number type. For an enumeration the value is the index of the name in the list, and for flags bit `i` means the name at index `i`.

**Example**

```rs
use appcui::prelude::*;
use appcui::ui::propertygrid::*;

struct Person {
    name: String,
    age: u32,
    color: Option<Color>,
}

const NAME: PropertyId = PropertyId::new(0);
const AGE: PropertyId = PropertyId::new(1);
const COLOR: PropertyId = PropertyId::new(2);

static DESCRIPTORS: [PropertyDescriptor; 3] = [
    PropertyDescriptor::new(NAME, "General", "Name", PropertyKind::String, false),
    PropertyDescriptor::new(
        AGE,
        "General",
        "Age",
        PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: 150 },
        false,
    ),
    PropertyDescriptor::new(COLOR, "Look", "Color", PropertyKind::Color, false).optional(),
];

impl Properties for Person {
    fn descriptors(&self) -> &'static [PropertyDescriptor] {
        &DESCRIPTORS
    }

    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>> {
        match id {
            NAME => Some(builder.string(&self.name)),
            AGE => Some(builder.unsigned(self.age)),
            COLOR => Some(builder.optional_color(self.color)),
            _ => None,
        }
    }

    fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String> {
        match (id, value.as_ref()) {
            (NAME, ValueRef::String(text)) if text.is_empty() => Err(String::from("The name can not be empty")),
            (NAME, ValueRef::String(text)) => {
                self.name = String::from(text);
                Ok(())
            }
            (AGE, ValueRef::Unsigned(age)) => {
                self.age = age as u32;
                Ok(())
            }
            (COLOR, ValueRef::Color(color)) => {
                self.color = Some(color);
                Ok(())
            }
            (COLOR, ValueRef::None) => {
                self.color = None;
                Ok(())
            }
            _ => Err(String::from("Unknown property")),
        }
    }
}
```
