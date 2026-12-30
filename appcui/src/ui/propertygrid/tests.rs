#[allow(unused_imports)]
use crate::prelude::*;

use super::editors::{ColorEditor, EditorContext, PropertyEditor};
use super::{StringArena, PropertyDescriptor, PropertyFlags, PropertyId, PropertyKind, PropertyValue, PropertyValueBuilder, StoredValue, ValueRef};
use super::Flags as GridFlags;

#[test]
fn check_parse_unsigned_decimal() {
    assert_eq!(StoredValue::parse_unsigned("0"), Some(0));
    assert_eq!(StoredValue::parse_unsigned("255"), Some(255));
    assert_eq!(StoredValue::parse_unsigned("  42  "), Some(42));
    assert_eq!(StoredValue::parse_unsigned("1_000_000"), Some(1_000_000));
    assert_eq!(StoredValue::parse_unsigned("18446744073709551615"), Some(u64::MAX));
}

#[test]
fn check_parse_unsigned_prefixes() {
    assert_eq!(StoredValue::parse_unsigned("0xFF"), Some(255));
    assert_eq!(StoredValue::parse_unsigned("0Xff_ff"), Some(0xFFFF));
    assert_eq!(StoredValue::parse_unsigned("0b1100"), Some(12));
    assert_eq!(StoredValue::parse_unsigned("0B1_0000"), Some(16));
    assert_eq!(StoredValue::parse_unsigned("0o17"), Some(15));
    assert_eq!(StoredValue::parse_unsigned("0O777"), Some(511));
    assert_eq!(StoredValue::parse_unsigned("0xFFFFFFFFFFFFFFFF"), Some(u64::MAX));
}

#[test]
fn check_parse_unsigned_invalid() {
    assert_eq!(StoredValue::parse_unsigned(""), None);
    assert_eq!(StoredValue::parse_unsigned("   "), None);
    assert_eq!(StoredValue::parse_unsigned("_"), None);
    assert_eq!(StoredValue::parse_unsigned("-1"), None);
    assert_eq!(StoredValue::parse_unsigned("12a"), None);
    assert_eq!(StoredValue::parse_unsigned("1 2"), None);
    assert_eq!(StoredValue::parse_unsigned("0x"), None);
    assert_eq!(StoredValue::parse_unsigned("0xFG"), None);
    assert_eq!(StoredValue::parse_unsigned("0b102"), None);
    assert_eq!(StoredValue::parse_unsigned("0o8"), None);
    assert_eq!(StoredValue::parse_unsigned("18446744073709551616"), None);
    assert_eq!(StoredValue::parse_unsigned("0x10000000000000000"), None);
}

#[test]
fn check_parse_integer_valid() {
    assert_eq!(StoredValue::parse_integer("0"), Some(0));
    assert_eq!(StoredValue::parse_integer("42"), Some(42));
    assert_eq!(StoredValue::parse_integer("-42"), Some(-42));
    assert_eq!(StoredValue::parse_integer(" -7 "), Some(-7));
    assert_eq!(StoredValue::parse_integer("1_2"), Some(12));
    assert_eq!(StoredValue::parse_integer("-1_000"), Some(-1000));
    assert_eq!(StoredValue::parse_integer("0x10"), Some(16));
    assert_eq!(StoredValue::parse_integer("-0x10"), Some(-16));
    assert_eq!(StoredValue::parse_integer("-0b101"), Some(-5));
    assert_eq!(StoredValue::parse_integer("9223372036854775807"), Some(i64::MAX));
    assert_eq!(StoredValue::parse_integer("-9223372036854775808"), Some(i64::MIN));
}

#[test]
fn check_parse_integer_invalid() {
    assert_eq!(StoredValue::parse_integer(""), None);
    assert_eq!(StoredValue::parse_integer("-"), None);
    assert_eq!(StoredValue::parse_integer("--1"), None);
    assert_eq!(StoredValue::parse_integer("+1"), None);
    assert_eq!(StoredValue::parse_integer("1-"), None);
    assert_eq!(StoredValue::parse_integer("12a"), None);
    assert_eq!(StoredValue::parse_integer("9223372036854775808"), None);
    assert_eq!(StoredValue::parse_integer("-9223372036854775809"), None);
}

#[test]
fn check_parse_float_valid() {
    assert_eq!(StoredValue::parse_float("0"), Some(0.0));
    assert_eq!(StoredValue::parse_float("3.5"), Some(3.5));
    assert_eq!(StoredValue::parse_float("-0.25"), Some(-0.25));
    assert_eq!(StoredValue::parse_float("+2"), Some(2.0));
    assert_eq!(StoredValue::parse_float("2.5e1"), Some(25.0));
    assert_eq!(StoredValue::parse_float("1E-2"), Some(0.01));
    assert_eq!(StoredValue::parse_float(" 1_000.5 "), Some(1000.5));
    assert_eq!(StoredValue::parse_float(".5"), Some(0.5));
    assert_eq!(StoredValue::parse_float("5."), Some(5.0));
}

#[test]
fn check_parse_float_invalid() {
    assert_eq!(StoredValue::parse_float(""), None);
    assert_eq!(StoredValue::parse_float("_"), None);
    assert_eq!(StoredValue::parse_float("."), None);
    assert_eq!(StoredValue::parse_float("1e"), None);
    assert_eq!(StoredValue::parse_float("1.2.3"), None);
    assert_eq!(StoredValue::parse_float("abc"), None);
    assert_eq!(StoredValue::parse_float("1é"), None);
    assert_eq!(StoredValue::parse_float(&"1".repeat(300)), None);
}

#[test]
fn check_parse_float_buffer_limit() {
    let digits = "1".repeat(256);
    assert!(StoredValue::parse_float(&digits).is_some());
    let digits = "1".repeat(257);
    assert_eq!(StoredValue::parse_float(&digits), None);
    let with_underscores = "1_".repeat(256);
    assert!(StoredValue::parse_float(&with_underscores).is_some());
}

#[test]
fn check_parse_size_valid() {
    assert_eq!(StoredValue::parse_size("40 x 20"), Some(Size::new(40, 20)));
    assert_eq!(StoredValue::parse_size("40x20"), Some(Size::new(40, 20)));
    assert_eq!(StoredValue::parse_size("40X20"), Some(Size::new(40, 20)));
    assert_eq!(StoredValue::parse_size("40,20"), Some(Size::new(40, 20)));
    assert_eq!(StoredValue::parse_size(" 40 , 20 "), Some(Size::new(40, 20)));
    assert_eq!(StoredValue::parse_size("1_920x1_080"), Some(Size::new(1920, 1080)));
    assert_eq!(StoredValue::parse_size("0x0"), Some(Size::new(0, 0)));
    assert_eq!(StoredValue::parse_size("4294967295x1"), Some(Size::new(u32::MAX, 1)));
}

#[test]
fn check_parse_size_invalid() {
    assert_eq!(StoredValue::parse_size(""), None);
    assert_eq!(StoredValue::parse_size("40"), None);
    assert_eq!(StoredValue::parse_size("40x"), None);
    assert_eq!(StoredValue::parse_size("x20"), None);
    assert_eq!(StoredValue::parse_size("40 20"), None);
    assert_eq!(StoredValue::parse_size("1x2x3"), None);
    assert_eq!(StoredValue::parse_size("-1x2"), None);
    assert_eq!(StoredValue::parse_size("4294967296x1"), None);
    assert_eq!(StoredValue::parse_size("1x4294967296"), None);
}

#[test]
fn check_parse_point_valid() {
    assert_eq!(StoredValue::parse_point("3, 5"), Some(Point::new(3, 5)));
    assert_eq!(StoredValue::parse_point("-3,5"), Some(Point::new(-3, 5)));
    assert_eq!(StoredValue::parse_point(" -10 , -20 "), Some(Point::new(-10, -20)));
    assert_eq!(StoredValue::parse_point("1_000,0"), Some(Point::new(1000, 0)));
    assert_eq!(StoredValue::parse_point("0,0"), Some(Point::new(0, 0)));
    assert_eq!(StoredValue::parse_point("2147483647,-2147483648"), Some(Point::new(i32::MAX, i32::MIN)));
    assert_eq!(StoredValue::parse_point("(3, 5)"), Some(Point::new(3, 5)));
    assert_eq!(StoredValue::parse_point(" ( -1 , 2 ) "), Some(Point::new(-1, 2)));
}

#[test]
fn check_parse_point_invalid() {
    assert_eq!(StoredValue::parse_point(""), None);
    assert_eq!(StoredValue::parse_point("3"), None);
    assert_eq!(StoredValue::parse_point("3,"), None);
    assert_eq!(StoredValue::parse_point(",5"), None);
    assert_eq!(StoredValue::parse_point("3 5"), None);
    assert_eq!(StoredValue::parse_point("3x5"), None);
    assert_eq!(StoredValue::parse_point("1,2,3"), None);
    assert_eq!(StoredValue::parse_point("--1,2"), None);
    assert_eq!(StoredValue::parse_point("2147483648,0"), None);
    assert_eq!(StoredValue::parse_point("0,-2147483649"), None);
    assert_eq!(StoredValue::parse_point("(3, 5"), None);
    assert_eq!(StoredValue::parse_point("3, 5)"), None);
    assert_eq!(StoredValue::parse_point("((3, 5))"), None);
}

#[test]
fn check_parse_dispatch() {
    assert_eq!(StoredValue::Unsigned(0).parse("0xFF"), Ok(StoredValue::Unsigned(255)));
    assert_eq!(StoredValue::Integer(0).parse("-5"), Ok(StoredValue::Integer(-5)));
    assert_eq!(StoredValue::Float(0.0).parse("1.5"), Ok(StoredValue::Float(1.5)));
    assert_eq!(StoredValue::Size(Size::default()).parse("4x3"), Ok(StoredValue::Size(Size::new(4, 3))));
    assert_eq!(
        StoredValue::Point(Point::default()).parse("-1,2"),
        Ok(StoredValue::Point(Point::new(-1, 2)))
    );
    assert_eq!(StoredValue::Char(' ').parse("Q"), Ok(StoredValue::Char('Q')));
    assert_eq!(StoredValue::Bool(true).parse("anything"), Ok(StoredValue::Bool(true)));
}

#[test]
fn check_parse_dispatch_errors() {
    assert!(StoredValue::Unsigned(0).parse("-1").is_err());
    assert!(StoredValue::Integer(0).parse("1.5").is_err());
    assert!(StoredValue::Float(0.0).parse("1e").is_err());
    assert!(StoredValue::Size(Size::default()).parse("4").is_err());
    assert!(StoredValue::Point(Point::default()).parse("4").is_err());
    assert!(StoredValue::Char(' ').parse("").is_err());
    assert!(StoredValue::Char(' ').parse("ab").is_err());
}

static PLAIN: PropertyDescriptor = PropertyDescriptor::new(PropertyId::new(0), "G", "Plain", PropertyKind::Integer { format: FormatNumber::new(10), min: i64::MIN, max: i64::MAX }, false);
static OPTIONAL: PropertyDescriptor = PropertyDescriptor::new(PropertyId::new(1), "G", "Optional", PropertyKind::Integer { format: FormatNumber::new(10), min: i64::MIN, max: i64::MAX }, false).optional();

fn built(descriptor: &'static PropertyDescriptor, f: impl FnOnce(PropertyValueBuilder<'_>) -> PropertyValue<'_>) -> StoredValue {
    let mut arena = StringArena::default();
    f(PropertyValueBuilder::new(&mut arena, descriptor)).value
}

#[test]
fn check_builder_numbers_accept_any_width() {
    assert_eq!(built(&PLAIN, |b| b.unsigned(200u8)), StoredValue::Unsigned(200));
    assert_eq!(built(&PLAIN, |b| b.unsigned(8u32)), StoredValue::Unsigned(8));
    assert_eq!(built(&PLAIN, |b| b.unsigned(u64::MAX)), StoredValue::Unsigned(u64::MAX));
    assert_eq!(built(&PLAIN, |b| b.unsigned(42usize)), StoredValue::Unsigned(42));
    assert_eq!(built(&PLAIN, |b| b.integer(-5i8)), StoredValue::Integer(-5));
    assert_eq!(built(&PLAIN, |b| b.integer(7u16)), StoredValue::Integer(7));
    assert_eq!(built(&PLAIN, |b| b.integer(i64::MIN)), StoredValue::Integer(i64::MIN));
    assert_eq!(built(&PLAIN, |b| b.float(1.5f32)), StoredValue::Float(1.5));
    assert_eq!(built(&PLAIN, |b| b.float(3u8)), StoredValue::Float(3.0));
}

#[test]
fn check_builder_optional_values() {
    assert_eq!(built(&OPTIONAL, |b| b.optional_unsigned(Some(9u16))), StoredValue::Unsigned(9));
    assert_eq!(built(&OPTIONAL, |b| b.optional_unsigned(None::<u32>)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_integer(Some(-3i32))), StoredValue::Integer(-3));
    assert_eq!(built(&OPTIONAL, |b| b.optional_float(None::<f64>)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_bool(Some(true))), StoredValue::Bool(true));
    assert_eq!(built(&OPTIONAL, |b| b.optional_key(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_size(Some(Size::new(4, 3)))), StoredValue::Size(Size::new(4, 3)));
    assert_eq!(built(&OPTIONAL, |b| b.optional_point(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_char(Some('Q'))), StoredValue::Char('Q'));
    assert_eq!(built(&OPTIONAL, |b| b.optional_enum_index(Some(2))), StoredValue::Enum(2));
    assert_eq!(built(&OPTIONAL, |b| b.optional_flags(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_color(Some(Color::Red))), StoredValue::Color(Color::Red));
    assert_eq!(built(&OPTIONAL, |b| b.optional_rectangle(None)), StoredValue::None);
}

#[test]
fn check_builder_optional_string() {
    let mut arena = StringArena::default();
    let value = PropertyValueBuilder::new(&mut arena, &OPTIONAL).optional_string(Some("abc")).value;
    match value {
        StoredValue::String(index) => assert_eq!(arena.string(index), "abc"),
        _ => panic!("expected a string"),
    }
    assert_eq!(built(&OPTIONAL, |b| b.optional_string(None)), StoredValue::None);
}

#[test]
#[should_panic(expected = "is not optional")]
fn check_builder_optional_on_plain_property_is_reported() {
    built(&PLAIN, |b| b.optional_key(Some(Key::default())));
}

#[test]
#[should_panic(expected = "does not fit in an u64")]
fn check_builder_negative_unsigned_is_reported() {
    built(&PLAIN, |b| b.unsigned(-4i32));
}

#[test]
#[should_panic(expected = "does not fit in an i64")]
fn check_builder_fractional_integer_is_reported() {
    built(&PLAIN, |b| b.integer(2.5f64));
}

static RATING: PropertyDescriptor = PropertyDescriptor::new(PropertyId::new(2), "G", "Rating", PropertyKind::Rating(5), false).optional();

#[test]
fn check_builder_rating() {
    assert_eq!(built(&RATING, |b| b.rating(3)), StoredValue::Rating(3));
    assert_eq!(built(&RATING, |b| b.rating(0)), StoredValue::Rating(0));
    assert_eq!(built(&RATING, |b| b.rating(5)), StoredValue::Rating(5));
    assert_eq!(built(&RATING, |b| b.optional_rating(Some(2))), StoredValue::Rating(2));
    assert_eq!(built(&RATING, |b| b.optional_rating(None)), StoredValue::None);
}

#[test]
#[should_panic(expected = "is greater than 5")]
fn check_builder_rating_over_max_is_reported() {
    built(&RATING, |b| b.rating(6));
}

#[test]
fn check_rating_max_is_clamped() {
    assert_eq!(PropertyKind::Rating(0).rating_max(), 1);
    assert_eq!(PropertyKind::Rating(7).rating_max(), 7);
    assert_eq!(PropertyKind::Rating(20).rating_max(), 10);
}

#[test]
fn check_rating_format() {
    let arena = StringArena::default();
    let mut text = String::new();
    StoredValue::Rating(2).format(PropertyKind::Rating(5), &arena, &mut text);
    assert_eq!(text, "★ ★ ☆ ☆ ☆");
    StoredValue::Rating(0).format(PropertyKind::Rating(3), &arena, &mut text);
    assert_eq!(text, "☆ ☆ ☆");
}

struct MacroObject {
    name: String,
    count: u32,
    visible: bool,
}

static MACRO_DESCRIPTORS: [PropertyDescriptor; 3] = [
    PropertyDescriptor::new(PropertyId::new(0), "General", "Name", PropertyKind::String, false),
    PropertyDescriptor::new(PropertyId::new(1), "General", "Count", PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: u64::MAX }, false),
    PropertyDescriptor::new(PropertyId::new(2), "Look", "Visible", PropertyKind::Bool, false),
];

impl super::Properties for MacroObject {
    fn descriptors(&self) -> &'static [PropertyDescriptor] {
        &MACRO_DESCRIPTORS
    }

    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>> {
        match id.index() {
            0 => Some(builder.string(&self.name)),
            1 => Some(builder.unsigned(self.count)),
            2 => Some(builder.bool(self.visible)),
            _ => None,
        }
    }

    fn set(&mut self, _id: PropertyId, _value: PropertyValue<'_>) -> Result<(), String> {
        Ok(())
    }
}

fn macro_window(grid: PropertyGrid) -> Window {
    let mut w = window!("Title,a:c,w:40,h:12");
    let object = MacroObject {
        name: String::from("abc"),
        count: 7,
        visible: true,
    };
    let mut grid = grid;
    grid.set_object(&object);
    w.add(grid);
    w
}

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x35AEE91064527FA3)
    ";
    App::new()
        .size(Size::new(60, 20))
        .debug_script(script)
        .window(|| macro_window(PropertyGrid::new(layout!("d:f"), propertygrid::Flags::ScrollBars | propertygrid::Flags::SearchBar)))
        .run()
        .unwrap();
}

#[test]
fn check_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x35AEE91064527FA3)
    ";
    App::new()
        .size(Size::new(60, 20))
        .debug_script(script)
        .window(|| macro_window(propertygrid!("d:f, flags: ScrollBars+SearchBar")))
        .run()
        .unwrap();
}

#[test]
fn check_procmacro_layout_and_default_flags() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xEF1CC180966FF2F)
    ";
    App::new()
        .size(Size::new(60, 20))
        .debug_script(script)
        .window(|| macro_window(propertygrid!("x:1,y:1,w:30,h:6")))
        .run()
        .unwrap();
}

#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq, Debug)]
enum DerivedBorder {
    None,
    #[Property(name: "Single line")]
    Single,
    #[Property(name = "Double line")]
    Double,
    Thick,
}

#[test]
fn check_derive_property_enum_names() {
    assert_eq!(<DerivedBorder as super::PropertyEnum>::NAMES, &["None", "Single line", "Double line", "Thick"]);
}

#[test]
fn check_derive_property_enum_to_index() {
    use super::PropertyEnum;
    assert_eq!(DerivedBorder::None.to_index(), 0);
    assert_eq!(DerivedBorder::Single.to_index(), 1);
    assert_eq!(DerivedBorder::Double.to_index(), 2);
    assert_eq!(DerivedBorder::Thick.to_index(), 3);
}

#[test]
fn check_derive_property_enum_from_index() {
    use super::PropertyEnum;
    assert_eq!(DerivedBorder::from_index(0), Some(DerivedBorder::None));
    assert_eq!(DerivedBorder::from_index(1), Some(DerivedBorder::Single));
    assert_eq!(DerivedBorder::from_index(3), Some(DerivedBorder::Thick));
    assert_eq!(DerivedBorder::from_index(4), None);
    assert_eq!(DerivedBorder::from_index(u32::MAX), None);
}

#[test]
fn check_derive_property_enum_in_descriptor() {
    static D: PropertyDescriptor = PropertyDescriptor::new(PropertyId::new(0), "G", "Border", PropertyKind::Enum(<DerivedBorder as super::PropertyEnum>::NAMES), false);
    let arena = StringArena::default();
    let mut text = String::new();
    StoredValue::Enum(1).format(D.kind, &arena, &mut text);
    assert_eq!(text, "Single line");
}

#[test]
fn check_range_full_range_accepts_everything() {
    let format = FormatNumber::new(10);
    assert!(StoredValue::Integer(i64::MIN).check_range(PropertyKind::Integer { format, min: i64::MIN, max: i64::MAX }, "X").is_ok());
    assert!(StoredValue::Integer(i64::MAX).check_range(PropertyKind::Integer { format, min: i64::MIN, max: i64::MAX }, "X").is_ok());
    assert!(StoredValue::Unsigned(u64::MAX).check_range(PropertyKind::Unsigned { format, min: 0, max: u64::MAX }, "X").is_ok());
    assert!(StoredValue::Float(f64::INFINITY).check_range(PropertyKind::Float { format, min: f64::NEG_INFINITY, max: f64::INFINITY }, "X").is_ok());
    assert!(StoredValue::Float(-1e300).check_range(PropertyKind::Float { format, min: f64::NEG_INFINITY, max: f64::INFINITY }, "X").is_ok());
}

#[test]
fn check_range_limits() {
    let format = FormatNumber::new(10);
    let frames = PropertyKind::Unsigned { format, min: 1, max: 100 };
    assert!(StoredValue::Unsigned(1).check_range(frames, "Frames").is_ok());
    assert!(StoredValue::Unsigned(100).check_range(frames, "Frames").is_ok());
    assert_eq!(StoredValue::Unsigned(0).check_range(frames, "Frames"), Err(String::from("Frames must be between 1 and 100")));
    assert_eq!(StoredValue::Unsigned(101).check_range(frames, "Frames"), Err(String::from("Frames must be between 1 and 100")));
    let delta = PropertyKind::Integer { format, min: -10, max: 10 };
    assert!(StoredValue::Integer(-10).check_range(delta, "Delta").is_ok());
    assert_eq!(StoredValue::Integer(-11).check_range(delta, "Delta"), Err(String::from("Delta must be between -10 and 10")));
    let scale = PropertyKind::Float { format, min: 0.5, max: 2.0 };
    assert!(StoredValue::Float(0.5).check_range(scale, "Scale").is_ok());
    assert_eq!(StoredValue::Float(2.5).check_range(scale, "Scale"), Err(String::from("Scale must be between 0.5 and 2")));
}

#[test]
fn check_range_one_sided_messages() {
    let format = FormatNumber::new(10);
    assert_eq!(
        StoredValue::Unsigned(0).check_range(PropertyKind::Unsigned { format, min: 1, max: u64::MAX }, "Count"),
        Err(String::from("Count must be at least 1"))
    );
    assert_eq!(
        StoredValue::Integer(200).check_range(PropertyKind::Integer { format, min: i64::MIN, max: 100 }, "Offset"),
        Err(String::from("Offset must be at most 100"))
    );
    assert_eq!(
        StoredValue::Float(-1.0).check_range(PropertyKind::Float { format, min: 0.0, max: f64::INFINITY }, "Size"),
        Err(String::from("Size must be at least 0"))
    );
}

#[test]
fn check_range_rejects_nan() {
    let format = FormatNumber::new(10);
    assert_eq!(StoredValue::Float(f64::NAN).check_range(PropertyKind::Float { format, min: f64::NEG_INFINITY, max: f64::INFINITY }, "Scale"), Err(String::from("Scale must be a number")));
}

#[test]
fn check_range_ignores_other_kinds() {
    assert!(StoredValue::Bool(true).check_range(PropertyKind::Bool, "B").is_ok());
}

#[test]
fn check_default_value_is_inside_range() {
    let format = FormatNumber::new(10);
    let mut arena = StringArena::default();
    assert_eq!(StoredValue::default_for(PropertyKind::Unsigned { format, min: 5, max: 10 }, &mut arena), StoredValue::Unsigned(5));
    assert_eq!(StoredValue::default_for(PropertyKind::Integer { format, min: -10, max: -3 }, &mut arena), StoredValue::Integer(-3));
    assert_eq!(StoredValue::default_for(PropertyKind::Integer { format, min: -3, max: 3 }, &mut arena), StoredValue::Integer(0));
    assert_eq!(StoredValue::default_for(PropertyKind::Float { format, min: 1.5, max: 4.0 }, &mut arena), StoredValue::Float(1.5));
    assert_eq!(StoredValue::default_for(PropertyKind::Float { format, min: -4.0, max: -1.5 }, &mut arena), StoredValue::Float(-1.5));
    assert_eq!(StoredValue::default_for(PropertyKind::Unsigned { format, min: 0, max: u64::MAX }, &mut arena), StoredValue::Unsigned(0));
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct DerivedStyle(u8);

impl super::PropertyFlags for DerivedStyle {
    const NAMES: &'static [&'static str] = &["Bold", "Italic", "Underline"];
    fn to_u64(&self) -> u64 {
        self.0 as u64
    }
    fn from_u64(value: u64) -> Option<Self> {
        if value & 1 != 0 && value & 2 != 0 {
            return None;
        }
        Some(DerivedStyle((value & 7) as u8))
    }
}

#[derive(Properties)]
#[Property(name: "Area", group: "Layout", type: unsigned, get: area)]
#[Property(name: "Border kind", group: "Look", type: enum(DerivedBorder), get: border_kind, set: set_border_kind)]
struct Derived {
    #[Property(group: "General")]
    name: String,
    #[Property(readonly)]
    version: String,
    #[Property]
    visible: bool,
    #[Property(name: "Key for start")]
    start_key: Option<Key>,
    #[Property(group: "Layout", min: 1, max: 100)]
    frames: u32,
    #[Property(group: "Layout", min: -10)]
    offset: i8,
    #[Property(group: "Layout", format(decimals: 2), set: set_scale)]
    scale: f64,
    #[Property(group: "Layout")]
    width: u16,
    #[Property(group: "Layout")]
    height: u16,
    #[Property(group: "Look")]
    fore: Color,
    #[Property(group: "Look")]
    symbol: char,
    #[Property(group: "Look", type: enum)]
    border: DerivedBorder,
    #[Property(group: "Look", type: flags)]
    style: DerivedStyle,
    #[Property(group: "Look", type: rating(5))]
    quality: u8,
    #[Property(group: "Look", type: enum)]
    second_border: Option<DerivedBorder>,
    #[Property(group: "Layout")]
    position: Point,
    #[Property(group: "Layout")]
    size: Size,
    #[Property(group: "Layout")]
    bounds: Rect,
    #[Property(group: "General")]
    note: Option<String>,
    #[Property(group: "General", format(base: 16, prefix: "0x"))]
    mask: u32,
    #[Property(group: "General", type: password)]
    secret: String,
    #[Property(group: "General", type: password)]
    pin: Option<String>,
    cache: Vec<u8>,
}

impl Derived {
    fn new() -> Self {
        Self {
            name: String::from("abc"),
            version: String::from("1.0"),
            visible: true,
            start_key: None,
            frames: 8,
            offset: -2,
            scale: 1.5,
            width: 4,
            height: 5,
            fore: Color::Red,
            symbol: 'X',
            border: DerivedBorder::Single,
            style: DerivedStyle(1),
            quality: 3,
            second_border: None,
            position: Point::new(1, 2),
            size: Size::new(3, 4),
            bounds: Rect::with_point_and_size(Point::new(0, 0), Size::new(2, 2)),
            note: None,
            mask: 255,
            secret: String::from("hidden"),
            pin: None,
            cache: Vec::new(),
        }
    }
    fn area(&self) -> u32 {
        self.width as u32 * self.height as u32
    }
    fn set_scale(&mut self, value: f64) -> Result<(), String> {
        if value <= 0.0 {
            return Err(String::from("Scale must be greater than 0"));
        }
        self.scale = value;
        Ok(())
    }
    fn border_kind(&self) -> DerivedBorder {
        self.border
    }
    fn set_border_kind(&mut self, value: DerivedBorder) {
        self.border = value;
    }
}

fn derived_get(object: &Derived, id: PropertyId) -> StoredValue {
    let descriptor = object.descriptors().iter().find(|d| d.id == id).unwrap();
    let mut arena = StringArena::default();
    let value = object.get(id, PropertyValueBuilder::new(&mut arena, descriptor)).unwrap().value;
    match value {
        StoredValue::String(_) => {
            let mut text = String::new();
            value.format(descriptor.kind, &arena, &mut text);
            StoredValue::Char(text.chars().next().unwrap_or(' '))
        }
        other => other,
    }
}

fn derived_set(object: &mut Derived, id: PropertyId, value: StoredValue) -> Result<(), String> {
    let arena = StringArena::default();
    object.set(id, PropertyValue { arena: &arena, value })
}

fn derived_set_text(object: &mut Derived, id: PropertyId, text: &str) -> Result<(), String> {
    let mut arena = StringArena::default();
    let descriptor = object.descriptors().iter().find(|d| d.id == id).unwrap();
    let value = PropertyValueBuilder::new(&mut arena, descriptor).string(text).value;
    object.set(id, PropertyValue { arena: &arena, value })
}

use super::Properties;

#[test]
fn check_derive_properties_descriptors() {
    let object = Derived::new();
    let d = object.descriptors();
    assert_eq!(d.len(), 24);
    assert_eq!(Derived::NAME, PropertyId::new(0));
    assert_eq!(Derived::MASK, PropertyId::new(19));
    assert_eq!(Derived::SECRET, PropertyId::new(20));
    assert_eq!(Derived::PIN, PropertyId::new(21));
    assert_eq!(Derived::AREA, PropertyId::new(22));
    assert_eq!(Derived::BORDER_KIND, PropertyId::new(23));
    assert_eq!(d[0].name.as_str(), "Name");
    assert_eq!(d[0].group.as_str(), "General");
    assert_eq!(d[2].group.as_str(), "General");
    assert_eq!(d[3].name.as_str(), "Key for start");
    assert!(d[3].optional);
    assert!(!d[0].optional);
    assert!(d[1].readonly);
    assert!(d[22].readonly);
    assert!(!d[23].readonly);
    assert_eq!(d[20].kind, PropertyKind::Password);
    assert_eq!(d[21].kind, PropertyKind::Password);
    assert!(d[21].optional);
    assert_eq!(d[4].kind, PropertyKind::Unsigned { format: FormatNumber::new(10), min: 1, max: 100 });
    assert_eq!(d[5].kind, PropertyKind::Integer { format: FormatNumber::new(10), min: -10, max: i8::MAX as i64 });
    assert_eq!(d[6].kind, PropertyKind::Float { format: FormatNumber::new(10).decimals(2), min: f64::NEG_INFINITY, max: f64::INFINITY });
    assert_eq!(d[7].kind, PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: u16::MAX as u64 });
    assert_eq!(d[11].kind, PropertyKind::Enum(&["None", "Single line", "Double line", "Thick"]));
    assert_eq!(d[12].kind, PropertyKind::Flags(&["Bold", "Italic", "Underline"]));
    assert_eq!(d[13].kind, PropertyKind::Rating(5));
    assert!(d[14].optional);
    assert_eq!(d[17].kind, PropertyKind::Rectangle);
    assert_eq!(d[19].kind, PropertyKind::Unsigned { format: FormatNumber::new(16).prefix("0x"), min: 0, max: u32::MAX as u64 });
    assert_eq!(d[22].kind, PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: u64::MAX });
}

#[test]
fn check_derive_properties_get() {
    let object = Derived::new();
    assert_eq!(derived_get(&object, Derived::NAME), StoredValue::Char('a'));
    assert_eq!(derived_get(&object, Derived::VISIBLE), StoredValue::Bool(true));
    assert_eq!(derived_get(&object, Derived::START_KEY), StoredValue::None);
    assert_eq!(derived_get(&object, Derived::FRAMES), StoredValue::Unsigned(8));
    assert_eq!(derived_get(&object, Derived::OFFSET), StoredValue::Integer(-2));
    assert_eq!(derived_get(&object, Derived::SCALE), StoredValue::Float(1.5));
    assert_eq!(derived_get(&object, Derived::FORE), StoredValue::Color(Color::Red));
    assert_eq!(derived_get(&object, Derived::SYMBOL), StoredValue::Char('X'));
    assert_eq!(derived_get(&object, Derived::BORDER), StoredValue::Enum(1));
    assert_eq!(derived_get(&object, Derived::STYLE), StoredValue::Flags(1));
    assert_eq!(derived_get(&object, Derived::QUALITY), StoredValue::Rating(3));
    assert_eq!(derived_get(&object, Derived::SECOND_BORDER), StoredValue::None);
    assert_eq!(derived_get(&object, Derived::POSITION), StoredValue::Point(Point::new(1, 2)));
    assert_eq!(derived_get(&object, Derived::NOTE), StoredValue::None);
    assert_eq!(derived_get(&object, Derived::AREA), StoredValue::Unsigned(20));
    assert_eq!(derived_get(&object, Derived::BORDER_KIND), StoredValue::Enum(1));
    let mut arena = StringArena::default();
    assert!(object.get(PropertyId::new(99), PropertyValueBuilder::new(&mut arena, &object.descriptors()[0])).is_none());
}

#[test]
fn check_derive_properties_set() {
    let mut object = Derived::new();
    assert!(derived_set_text(&mut object, Derived::NAME, "xyz").is_ok());
    assert_eq!(object.name, "xyz");
    assert!(derived_set(&mut object, Derived::VISIBLE, StoredValue::Bool(false)).is_ok());
    assert!(!object.visible);
    let key = Key::new(KeyCode::F2, KeyModifier::None);
    assert!(derived_set(&mut object, Derived::START_KEY, StoredValue::Key(key)).is_ok());
    assert_eq!(object.start_key, Some(key));
    assert!(derived_set(&mut object, Derived::START_KEY, StoredValue::None).is_ok());
    assert_eq!(object.start_key, None);
    assert!(derived_set(&mut object, Derived::FRAMES, StoredValue::Unsigned(42)).is_ok());
    assert_eq!(object.frames, 42);
    assert!(derived_set(&mut object, Derived::OFFSET, StoredValue::Integer(-7)).is_ok());
    assert_eq!(object.offset, -7);
    assert!(derived_set(&mut object, Derived::SCALE, StoredValue::Float(2.5)).is_ok());
    assert_eq!(object.scale, 2.5);
    assert!(derived_set(&mut object, Derived::BORDER, StoredValue::Enum(3)).is_ok());
    assert_eq!(object.border, DerivedBorder::Thick);
    assert!(derived_set(&mut object, Derived::STYLE, StoredValue::Flags(6)).is_ok());
    assert_eq!(object.style, DerivedStyle(6));
    assert!(derived_set(&mut object, Derived::QUALITY, StoredValue::Rating(5)).is_ok());
    assert_eq!(object.quality, 5);
    assert!(derived_set(&mut object, Derived::SECOND_BORDER, StoredValue::Enum(2)).is_ok());
    assert_eq!(object.second_border, Some(DerivedBorder::Double));
    assert!(derived_set_text(&mut object, Derived::NOTE, "hello").is_ok());
    assert_eq!(object.note.as_deref(), Some("hello"));
    assert!(derived_set_text(&mut object, Derived::NOTE, "bye").is_ok());
    assert_eq!(object.note.as_deref(), Some("bye"));
    assert!(derived_set(&mut object, Derived::NOTE, StoredValue::None).is_ok());
    assert_eq!(object.note, None);
    assert!(derived_set_text(&mut object, Derived::SECRET, "new secret").is_ok());
    assert_eq!(object.secret, "new secret");
    assert!(derived_set_text(&mut object, Derived::PIN, "1234").is_ok());
    assert_eq!(object.pin.as_deref(), Some("1234"));
    assert!(derived_set(&mut object, Derived::PIN, StoredValue::None).is_ok());
    assert_eq!(object.pin, None);
    assert!(derived_set(&mut object, Derived::BORDER_KIND, StoredValue::Enum(0)).is_ok());
    assert_eq!(object.border, DerivedBorder::None);
    assert!(derived_set(&mut object, Derived::BOUNDS, StoredValue::Rectangle(Rect::with_point_and_size(Point::new(1, 1), Size::new(3, 3)))).is_ok());
    assert_eq!(object.bounds.width(), 3);
    assert!(object.cache.is_empty());
}

#[test]
fn check_derive_properties_set_errors() {
    let mut object = Derived::new();
    assert_eq!(derived_set_text(&mut object, Derived::VERSION, "2.0"), Err(String::from("Version is read-only")));
    assert_eq!(object.version, "1.0");
    assert_eq!(derived_set(&mut object, Derived::AREA, StoredValue::Unsigned(1)), Err(String::from("Area is read-only")));
    assert_eq!(derived_set(&mut object, Derived::OFFSET, StoredValue::Integer(1000)), Err(String::from("Offset: value out of range")));
    assert_eq!(object.offset, -2);
    assert_eq!(derived_set(&mut object, Derived::WIDTH, StoredValue::Unsigned(70000)), Err(String::from("Width: value out of range")));
    assert_eq!(derived_set(&mut object, Derived::BORDER, StoredValue::Enum(9)), Err(String::from("Border: invalid value")));
    assert_eq!(derived_set(&mut object, Derived::STYLE, StoredValue::Flags(3)), Err(String::from("Style: invalid combination")));
    assert_eq!(object.style, DerivedStyle(1));
    assert_eq!(derived_set(&mut object, Derived::SCALE, StoredValue::Float(-1.0)), Err(String::from("Scale must be greater than 0")));
    assert_eq!(object.scale, 1.5);
    assert_eq!(derived_set(&mut object, Derived::FRAMES, StoredValue::Bool(true)), Err(String::from("Frames: unexpected value")));
    assert_eq!(derived_set(&mut object, Derived::VISIBLE, StoredValue::None), Err(String::from("Visible: unexpected value")));
    assert_eq!(derived_set(&mut object, PropertyId::new(99), StoredValue::None), Err(String::from("Unknown property")));
}

#[test]
fn check_password_is_masked() {
    let mut arena = StringArena::default();
    let index = arena.alloc();
    arena.string_mut(index).push_str("pa\u{219}word");
    let mut text = String::new();
    StoredValue::String(index).format(PropertyKind::Password, &arena, &mut text);
    assert_eq!(text, "*******");
    StoredValue::String(index).format(PropertyKind::String, &arena, &mut text);
    assert_eq!(text, "pa\u{219}word");
    let empty = arena.alloc();
    StoredValue::String(empty).format(PropertyKind::Password, &arena, &mut text);
    assert_eq!(text, "");
}

#[test]
fn check_password_default_and_kind_match() {
    let mut arena = StringArena::default();
    let value = StoredValue::default_for(PropertyKind::Password, &mut arena);
    assert!(matches!(value, StoredValue::String(_)));
    assert!(value.matches(PropertyKind::Password));
}

#[test]
fn check_derived_password_reads_text() {
    let object = Derived::new();
    let descriptor = &object.descriptors()[20];
    let mut arena = StringArena::default();
    let value = object.get(Derived::SECRET, PropertyValueBuilder::new(&mut arena, descriptor)).unwrap();
    assert_eq!(value.as_ref(), super::ValueRef::String("hidden"));
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct Point3D {
    x: i32,
    y: i32,
    z: i32,
}

#[derive(Properties)]
struct WithCustom {
    #[Property(type: custom)]
    notes: String,
    #[Property(name: "P", type: custom, get: p_text, set: set_p_text)]
    p: Point3D,
}

impl WithCustom {
    fn p_text(&self) -> String {
        format!("{}, {}, {}", self.p.x, self.p.y, self.p.z)
    }

    fn set_p_text(&mut self, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = text.split(',').map(|s| s.trim()).collect();
        if parts.len() != 3 {
            return Err(String::from("P must be x, y, z"));
        }
        let parse = |s: &str| s.parse::<i32>().map_err(|_| format!("'{s}' is not a number"));
        self.p = Point3D {
            x: parse(parts[0])?,
            y: parse(parts[1])?,
            z: parse(parts[2])?,
        };
        Ok(())
    }
}

fn custom_set(object: &mut WithCustom, id: PropertyId, text: &str) -> Result<(), String> {
    let mut arena = StringArena::default();
    let descriptor = object.descriptors().iter().find(|d| d.id == id).unwrap();
    let value = PropertyValueBuilder::new(&mut arena, descriptor).string(text).value;
    object.set(id, PropertyValue { arena: &arena, value })
}

#[test]
fn check_custom_kind_value() {
    let mut arena = StringArena::default();
    let value = StoredValue::default_for(PropertyKind::Custom, &mut arena);
    assert!(matches!(value, StoredValue::String(_)));
    assert!(value.matches(PropertyKind::Custom));
    if let StoredValue::String(index) = value {
        arena.string_mut(index).push_str("free text");
    }
    let mut text = String::new();
    value.format(PropertyKind::Custom, &arena, &mut text);
    assert_eq!(text, "free text");
}

#[test]
fn check_derive_custom() {
    let mut object = WithCustom {
        notes: String::from("hello"),
        p: Point3D { x: 1, y: -2, z: 3 },
    };
    let d = object.descriptors();
    assert_eq!(d[0].kind, PropertyKind::Custom);
    assert_eq!(d[1].kind, PropertyKind::Custom);
    assert_eq!(d[1].name.as_str(), "P");
    let mut arena = StringArena::default();
    let value = object.get(WithCustom::P, PropertyValueBuilder::new(&mut arena, &d[1])).unwrap();
    assert_eq!(value.as_ref(), super::ValueRef::String("1, -2, 3"));
    assert!(custom_set(&mut object, WithCustom::NOTES, "a much longer note").is_ok());
    assert_eq!(object.notes, "a much longer note");
    assert!(custom_set(&mut object, WithCustom::P, "4, 5, -6").is_ok());
    assert_eq!(object.p, Point3D { x: 4, y: 5, z: -6 });
    assert_eq!(custom_set(&mut object, WithCustom::P, "4, 5"), Err(String::from("P must be x, y, z")));
    assert_eq!(custom_set(&mut object, WithCustom::P, "4, a, 6"), Err(String::from("'a' is not a number")));
    assert_eq!(object.p, Point3D { x: 4, y: 5, z: -6 });
}

#[derive(Properties)]
struct Other {
    #[Property]
    x: i32,
}

#[derive(Properties)]
struct Moving {
    #[Property]
    x: i32,
    #[Property]
    y: i32,
}

#[Window(events = ButtonEvents, internal = true)]
struct MovingWindow {
    object: Moving,
    other: Other,
    grid: Handle<PropertyGrid>,
}

impl MovingWindow {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Moving,a:c,w:40,h:10"),
            object: Moving { x: 1, y: 2 },
            other: Other { x: 100 },
            grid: Handle::None,
        };
        let mut grid = propertygrid!("l:0,t:0,r:0,b:2");
        grid.set_object(&w.object);
        w.grid = w.add(grid);
        w.add(button!("Move,l:0,b:0,w:10,type:flat"));
        w
    }
}

impl ButtonEvents for MovingWindow {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        self.object.x += 10;
        self.object.y += 10;
        let grid = self.grid;
        let unknown = PropertyId::new(99);
        let (updated, wrong_object, wrong_id) = {
            let object = &self.object as *const Moving;
            let other = &self.other as *const Other;
            let g = self.control_mut(grid).unwrap();
            let updated = g.update_property(Moving::X, unsafe { &*object });
            let wrong_object = g.update_property(Moving::X, unsafe { &*other });
            let wrong_id = g.update_property(unknown, unsafe { &*object });
            (updated, wrong_object, wrong_id)
        };
        assert!(updated);
        assert!(!wrong_object);
        assert!(!wrong_id);
        EventProcessStatus::Processed
    }
}

#[test]
fn check_update_property() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial: x = 1, y = 2')
        Screen.Assert(0x17CBDD8B8AA9A1AA)
        Mouse.Click(15,13,left)
        Screen.Paint('after move: x = 11 (updated), y = 2 (not updated)')
        Screen.Assert(0xE1A3CF56D6A6E718)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MovingWindow::new).run().unwrap();
}

#[Window(events = ButtonEvents + PropertyGridEvents, internal = true)]
struct RefreshWindow {
    object: Moving,
    other: Other,
    grid: Handle<PropertyGrid>,
    object_changed: u32,
}

impl RefreshWindow {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Refresh,a:c,w:40,h:10"),
            object: Moving { x: 1, y: 2 },
            other: Other { x: 100 },
            grid: Handle::None,
            object_changed: 0,
        };
        let mut grid = propertygrid!("l:0,t:0,r:0,b:2");
        grid.set_object(&w.object);
        w.grid = w.add(grid);
        w.add(button!("Move,l:0,b:0,w:10,type:flat"));
        w
    }
}

impl PropertyGridEvents for RefreshWindow {
    fn on_object_changed(&mut self, _handle: Handle<PropertyGrid>) -> EventProcessStatus {
        self.object_changed += 1;
        EventProcessStatus::Processed
    }
}

impl ButtonEvents for RefreshWindow {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        assert_eq!(self.object_changed, 0);
        self.object.x += 10;
        self.object.y += 10;
        let grid = self.grid;
        let object = &self.object as *const Moving;
        let other = &self.other as *const Other;
        let g = self.control_mut(grid).unwrap();
        assert!(g.refresh(unsafe { &*object }));
        assert!(!g.refresh(unsafe { &*other }));
        EventProcessStatus::Processed
    }
}

#[test]
fn check_refresh() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial: x = 1, y = 2')
        Screen.Assert(0x8A8ED57336128F28)
        Mouse.Click(15,13,left)
        Screen.Paint('after move: x = 11, y = 12 (both refreshed)')
        Screen.Assert(0x9747A02D6458BB4C)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(RefreshWindow::new).run().unwrap();
}

#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq, Debug)]
enum Border {
    None,
    Single,
    #[Property(name: "Double line")]
    Double,
    Thick,
    Dashed,
    Dotted,
    Rounded,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct Style(u64);

impl PropertyFlags for Style {
    const NAMES: &'static [&'static str] = &["Bold", "Italic", "Underline"];

    fn to_u64(&self) -> u64 {
        self.0
    }

    fn from_u64(value: u64) -> Option<Self> {
        if value > 0b111 {
            None
        } else {
            Some(Style(value))
        }
    }
}

#[derive(Properties)]
struct Showcase {
    #[Property]
    name: String,
    #[Property]
    enabled: bool,
    #[Property(min: 1, max: 100)]
    count: u32,
    #[Property]
    offset: i16,
    #[Property(format(decimals: 2))]
    scale: f64,
    #[Property]
    letter: char,
    #[Property(group: "Look")]
    color: Color,
    #[Property(group: "Look", type: enum)]
    border: Border,
    #[Property(group: "Look", type: flags)]
    style: Style,
    #[Property(group: "Look", type: rating(5))]
    rating: u8,
    #[Property(group: "Layout")]
    position: Point,
    #[Property(group: "Layout")]
    size: Size,
    #[Property(group: "Layout")]
    bounds: Rect,
    #[Property(group: "Other")]
    hotkey: Key,
    #[Property(group: "Other", type: password)]
    password: String,
    #[Property(group: "Other", type: custom)]
    notes: String,
}

impl Showcase {
    fn new() -> Self {
        Self {
            name: String::from("Alpha"),
            enabled: true,
            count: 10,
            offset: -5,
            scale: 1.5,
            letter: 'A',
            color: Color::Red,
            border: Border::Single,
            style: Style(0b101),
            rating: 3,
            position: Point::new(4, -2),
            size: Size::new(20, 10),
            bounds: Rect::with_point_and_size(Point::new(1, 2), Size::new(30, 8)),
            hotkey: Key::new(KeyCode::F2, KeyModifier::Ctrl),
            password: String::from("secret"),
            notes: String::from("short note"),
        }
    }
}

#[derive(Properties)]
struct Optionals {
    #[Property]
    title: Option<String>,
    #[Property]
    limit: Option<u32>,
    #[Property]
    shortcut: Option<Key>,
    #[Property(readonly)]
    version: String,
    #[Property(readonly)]
    locked: bool,
}

impl Optionals {
    fn new() -> Self {
        Self {
            title: Some(String::from("Report")),
            limit: None,
            shortcut: None,
            version: String::from("1.0.0"),
            locked: true,
        }
    }
}

#[Window(events = PropertyGridEvents, internal = true)]
struct GridWindow {
    object: Box<dyn Properties>,
    grid: Handle<PropertyGrid>,
}

impl GridWindow {
    fn new(object: Box<dyn Properties>, width: u32, height: u32, flags: GridFlags) -> Self {
        let mut w = Self {
            base: Window::new("Grid", LayoutBuilder::new().x(0).y(0).width(width).height(height).build(), window::Flags::None),
            object,
            grid: Handle::None,
        };
        let mut grid = PropertyGrid::new(layout!("d:f"), flags);
        grid.set_object(&*w.object);
        w.grid = w.add(grid);
        w
    }
}

impl PropertyGridEvents for GridWindow {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut *self.object, |grid, object| grid.apply_change(id, object));
        EventProcessStatus::Processed
    }
}

fn run(script: &str, object: impl Properties + 'static, width: u32, height: u32, flags: GridFlags) {
    App::new()
        .size(Size::new(width, height))
        .debug_script(script)
        .window(move || GridWindow::new(Box::new(object), width, height, flags))
        .run()
        .unwrap();
}

fn showcase(script: &str) {
    run(script, Showcase::new(), 50, 24, GridFlags::None);
}

#[test]
fn check_initial_rendering() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial')
        Screen.Assert(0x529EF690063B0B97)
    ";
    showcase(script);
}

#[derive(Properties)]
struct EnumOnly {
    #[Property]
    a: u8,
    #[Property(type: enum)]
    border: Border,
}

fn enum_only(script: &str, height: u32) {
    run(script, EnumOnly { a: 1, border: Border::Single }, 50, height, GridFlags::None);
}

fn optionals(script: &str) {
    run(script, Optionals::new(), 50, 12, GridFlags::None);
}

#[test]
fn check_keyboard_navigation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('first row selected')
        Screen.Assert(0x529EF690063B0B97)
        Keyboard.Press(Down,3)
        Screen.Paint('three rows down: Letter')
        Screen.Assert(0xBBDB3CFB58FEAEF1)
        Keyboard.Press(End)
        Screen.Paint('last row: Password')
        Screen.Assert(0xEC7894BDEFAFB73D)
        Keyboard.Press(Home)
        Screen.Paint('back to the first row')
        Screen.Assert(0x529EF690063B0B97)
    ";
    showcase(script);
}

#[test]
fn check_collapse_group() {
    let script = "
        { screen.visible = false }
        Mouse.Click(2,8,left)
        Screen.Paint('Layout group collapsed')
        Screen.Assert(0xB0980E8B15CFEEEE)
        Keyboard.Press(Space)
        Screen.Paint('Layout group expanded with Space')
        Screen.Assert(0x7EB2E2BB14ECCF23)
        Mouse.DoubleClick(10,12,left)
        Screen.Paint('Look group collapsed with a double click')
        Screen.Assert(0x974291CA00CE64AC)
    ";
    showcase(script);
}

#[test]
fn check_search_bar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('search bar visible')
        Screen.Assert(0x96A234D054C41CC7)
        Keyboard.TypeText('co')
        Screen.Paint('filtered by co')
        Screen.Assert(0x183970743973B78A)
    ";
    run(script, Showcase::new(), 50, 24, GridFlags::SearchBar);
}

#[test]
fn check_bool_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,3,left)
        Screen.Paint('Enabled toggled to No')
        Screen.Assert(0x7E11A74809168744)
        Keyboard.Press(Space)
        Screen.Paint('Enabled toggled back to Yes')
        Screen.Assert(0x6852AA9601A1A822)
    ";
    showcase(script);
}

#[test]
fn check_text_editor_commit() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,5,left)
        Screen.Paint('Name editor open, text selected')
        Screen.Assert(0x5A034851355C290C)
        Keyboard.TypeText('Beta')
        Screen.Paint('typed Beta')
        Screen.Assert(0xECC0ED39138C2DA9)
        Keyboard.Press(Enter)
        Screen.Paint('Name is Beta')
        Screen.Assert(0x1BCAE8141FFB20FD)
    ";
    showcase(script);
}

#[test]
fn check_text_editor_cancel() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,5,left)
        Keyboard.TypeText('Zeta')
        Keyboard.Press(Escape)
        Screen.Paint('Name is still Alpha')
        Screen.Assert(0x326736CF15FE5E0F)
    ";
    showcase(script);
}

#[test]
fn check_number_range_error() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Keyboard.TypeText('500')
        Keyboard.Press(Enter)
        Screen.Paint('error shown in the Count field')
        Screen.Assert(0x538D29937B17E707)
        Keyboard.Press(Down)
        Screen.Paint('error cleared, Count still 10')
        Screen.Assert(0x6852AA9601A1A822)
    ";
    showcase(script);
}

#[test]
fn check_number_type_limits() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,6,left)
        Keyboard.TypeText('40000')
        Keyboard.Press(Enter)
        Screen.Paint('Offset outside the i16 range')
        Screen.Assert(0x33BD9BB8C3ABC79E)
    ";
    showcase(script);
}

#[test]
fn check_float_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,7,left)
        Keyboard.TypeText('2.75')
        Keyboard.Press(Enter)
        Screen.Paint('Scale is 2.75')
        Screen.Assert(0x49B0B191A94F5D2E)
    ";
    showcase(script);
}

#[test]
fn check_char_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,4,left)
        Screen.Paint('Letter editor open')
        Screen.Assert(0x67BF3D45D5D5AFB9)
        Keyboard.TypeText('Z')
        Screen.Paint('typed Z')
        Screen.Assert(0xA1B1D984B756082F)
        Keyboard.Press(Enter)
        Screen.Paint('Letter is Z')
        Screen.Assert(0xC5B94CED9AA531C3)
    ";
    showcase(script);
}

#[test]
fn check_key_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,18,left)
        Screen.Paint('Hotkey editor waits for a key')
        Screen.Assert(0xA0CE1A4D37E758B6)
        Keyboard.Press(F5)
        Screen.Paint('Hotkey is F5')
        Screen.Assert(0xEE1391F371E59576)
    ";
    showcase(script);
}

#[test]
fn check_password_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,20,left)
        Keyboard.TypeText('xy')
        Keyboard.Press(Backspace)
        Screen.Paint('seven stars while editing')
        Screen.Assert(0xE75A36EF5237B06B)
        Keyboard.Press(Enter)
        Screen.Paint('Password committed, seven stars')
        Screen.Assert(0x2F89563E5DF69B7B)
    ";
    showcase(script);
}

#[test]
fn check_custom_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,19,left)
        Screen.Paint('Notes panel open')
        Screen.Assert(0x57962D0A12C5EF99)
        Keyboard.Press(End)
        Keyboard.TypeText(' that keeps going so that it wraps')
        Screen.Paint('long text wraps in the panel')
        Screen.Assert(0x5BAAC4859FD5CB91)
        Keyboard.Press(Enter)
        Screen.Paint('Notes committed')
        Screen.Assert(0x5D09946B14B61384)
    ";
    showcase(script);
}

#[test]
fn check_enum_panel_below() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,13,left)
        Screen.Paint('Border list below the row')
        Screen.Assert(0x7FCC272C1603A25F)
        Keyboard.Press(Down,2)
        Keyboard.Press(Enter)
        Screen.Paint('Border is Thick')
        Screen.Assert(0x66A2542238527BEE)
    ";
    showcase(script);
}

#[test]
fn check_enum_panel_above() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,13,left)
        Screen.Paint('Border list above the row')
        Screen.Assert(0xC79D31EBF46BFE50)
        Keyboard.Press(Escape)
        Screen.Paint('closed, Border still Single')
        Screen.Assert(0x5660D1AAD166B27C)
    ";
    run(script, Showcase::new(), 50, 16, GridFlags::None);
}

#[test]
fn check_enum_panel_over() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,3,left)
        Screen.Paint('Border list over the row')
        Screen.Assert(0xCC26D7BC5157BC21)
        Keyboard.Press(Up)
        Keyboard.Press(Enter)
        Screen.Paint('Border is None')
        Screen.Assert(0x6B8EA7171DD24C97)
    ";
    enum_only(script, 9);
}

#[test]
fn check_flags_panel() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,16,left)
        Screen.Paint('Style list open')
        Screen.Assert(0xB33EFC53888B6782)
        Keyboard.Press(Space)
        Keyboard.Press(Down)
        Keyboard.Press(Space)
        Screen.Paint('Bold off, Italic on')
        Screen.Assert(0x2583FED99CCAE3E1)
        Keyboard.Press(Enter)
        Screen.Paint('Style is Italic, Underline')
        Screen.Assert(0x3FD46A7D25623A1B)
    ";
    showcase(script);
}

#[test]
fn check_color_panel() {
    let script = if cfg!(feature = "TRUE_COLORS") {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Screen.Paint('Color panel open')
        Screen.Assert(0xDD4783ED73A01477)
        Keyboard.Press(Right)
        Screen.Paint('next colour selected')
        Screen.Assert(0x280B7634E20B831C)
        Keyboard.Press(Enter)
        Screen.Paint('Color changed')
        Screen.Assert(0xCBA8BD0ECFAD9943)
    "
    } else {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Screen.Paint('Color panel open')
        Screen.Assert(0x470DF881B2F5D1E8)
        Keyboard.Press(Right)
        Screen.Paint('next colour selected')
        Screen.Assert(0xFBB02C2C239E940F)
        Keyboard.Press(Enter)
        Screen.Paint('Color changed')
        Screen.Assert(0xCBA8BD0ECFAD9943)
    "
    };
    showcase(script);
}

#[test]
fn check_rectangle_panel() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,9,left)
        Screen.Paint('Bounds panel open')
        Screen.Assert(0x722F8B17B8B7618B)
        Keyboard.Press(Tab,2)
        Keyboard.Press(Backspace,2)
        Keyboard.TypeText('12')
        Screen.Paint('Width is 12')
        Screen.Assert(0x329EE00A0FFBF13F)
        Keyboard.Press(Enter)
        Screen.Paint('Bounds committed')
        Screen.Assert(0xECCF4779CF0BA397)
    ";
    showcase(script);
}

#[test]
fn check_rating_double_click_on_name() {
    let script = "
        { screen.visible = false }
        Mouse.DoubleClick(6,15,left)
        Screen.Paint('Rating unchanged: 3 stars')
        Screen.Assert(0x993C47559F727E2B)
    ";
    showcase(script);
}

#[test]
fn check_rating_editor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(34,15,left)
        Screen.Paint('click on the fifth star: 5 stars')
        Screen.Assert(0x3F8948BA2F4D9DF3)
        Keyboard.Press(Enter)
        Keyboard.Press(Left,3)
        Screen.Paint('editing: 2 stars')
        Screen.Assert(0x41B6F80935710F34)
        Keyboard.Press(Enter)
        Screen.Paint('Rating is 2')
        Screen.Assert(0xF49666EA6EF436B4)
    ";
    showcase(script);
}

#[test]
fn check_optional_properties() {
    let script = "
        { screen.visible = false }
        Screen.Paint('optional and read-only properties')
        Screen.Assert(0xCF7DD7E2E1219230)
        Mouse.Click(6,5,left)
        Keyboard.Press(Delete)
        Screen.Paint('Title set to None with Delete')
        Screen.Assert(0x6F1199D6415ED9F3)
        Mouse.Click(46,2,left)
        Screen.Paint('Limit switched to a value, editor open')
        Screen.Assert(0xD8F35AFA1C47630F)
        Keyboard.TypeText('7')
        Keyboard.Press(Enter)
        Screen.Paint('Limit is 7')
        Screen.Assert(0x7B072CE7D762267D)
        Mouse.Move(46,4)
        Screen.Paint('hover over the Shortcut None icon')
        Screen.Assert(0x768E41D254705D4B)
    ";
    optionals(script);
}

#[test]
fn check_readonly_property() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,6,left)
        Keyboard.Press(Enter)
        Screen.Paint('Version can not be edited')
        Screen.Assert(0x9B8E59FA903297C4)
        Mouse.Click(30,3,left)
        Screen.Paint('Locked can not be toggled')
        Screen.Assert(0x9EBF9D7A87DB5DCE)
    ";
    optionals(script);
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Mouse.Scroll(20,5,down,3)
        Screen.Paint('scrolled down by three rows')
        Screen.Assert(0x51027DB2A6FF2005)
    ";
    run(script, Showcase::new(), 50, 12, GridFlags::ScrollBars);
}

#[test]
fn check_separator_drag() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(24,5,16,5)
        Screen.Paint('name column narrower')
        Screen.Assert(0x4FBAB41CB5231297)
    ";
    showcase(script);
}

#[derive(Properties)]
struct OnlyBorder {
    #[Property(type: enum)]
    border: Border,
}

#[derive(Properties)]
struct OnlyStyle {
    #[Property(type: flags)]
    style: Style,
}

#[derive(Properties)]
struct OnlyColor {
    #[Property]
    color: Color,
}

#[derive(Properties)]
struct OnlyBounds {
    #[Property]
    bounds: Rect,
}

#[derive(Properties)]
struct OnlyNotes {
    #[Property(type: custom)]
    notes: String,
}

fn one_row(script: &str, object: impl Properties + 'static) {
    run(script, object, 50, 4, GridFlags::None);
}

#[test]
fn check_char_editor_code_part() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,4,left)
        Keyboard.Press(Right)
        Keyboard.Press(Up)
        Screen.Paint('code part: U+0042')
        Screen.Assert(0x8C231528850C07D1)
        Keyboard.Press(PageUp)
        Screen.Paint('PageUp: U+0142')
        Screen.Assert(0xAF7DA28AA64B4ED3)
        Keyboard.Press(PageDown)
        Keyboard.Press(Down)
        Screen.Paint('back to U+0041')
        Screen.Assert(0xD410B888A95034D1)
        Keyboard.Press(Backspace)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('5ag')
        Screen.Paint('typed 5 and a, g ignored: U+005A')
        Screen.Assert(0x8FAD4D6464694DD7)
        Keyboard.Press(Left)
        Keyboard.TypeText('x')
        Keyboard.Press(Enter)
        Screen.Paint('Letter is x')
        Screen.Assert(0xAB69ECE5F3DF493A)
    ";
    showcase(script);
}

#[test]
fn check_char_editor_surrogates() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,4,left)
        Keyboard.Press(Right)
        Keyboard.Press(Backspace,2)
        Keyboard.TypeText('D7FF')
        Keyboard.Press(Up)
        Screen.Paint('Up skips the surrogates: U+E000')
        Screen.Assert(0xB5D4A96178611DF8)
        Keyboard.Press(Down)
        Screen.Paint('Down skips them back: U+D7FF')
        Screen.Assert(0x6B47EE3FB3F8E150)
    ";
    showcase(script);
}

#[test]
fn check_char_editor_invalid_code() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,4,left)
        Keyboard.Press(Right)
        Keyboard.Press(Backspace,2)
        Keyboard.TypeText('D800')
        Keyboard.Press(Enter)
        Screen.Paint('U+D800 is not a valid character')
        Screen.Assert(0x41A6024FB93EFF32)
    ";
    showcase(script);
}

#[test]
fn check_char_editor_mouse() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,4,left)
        Mouse.Click(34,4,left)
        Keyboard.Press(Up)
        Screen.Paint('click selected the code part: U+0042')
        Screen.Assert(0x8C231528850C07D1)
        Mouse.Click(26,4,left)
        Keyboard.TypeText('q')
        Screen.Paint('click selected the character part: q')
        Screen.Assert(0x8D9456A0A09FEC3E)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: A')
        Screen.Assert(0xBBDB3CFB58FEAEF1)
    ";
    showcase(script);
}

#[test]
fn check_key_editor_cancel() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,18,left)
        Mouse.Click(30,18,left)
        Keyboard.Press(Escape)
        Screen.Paint('Hotkey still Ctrl+F2')
        Screen.Assert(0x5C601FB7E19D091F)
    ";
    showcase(script);
}

#[test]
fn check_password_editor_keys() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,20,left)
        Mouse.Click(30,20,left)
        Keyboard.Press(Left)
        Keyboard.Press(Home)
        Keyboard.TypeText('z')
        Screen.Paint('cursor keys ignored, z appended: seven stars')
        Screen.Assert(0xE75A36EF5237B06B)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: six stars')
        Screen.Assert(0xEC7894BDEFAFB73D)
        Mouse.Click(30,20,left)
        Keyboard.TypeText('w')
        Keyboard.Press(Tab)
        Screen.Paint('Tab leaves the editor and commits: seven stars')
        Screen.Assert(0x2F89563E5DF69B7B)
    ";
    showcase(script);
}

#[test]
fn check_rating_editor_keys() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,14)
        Keyboard.Press(Enter)
        Keyboard.Press(End)
        Screen.Paint('End: five stars')
        Screen.Assert(0x8DE0DFB239753E1F)
        Keyboard.Press(Home)
        Keyboard.Press(Right)
        Screen.Paint('Home then Right: one star')
        Screen.Assert(0xCE7C59F94EA4FDE7)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: three stars')
        Screen.Assert(0x2904E34C1807889F)
        Mouse.Click(25,15,left)
        Screen.Paint('click before the first star: no stars')
        Screen.Assert(0x4BF4364B66F40608)
    ";
    showcase(script);
}

#[test]
fn check_enum_panel_keys() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,13,left)
        Keyboard.Press(End)
        Screen.Paint('End: list scrolled to Rounded')
        Screen.Assert(0x9C2A18ADDC1CD5F9)
        Keyboard.Press(PageUp)
        Screen.Paint('PageUp')
        Screen.Assert(0xB67CD6E30F16C97D)
        Keyboard.Press(Home)
        Keyboard.Press(PageDown)
        Screen.Paint('Home then PageDown')
        Screen.Assert(0x7B121A58C362562D)
        Keyboard.Press(Left)
        Keyboard.Press(Right)
        Keyboard.Press(Right)
        Screen.Paint('Left, Right, Right')
        Screen.Assert(0x9C2A18ADDC1CD5F9)
        Keyboard.TypeText('d')
        Screen.Paint('d jumps to the next name starting with d')
        Screen.Assert(0xA1373071661E4729)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: Single')
        Screen.Assert(0xA0DD3155D8D29C9)
    ";
    showcase(script);
}

#[test]
fn check_enum_panel_mouse() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,13,left)
        Mouse.Move(30,17)
        Screen.Paint('hover over Double line')
        Screen.Assert(0x811349B16D13F2AF)
        Mouse.Scroll(30,17,down,2)
        Screen.Paint('list scrolled with the wheel')
        Screen.Assert(0x7149AE00150A72C8)
        Mouse.Scroll(30,17,up,1)
        Mouse.Move(10,5)
        Screen.Paint('mouse left the list')
        Screen.Assert(0xB67CD6E30F16C97D)
        Mouse.Click(30,18,left)
        Screen.Paint('clicked Dashed: committed')
        Screen.Assert(0x20AC80ACD53B3114)
    ";
    showcase(script);
}

#[test]
fn check_enum_one_row() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('no room for a panel: one-row editor')
        Screen.Assert(0xE8824795455A80E)
        Keyboard.Press(Right)
        Keyboard.TypeText('+')
        Screen.Paint('Right and +: Thick')
        Screen.Assert(0x7F564974B654EA69)
        Keyboard.TypeText('-')
        Keyboard.Press(Left)
        Screen.Paint('- and Left: Single')
        Screen.Assert(0xE8824795455A80E)
        Keyboard.Press(End)
        Screen.Paint('End: Rounded')
        Screen.Assert(0x2F340AF9485F1D33)
        Keyboard.Press(Home)
        Keyboard.TypeText('t')
        Screen.Paint('Home then t: Thick')
        Screen.Assert(0x7F564974B654EA69)
        Mouse.Click(48,2,left)
        Screen.Paint('click on the right arrow: Dashed')
        Screen.Assert(0xC0ABB807F34DA197)
        Mouse.Click(25,2,left)
        Screen.Paint('click on the left arrow: Thick')
        Screen.Assert(0x7F564974B654EA69)
        Keyboard.Press(Enter)
        Screen.Paint('Border is Thick')
        Screen.Assert(0xA5B15CD022140523)
    ";
    one_row(script, OnlyBorder { border: Border::Single });
}

#[test]
fn check_flags_panel_keys() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,16,left)
        Keyboard.Press(End)
        Keyboard.Press(Up)
        Screen.Paint('End then Up: Italic')
        Screen.Assert(0x683D04985AF0262)
        Keyboard.Press(Home)
        Keyboard.Press(PageDown)
        Keyboard.Press(PageUp)
        Keyboard.Press(Left)
        Keyboard.TypeText('u')
        Screen.Paint('u jumps to Underline')
        Screen.Assert(0x8167B2C47538C66)
        Keyboard.Press(Space)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: Bold, Underline')
        Screen.Assert(0xA066D7355D3E6190)
    ";
    showcase(script);
}

#[test]
fn check_flags_panel_mouse() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,16,left)
        Mouse.Move(30,19)
        Screen.Paint('hover over Italic')
        Screen.Assert(0x829BF778EA8C772)
        Mouse.Click(30,19,left)
        Screen.Paint('clicked Italic: on')
        Screen.Assert(0x2922281824F7F58E)
        Mouse.DoubleClick(30,18,left)
        Screen.Paint('double click on Bold: toggled once')
        Screen.Assert(0x4FFE318695F4CAE9)
        Mouse.Scroll(30,19,down,1)
        Mouse.Move(10,5)
        Keyboard.Press(Enter)
        Screen.Paint('Style committed')
        Screen.Assert(0x3FD46A7D25623A1B)
    ";
    showcase(script);
}

#[test]
fn check_flags_one_row() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('one-row flags editor on Bold')
        Screen.Assert(0x32108E3FE40B8319)
        Keyboard.Press(Right)
        Keyboard.Press(Space)
        Screen.Paint('Right then Space: Italic on')
        Screen.Assert(0x1CF39CAE15C50FDC)
        Keyboard.Press(End)
        Keyboard.Press(Home)
        Keyboard.Press(Left)
        Keyboard.TypeText('b')
        Screen.Paint('Home, Left, b: Bold')
        Screen.Assert(0x32108E3FE40B8319)
        Mouse.Click(48,2,left)
        Mouse.Click(25,2,left)
        Mouse.Click(35,2,left)
        Screen.Paint('arrows, then a click in the middle turns Bold on')
        Screen.Assert(0x6EDCE48C06A70513)
        Keyboard.Press(Enter)
        Screen.Paint('Style committed')
        Screen.Assert(0x359AD2E192AF3FCE)
    ";
    one_row(script, OnlyStyle { style: Style(0) });
}

#[test]
fn check_color_panel_palette_keys() {
    let script = if cfg!(feature = "TRUE_COLORS") {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Screen.Paint('panel open on Red')
        Screen.Assert(0xDD4783ED73A01477)
        Keyboard.Press(Left)
        Keyboard.Press(Up)
        Keyboard.Press(Down)
        Keyboard.Press(Home)
        Screen.Paint('Home: Black')
        Screen.Assert(0xD1BE2119B11F85B)
        Keyboard.Press(End)
        Screen.Paint('End: White')
        Screen.Assert(0xDEEF2E2E55F124C9)
        Keyboard.TypeText('g')
        Screen.Paint('g jumps to a colour starting with g')
        Screen.Assert(0x968BA8E135DA4CFD)
        Keyboard.Press(Down,4)
        Screen.Paint('focus on Transparent')
        Screen.Assert(0xA07799A91DA78523)
        Keyboard.Press(Space)
        Screen.Paint('Transparent checked')
        Screen.Assert(0x4E7AE3EDAD8355E0)
        Keyboard.TypeText('b')
        Keyboard.Press(Up)
        Screen.Paint('b picks Black, Up goes back to the grid')
        Screen.Assert(0xD1BE2119B11F85B)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: Red')
        Screen.Assert(0xD33097D75D9DAD38)
    "
    } else {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Screen.Paint('panel open on Red')
        Screen.Assert(0x470DF881B2F5D1E8)
        Keyboard.Press(Left)
        Keyboard.Press(Up)
        Keyboard.Press(Down)
        Keyboard.Press(Home)
        Screen.Paint('Home: Black')
        Screen.Assert(0x17CAB2F232BDEEC4)
        Keyboard.Press(End)
        Screen.Paint('End: White')
        Screen.Assert(0x2887A116EB5DEDD6)
        Keyboard.TypeText('g')
        Screen.Paint('g jumps to a colour starting with g')
        Screen.Assert(0xDA56D77DAC667ED2)
        Keyboard.Press(Down,4)
        Screen.Paint('focus on Transparent')
        Screen.Assert(0x4C33C5E4FF72F2E4)
        Keyboard.Press(Space)
        Screen.Paint('Transparent checked')
        Screen.Assert(0x749B9CF83370F533)
        Keyboard.TypeText('b')
        Keyboard.Press(Up)
        Screen.Paint('b picks Black, Up goes back to the grid')
        Screen.Assert(0x17CAB2F232BDEEC4)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: Red')
        Screen.Assert(0xD33097D75D9DAD38)
    "
    };
    showcase(script);
}

#[test]
fn check_color_panel_mouse() {
    let script = if cfg!(feature = "TRUE_COLORS") {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Mouse.Move(31,16)
        Screen.Paint('hover over a swatch')
        Screen.Assert(0x207EEE8B37B1415D)
        Mouse.Move(31,20)
        Screen.Paint('hover over Transparent')
        Screen.Assert(0x32AE89D9226DFDFF)
        Mouse.Click(31,20,left)
        Screen.Paint('Transparent toggled by a click')
        Screen.Assert(0x4E7AE3EDAD8355E0)
        Mouse.Move(10,5)
        Mouse.Click(34,17,left)
        Screen.Paint('swatch clicked: committed')
        Screen.Assert(0x6F1D9A92D5FFBDC)
    "
    } else {
        "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Mouse.Move(31,16)
        Screen.Paint('hover over a swatch')
        Screen.Assert(0xF94908929B037E1E)
        Mouse.Move(31,20)
        Screen.Paint('hover over Transparent')
        Screen.Assert(0x83C147761B9C1230)
        Mouse.Click(31,20,left)
        Screen.Paint('Transparent toggled by a click')
        Screen.Assert(0x749B9CF83370F533)
        Mouse.Move(10,5)
        Mouse.Click(34,17,left)
        Screen.Paint('swatch clicked: committed')
        Screen.Assert(0x305D15D3409193CA)
    "
    };
    showcase(script);
}

#[test]
fn check_color_one_row() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('one-row colour editor')
        Screen.Assert(0xBC5FD9FBD00F65FD)
        Keyboard.Press(Right)
        Keyboard.TypeText('+')
        Screen.Paint('Right and +')
        Screen.Assert(0xAE3808C546917C84)
        Keyboard.TypeText('-')
        Keyboard.Press(Left)
        Keyboard.TypeText('w')
        Screen.Paint('- Left w: White')
        Screen.Assert(0xEF8AED167C6B604C)
        Mouse.Click(26,2,left)
        Mouse.Click(40,2,left)
        Mouse.DoubleClick(40,2,left)
        Screen.Paint('clicks step the colour: Black')
        Screen.Assert(0x8E99B3C6F4E9733D)
        Keyboard.Press(Enter)
        Screen.Paint('committed')
        Screen.Assert(0xCD2925CB62ADEB83)
    ";
    one_row(script, OnlyColor { color: Color::Red });
}

#[test]
fn check_color_panel_rgb_page() {
    if !cfg!(feature = "TRUE_COLORS") {
        return;
    }
    let script = "
        { screen.visible = false }
        Mouse.Click(30,14,left)
        Keyboard.Press(Tab)
        Screen.Paint('RGB page for Red')
        Screen.Assert(0x90B2192E1FD8C8D7)
        Keyboard.Press(Left)
        Keyboard.Press(PageDown)
        Keyboard.Press(Down)
        Keyboard.Press(PageUp)
        Keyboard.Press(Right)
        Keyboard.Press(Down)
        Keyboard.Press(Home)
        Screen.Paint('R lowered, G raised, B full')
        Screen.Assert(0x8ED0E21993F6B15F)
        Keyboard.Press(End)
        Keyboard.Press(Up)
        Keyboard.Press(Down,3)
        Screen.Paint('focus on Transparent')
        Screen.Assert(0x34D16FD3C650A0FF)
        Keyboard.Press(Up)
        Keyboard.TypeText('z')
        Screen.Paint('back on B, letters ignored')
        Screen.Assert(0x784CFAA08688E87B)
        Mouse.Click(30,17,left)
        Screen.Paint('click on the G bar')
        Screen.Assert(0x85AAB42B695E375A)
        Mouse.Drag(30,18,38,18)
        Screen.Paint('drag on the B bar')
        Screen.Assert(0x1CBFDA954121C041)
        Mouse.Move(41,20)
        Screen.Paint('hover over PAL')
        Screen.Assert(0xE5CEAE58E5EC2C71)
        Mouse.Click(41,20,left)
        Screen.Paint('palette page')
        Screen.Assert(0x280B7634E20B831C)
        Mouse.Click(45,20,left)
        Screen.Paint('RGB page again')
        Screen.Assert(0x4A2E9A53BBCFD73)
        Keyboard.Press(Tab)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('RGB colour committed')
        Screen.Assert(0xC041A770C2CA00B0)
    ";
    showcase(script);
}

#[test]
fn check_color_rgb_one_row() {
    if !cfg!(feature = "TRUE_COLORS") {
        return;
    }
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('one-row editor on an RGB colour')
        Screen.Assert(0x70ED132DA1AD0C6F)
        Keyboard.Press(Right)
        Screen.Paint('Right: nearest palette colour plus one')
        Screen.Assert(0xBCEC01ACB0FEC23)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled')
        Screen.Assert(0xD05037B7B5BFA585)
    ";
    one_row(script, OnlyColor { color: Color::from_rgb(10, 200, 30) });
}

#[test]
fn check_rectangle_one_row() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('one-row rectangle editor on X')
        Screen.Assert(0xD00108178CACB5F4)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('-5')
        Screen.Paint('X is -5')
        Screen.Assert(0x68AB2710774927F5)
        Keyboard.Press(Down)
        Keyboard.Press(Down)
        Keyboard.Press(Shift+Tab)
        Keyboard.Press(Up)
        Keyboard.Press(Up)
        Keyboard.Press(Down)
        Keyboard.TypeText('-')
        Screen.Paint('Y field, minus ignored with digits')
        Screen.Assert(0xCB6309B26682380E)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled')
        Screen.Assert(0x31C975762BB0E098)
    ";
    one_row(script, OnlyBounds { bounds: Rect::with_point_and_size(Point::new(1, 2), Size::new(3, 4)) });
}

#[test]
fn check_rectangle_errors() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,9,left)
        Keyboard.Press(Tab,2)
        Keyboard.Press(Backspace,2)
        Keyboard.TypeText('0')
        Keyboard.Press(Enter)
        Screen.Paint('width 0 is rejected')
        Screen.Assert(0xCAABD734DCC27BF)
        Mouse.Click(30,9,left)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('21474836479')
        Keyboard.Press(Enter)
        Screen.Paint('X = i32::MAX makes the rectangle too large')
        Screen.Assert(0xAB011EB5D268660B)
        Mouse.Click(30,9,left)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('-2147483648')
        Screen.Paint('X = i32::MIN')
        Screen.Assert(0x8AAD0C06D34B9AA7)
        Keyboard.Press(Backspace,11)
        Keyboard.TypeText('05')
        Screen.Paint('cleared, minus removed, 0 replaced by 5')
        Screen.Assert(0xFF23F507E5E881EB)
        Keyboard.Press(Escape)
    ";
    showcase(script);
}

#[test]
fn check_rectangle_panel_mouse() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,9,left)
        Mouse.Move(30,14)
        Screen.Paint('hover over Height')
        Screen.Assert(0xD3459C0A22BFF87B)
        Mouse.Click(30,14,left)
        Mouse.Scroll(30,14,up,2)
        Mouse.Scroll(30,14,down,1)
        Screen.Paint('Height clicked, wheel up 2, down 1: Width')
        Screen.Assert(0x23BD6A7A8920F87F)
        Mouse.Move(10,5)
        Keyboard.Press(Down)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('-')
        Screen.Paint('Height cleared, minus ignored')
        Screen.Assert(0x5496579E81BF06AB)
        Keyboard.Press(Up,3)
        Keyboard.Press(Backspace)
        Keyboard.TypeText('-3')
        Screen.Paint('X is -3')
        Screen.Assert(0x5F74FD59DDC1C1A3)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled')
        Screen.Assert(0x9985909100598C33)
    ";
    showcase(script);
}

#[test]
fn check_custom_one_row() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('one-row custom editor')
        Screen.Assert(0x7C979A0995F9CB0C)
        Keyboard.TypeText('abc')
        Keyboard.Press(Up)
        Screen.Paint('Up leaves the editor and commits abc')
        Screen.Assert(0x8472DA9F65236E06)
        Mouse.Click(28,2,left)
        Keyboard.TypeText('X')
        Screen.Paint('click edits again: X')
        Screen.Assert(0xE5A49E790EEFA6C9)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: abc')
        Screen.Assert(0xE65E44EF12A2E9FD)
    ";
    one_row(script, OnlyNotes { notes: String::from("hello") });
}

#[test]
fn check_custom_panel_cancel() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,19,left)
        Keyboard.TypeText('changed')
        Mouse.Click(30,19,left)
        Screen.Paint('click on the row keeps the panel open')
        Screen.Assert(0x7701A1F611483981)
        Keyboard.Press(Escape)
        Screen.Paint('cancelled: short note')
        Screen.Assert(0x99401210C4CDED7A)
    ";
    showcase(script);
}

#[Window(events = ButtonEvents + PropertyGridEvents, internal = true)]
struct DefaultEventsWindow {
    object: Moving,
    grid: Handle<PropertyGrid>,
}

impl DefaultEventsWindow {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Defaults,a:c,w:40,h:10"),
            object: Moving { x: 1, y: 2 },
            grid: Handle::None,
        };
        let mut grid = propertygrid!("l:0,t:0,r:0,b:2");
        grid.set_object(&w.object);
        w.grid = w.add(grid);
        w.add(button!("Reload,l:0,b:0,w:10,type:flat"));
        w
    }
}

impl PropertyGridEvents for DefaultEventsWindow {}

impl ButtonEvents for DefaultEventsWindow {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        self.object.x = 42;
        let grid = self.grid;
        let object = &self.object as *const Moving;
        let g = self.control_mut(grid).unwrap();
        assert_eq!(g.flags(), GridFlags::None);
        g.set_object(unsafe { &*object });
        EventProcessStatus::Processed
    }
}

#[test]
fn check_default_events_and_reload() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,7,left)
        Keyboard.TypeText('9')
        Keyboard.Press(Enter)
        Screen.Paint('change ignored by the window: X stays 1')
        Screen.Assert(0x5BA518C6172E55ED)
        Mouse.Click(15,13,left)
        Screen.Paint('same object loaded again: X = 42')
        Screen.Assert(0x181F8B063D974D96)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(DefaultEventsWindow::new).run().unwrap();
}

#[Window(events = ButtonEvents + PropertyGridEvents, internal = true)]
struct ApplyWindow {
    object: Moving,
    other: Other,
    grid: Handle<PropertyGrid>,
}

impl ApplyWindow {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Apply,a:c,w:40,h:10"),
            object: Moving { x: 1, y: 2 },
            other: Other { x: 100 },
            grid: Handle::None,
        };
        let mut grid = propertygrid!("l:0,t:0,r:0,b:2");
        grid.set_object(&w.object);
        w.grid = w.add(grid);
        w.add(button!("Other,l:0,b:0,w:10,type:flat"));
        w
    }
}

impl PropertyGridEvents for ApplyWindow {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let object = &mut self.object as *mut Moving;
        let other = &mut self.other as *mut Other;
        let g = self.control_mut(handle).unwrap();
        assert_eq!(g.apply_change(Moving::Y, unsafe { &mut *object }), Ok(()));
        assert!(g.apply_change(id, unsafe { &mut *other }).is_err());
        assert_eq!(g.apply_change(id, unsafe { &mut *object }), Ok(()));
        assert_eq!(g.apply_change(id, unsafe { &mut *object }), Ok(()));
        EventProcessStatus::Processed
    }
}

impl ButtonEvents for ApplyWindow {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        EventProcessStatus::Processed
    }
}

#[test]
fn check_apply_change_checks() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,7,left)
        Keyboard.TypeText('9')
        Keyboard.Press(Enter)
        Screen.Paint('X = 9 after the wrong id and the wrong object were refused')
        Screen.Assert(0x7959EDE48E4F23EF)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(ApplyWindow::new).run().unwrap();
}

#[test]
fn check_focus_loss_commits_edit() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,7,left)
        Keyboard.TypeText('7')
        Screen.Paint('editing X')
        Screen.Assert(0xC0A7CAC6007EBE87)
        Mouse.Click(15,13,left)
        Screen.Paint('focus moved to the button: X = 7')
        Screen.Assert(0x4C7556DC90C9395A)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(ApplyWindow::new).run().unwrap();
}

#[test]
fn check_resize_mode_keys() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Ctrl+Right)
        Keyboard.Press(Right,3)
        Screen.Paint('name column three wider')
        Screen.Assert(0x6A975342B92D020F)
        Keyboard.Press(Ctrl+Left)
        Keyboard.Press(Left,5)
        Keyboard.Press(Escape)
        Screen.Paint('two narrower than at the start')
        Screen.Assert(0x65964C6A2EE73CD7)
        Keyboard.Press(Ctrl+Left)
        Keyboard.Press(Down)
        Screen.Paint('Down leaves resize mode and moves')
        Screen.Assert(0x302D71C282E388D2)
    ";
    showcase(script);
}

#[test]
fn check_paging_keys() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(PageDown)
        Screen.Paint('PageDown')
        Screen.Assert(0xC302A7B32AA871A5)
        Keyboard.Press(PageDown)
        Keyboard.Press(PageUp)
        Keyboard.Press(Up)
        Screen.Paint('PageDown, PageUp, Up')
        Screen.Assert(0x7E1387E558F71E89)
        Keyboard.Press(Ctrl+Alt+Down,3)
        Screen.Paint('view scrolled down by three')
        Screen.Assert(0xCEA8D8F967F2BE71)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('view scrolled up by one')
        Screen.Assert(0xCF68E39D78389B63)
        Keyboard.Press(Home)
        Keyboard.Press(Delete)
        Screen.Paint('Delete on a group row does nothing')
        Screen.Assert(0x92B06FE8C318CE89)
    ";
    run(script, Showcase::new(), 50, 12, GridFlags::ScrollBars);
}

#[test]
fn check_scrollbar_click() {
    let script = "
        { screen.visible = false }
        Mouse.Click(49,10,left)
        Mouse.Click(49,10,left)
        Screen.Paint('scroll bar arrow clicked twice')
        Screen.Assert(0x55E17BF15FD7079C)
        Mouse.Scroll(20,5,up,1)
        Screen.Paint('wheel up')
        Screen.Assert(0x8FE86E81E997589D)
    ";
    run(script, Showcase::new(), 50, 12, GridFlags::ScrollBars);
}

#[test]
fn check_scrolling_out_leaves_edit() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,5,left)
        Keyboard.TypeText('Beta')
        Screen.Paint('editing Name')
        Screen.Assert(0x403CBD5517C8DA9B)
        Mouse.Scroll(10,8,down,6)
        Screen.Paint('Name scrolled out: committed')
        Screen.Assert(0x362C2A6A5CA4EC9E)
    ";
    run(script, Showcase::new(), 50, 12, GridFlags::ScrollBars);
}

#[test]
fn check_separator_double_click() {
    let script = "
        { screen.visible = false }
        Mouse.DoubleClick(24,5,left)
        Screen.Paint('name column fits the longest name')
        Screen.Assert(0x2A75CF74246A0AA7)
    ";
    showcase(script);
}

#[test]
fn check_mouse_drag_selects() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(10,3,10,6)
        Screen.Paint('drag moved the selection to Offset')
        Screen.Assert(0x12ACA37A8A1A8435)
        Mouse.Click(30,5,left)
        Mouse.Drag(30,5,30,7)
        Screen.Paint('drag while editing keeps the editor')
        Screen.Assert(0xC18E1FE97EF98184)
        Keyboard.Press(Escape)
        Mouse.Move(2,1)
        Screen.Paint('hover over the fold button')
        Screen.Assert(0xD72444B530EBDA4A)
        Mouse.Move(24,3)
        Screen.Paint('hover over the separator')
        Screen.Assert(0xABDC5A3808FE6DF7)
        Mouse.Move(0,0)
        Screen.Paint('mouse left the grid')
        Screen.Assert(0x326736CF15FE5E0F)
    ";
    showcase(script);
}

const NAMES: &[&str] = &["A", "B", "C"];

fn every_kind() -> [PropertyKind; 16] {
    [
        PropertyKind::Bool,
        PropertyKind::String,
        PropertyKind::Password,
        PropertyKind::Custom,
        PropertyKind::Char,
        PropertyKind::Color,
        PropertyKind::Key,
        PropertyKind::Size,
        PropertyKind::Point,
        PropertyKind::Rectangle,
        PropertyKind::Enum(NAMES),
        PropertyKind::Flags(NAMES),
        PropertyKind::Rating(5),
        PropertyKind::Integer { format: FormatNumber::new(10), min: -5, max: 5 },
        PropertyKind::Unsigned { format: FormatNumber::new(10), min: 0, max: 9 },
        PropertyKind::Float { format: FormatNumber::new(10), min: -1.0, max: 1.0 },
    ]
}

#[test]
fn check_default_for_every_kind() {
    let mut arena = StringArena::default();
    for kind in every_kind() {
        let value = StoredValue::default_for(kind, &mut arena);
        assert!(value.matches(kind), "default of {:?} has a different kind", kind);
        value.release(&mut arena);
    }
    assert_eq!(StoredValue::default_for(PropertyKind::Char, &mut arena), StoredValue::Char(' '));
    assert_eq!(StoredValue::default_for(PropertyKind::Color, &mut arena), StoredValue::Color(Color::Black));
    assert_eq!(StoredValue::default_for(PropertyKind::Key, &mut arena), StoredValue::Key(Key::default()));
    assert_eq!(StoredValue::default_for(PropertyKind::Rectangle, &mut arena), StoredValue::Rectangle(Rect::default()));
    assert_eq!(StoredValue::default_for(PropertyKind::Enum(NAMES), &mut arena), StoredValue::Enum(0));
    assert_eq!(StoredValue::default_for(PropertyKind::Flags(NAMES), &mut arena), StoredValue::Flags(0));
    assert_eq!(StoredValue::default_for(PropertyKind::Rating(3), &mut arena), StoredValue::Rating(0));
}

#[test]
fn check_value_ref_of_size_and_point() {
    let arena = StringArena::default();
    assert!(matches!(StoredValue::Size(Size::new(3, 4)).as_ref(&arena), ValueRef::Size(s) if s == Size::new(3, 4)));
    assert!(matches!(StoredValue::Point(Point::new(-1, 2)).as_ref(&arena), ValueRef::Point(p) if p == Point::new(-1, 2)));
}

#[test]
fn check_edit_text() {
    let arena = StringArena::default();
    let mut text = String::new();
    StoredValue::Char('Q').edit_text(PropertyKind::Char, &arena, &mut text);
    assert_eq!(text, "Q");
    StoredValue::Point(Point::new(4, -2)).edit_text(PropertyKind::Point, &arena, &mut text);
    assert_eq!(text, "4, -2");
    StoredValue::Size(Size::new(3, 4)).edit_text(PropertyKind::Size, &arena, &mut text);
    assert_eq!(text, "3 x 4");
}

#[test]
fn check_input_filters() {
    let size = StoredValue::Size(Size::default()).input_filter().unwrap();
    assert!(size('7') && size('x') && size(',') && !size('-'));
    let point = StoredValue::Point(Point::default()).input_filter().unwrap();
    assert!(point('7') && point('-') && point('(') && !point('x'));
    assert!(StoredValue::Bool(true).input_filter().is_none());
}

#[test]
fn check_format_fallbacks() {
    let arena = StringArena::default();
    let mut text = String::new();
    StoredValue::Enum(7).format(PropertyKind::Enum(NAMES), &arena, &mut text);
    assert_eq!(text, "?");
    text.clear();
    StoredValue::Enum(2).format(PropertyKind::Bool, &arena, &mut text);
    assert_eq!(text, "2");
    text.clear();
    StoredValue::Flags(0).format(PropertyKind::Flags(NAMES), &arena, &mut text);
    assert_eq!(text, "None");
    text.clear();
    StoredValue::Flags(0x1F).format(PropertyKind::Bool, &arena, &mut text);
    assert_eq!(text, "0x1F");
    if cfg!(feature = "TRUE_COLORS") {
        text.clear();
        StoredValue::Color(Color::from_rgb(10, 200, 30)).format(PropertyKind::Color, &arena, &mut text);
        assert_eq!(text, "#0AC81E");
    }
}

#[test]
fn check_builder_optional_other_branch() {
    assert_eq!(built(&OPTIONAL, |b| b.optional_bool(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_integer(None::<i32>)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_float(Some(0.5f64))), StoredValue::Float(0.5));
    assert_eq!(built(&OPTIONAL, |b| b.optional_char(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_color(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_key(Some(Key::default()))), StoredValue::Key(Key::default()));
    assert_eq!(built(&OPTIONAL, |b| b.optional_size(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_point(Some(Point::new(1, 1)))), StoredValue::Point(Point::new(1, 1)));
    let rect = Rect::with_point_and_size(Point::new(1, 2), Size::new(3, 4));
    assert_eq!(built(&OPTIONAL, |b| b.optional_rectangle(Some(rect))), StoredValue::Rectangle(rect));
    assert_eq!(built(&OPTIONAL, |b| b.optional_enum_index(None)), StoredValue::None);
    assert_eq!(built(&OPTIONAL, |b| b.optional_flags(Some(5))), StoredValue::Flags(5));
}

#[test]
fn check_builder_whole_floats_as_integers() {
    assert_eq!(built(&PLAIN, |b| b.integer(-2.0f64)), StoredValue::Integer(-2));
    assert_eq!(built(&PLAIN, |b| b.unsigned(3.0f32)), StoredValue::Unsigned(3));
}

#[test]
fn check_descriptor_constructors_at_runtime() {
    let descriptor = PropertyDescriptor::new(PropertyId::new(3), "Group", "Name", PropertyKind::Bool, true);
    assert!(!descriptor.optional);
    let descriptor = descriptor.optional();
    assert!(descriptor.optional && descriptor.readonly);
    assert_eq!(descriptor.group.as_str(), "Group");
    assert_eq!(descriptor.name.as_str(), "Name");
    assert_eq!(descriptor.kind, PropertyKind::Bool);
}

#[derive(Properties)]
struct OptionalFlag {
    #[Property(group: "A group name that is far too long to fit")]
    flag: Option<bool>,
}

#[test]
fn check_none_icon_while_editing() {
    let script = "
        { screen.visible = false }
        Mouse.Click(46,5,left)
        Screen.Paint('Title set to None from its icon')
        Screen.Assert(0xB80E0A4D08C7F2E4)
        Mouse.Click(46,5,left)
        Screen.Paint('Title back to a value, editor open')
        Screen.Assert(0x3307430A7BCFC8B0)
        Keyboard.TypeText('abc')
        Mouse.Click(46,5,left)
        Screen.Paint('icon pressed while editing: edit cancelled')
        Screen.Assert(0xB80E0A4D08C7F2E4)
    ";
    optionals(script);
}

#[test]
fn check_none_icon_on_bool() {
    let script = "
        { screen.visible = false }
        Screen.Paint('group name cut with an ellipsis')
        Screen.Assert(0xCFB9BA3D2EF40008)
        Mouse.Click(26,2,left)
        Screen.Paint('flag switched to a value: No')
        Screen.Assert(0x94669958CB8B76F5)
        Mouse.DoubleClick(26,2,left)
        Screen.Paint('double click on the icon: toggled twice, back to No')
        Screen.Assert(0x94669958CB8B76F5)
    ";
    run(script, OptionalFlag { flag: None }, 28, 4, GridFlags::None);
}

#[Window(internal = true)]
struct DisabledWindow {}

impl DisabledWindow {
    fn new() -> Self {
        let mut w = Self {
            base: Window::new("Grid", LayoutBuilder::new().x(0).y(0).width(50).height(8).build(), window::Flags::None),
        };
        let mut grid = PropertyGrid::new(layout!("d:f"), GridFlags::None);
        grid.set_object(&Moving { x: 1, y: 2 });
        grid.set_enabled(false);
        w.add(grid);
        w
    }
}

#[test]
fn check_disabled_grid() {
    let script = "
        { screen.visible = false }
        Mouse.Click(30,2,left)
        Screen.Paint('disabled grid')
        Screen.Assert(0x37E8F29E0773A345)
    ";
    App::new().size(Size::new(50, 8)).debug_script(script).window(DisabledWindow::new).run().unwrap();
}

static RGB_COLOR: PropertyDescriptor = PropertyDescriptor::new(PropertyId::new(0), "G", "Color", PropertyKind::Color, false);

fn panel_row(surface: &Surface, y: i32, width: i32) -> String {
    (0..width).map(|x| surface.char(x, y).map(|c| c.code).unwrap_or('?')).collect()
}

#[test]
fn check_color_editor_paints_rgb_page() {
    if !cfg!(feature = "TRUE_COLORS") {
        return;
    }
    let mut arena = StringArena::default();
    let mut ctx = EditorContext {
        prop: &RGB_COLOR,
        size: Size::new(25, 1),
        value: StoredValue::Color(Color::from_rgb(10, 200, 30)),
        panel: Some(Rect::with_size(0, 0, 27, 7)),
    };
    let mut editor = ColorEditor::default();
    editor.set_panel(Some(Size::new(27, 7)));
    editor.init(&mut ctx, &mut arena);
    let mut surface = Surface::new(27, 7);
    editor.paint_panel(&mut surface, &Theme::new(Themes::Default), &ctx, &arena);
    let rows: Vec<String> = (0..5).map(|y| panel_row(&surface, y, 25)).collect();
    assert!(rows[0].starts_with(" R ") && rows[0].ends_with(" 0A "), "{}", rows[0]);
    assert!(rows[1].starts_with(" G ") && rows[1].ends_with(" C8 "), "{}", rows[1]);
    assert!(rows[2].starts_with(" B ") && rows[2].ends_with(" 1E "), "{}", rows[2]);
    assert!(rows[3].contains("#0AC81E"), "{}", rows[3]);
    assert!(rows[4].contains("PAL|RGB"), "{}", rows[4]);
}
