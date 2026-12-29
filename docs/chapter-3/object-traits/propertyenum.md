# PropertyEnum and PropertyFlags

A [PropertyGrid](../stock-controls/propertygrid.md) shows enumerations and sets of flags as lists of names. These two traits tell the property grid which names a Rust type has, and how to convert a value to and from a position in that list. They are needed for the properties declared with `type: enum` and `type: flags` in `#[derive(Properties)]` (see [Properties](properties.md)).

## PropertyEnum

`PropertyEnum` is implemented by an enum whose value is one of a list of names:

```rs
pub trait PropertyEnum: Copy {
    const NAMES: &'static [&'static str];
    fn to_index(&self) -> u32;
    fn from_index(index: u32) -> Option<Self>;
}
```

These methods have the following purpose:

* `NAMES` - the names shown in the property grid, one for each variant. The position of a name in this list is the index of the variant.
* `to_index()` - returns the index of the variant in `NAMES`.
* `from_index(index)` - returns the variant with the specified index, or `None` if the index is not a valid position in `NAMES`.

The easiest way to implement it is the `PropertyEnum` derive macro. It works for enums whose variants have no fields. The variants are numbered in the order they are declared, and each one is shown with its own name, unless a different name is given with `#[Property(name: "...")]`:

```rs
#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq)]
enum Border {
    None,
    Single,
    Double,
    #[Property(name: "Thick line")]
    Thick,
    #[Property(name: "Rounded corners")]
    Rounded,
}

#[derive(Properties)]
struct Frame {
    #[Property(type: enum)]
    border: Border,
    #[Property(name: "Shadow border", type: enum)]
    shadow: Option<Border>,
}
```

For the `Border` enum above, `NAMES` is `["None", "Single", "Double", "Thick line", "Rounded corners"]`.

<img src="../stock-controls/img/propertygrid_enum.png" width=500/>

## PropertyFlags

`PropertyFlags` is implemented by a type that holds any combination of a list of flags:

```rs
pub trait PropertyFlags: Copy {
    const NAMES: &'static [&'static str];
    fn to_u64(&self) -> u64;
    fn from_u64(value: u64) -> Option<Self>;
}
```

These methods have the following purpose:

* `NAMES` - the names of the flags, as they are shown in the property grid.
* `to_u64()` - returns the flags that are set, as a `u64` where bit `i` means the flag with the name `NAMES[i]`.
* `from_u64(value)` - returns the flags for the bits in `value`, or `None` if `value` has a bit that does not match a name.

The bits are **positions** in `NAMES`, not the values the flags have in the type: a type whose flags have the values `1`, `4` and `8` uses the bits `0`, `1` and `2`.

The [EnumBitFlags](https://crates.io/crates/EnumBitFlags) crate (version 1.1 or newer) implements this trait when `property_flags = true` is added to its attribute:

```rs
use EnumBitFlags::EnumBitFlags;

#[EnumBitFlags(bits = 8, property_flags = true)]
enum TextStyle {
    Bold = 1,
    Italic = 4,
    Underline = 8,
}

#[derive(Properties)]
struct Label {
    #[Property(type: flags)]
    style: TextStyle,
}
```

For this example `TextStyle::NAMES` is `["Bold", "Italic", "Underline"]`, and `(TextStyle::Bold | TextStyle::Underline).to_u64()` is `0b101`. The crate that uses `property_flags = true` must depend on `EnumBitFlags` directly (AppCUI does not re-export it).

The trait can also be implemented by hand, for example for a type that stores its flags in a `u8`:

```rs
#[derive(Copy, Clone)]
struct Permissions(u8);

impl propertygrid::PropertyFlags for Permissions {
    const NAMES: &'static [&'static str] = &["Read", "Write", "Execute"];

    fn to_u64(&self) -> u64 {
        self.0 as u64
    }

    fn from_u64(value: u64) -> Option<Self> {
        if value < 8 { Some(Permissions(value as u8)) } else { None }
    }
}
```

<img src="../stock-controls/img/propertygrid_flags.png" width=500/>
