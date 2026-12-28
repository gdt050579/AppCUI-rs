#[allow(unused_imports)]
use crate::prelude::*;

use super::{Arena, PropertyDescriptor, PropertyId, PropertyKind, PropertyValue, PropertyValueBuilder, StoredValue};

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
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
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
    let arena = Arena::default();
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
    let arena = Arena::default();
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
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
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
    let arena = Arena::default();
    object.set(id, PropertyValue { arena: &arena, value })
}

fn derived_set_text(object: &mut Derived, id: PropertyId, text: &str) -> Result<(), String> {
    let mut arena = Arena::default();
    let descriptor = object.descriptors().iter().find(|d| d.id == id).unwrap();
    let value = PropertyValueBuilder::new(&mut arena, descriptor).string(text).value;
    object.set(id, PropertyValue { arena: &arena, value })
}

use super::Properties as _;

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
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
    let value = StoredValue::default_for(PropertyKind::Password, &mut arena);
    assert!(matches!(value, StoredValue::String(_)));
    assert!(value.matches(PropertyKind::Password));
}

#[test]
fn check_derived_password_reads_text() {
    let object = Derived::new();
    let descriptor = &object.descriptors()[20];
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
    let descriptor = object.descriptors().iter().find(|d| d.id == id).unwrap();
    let value = PropertyValueBuilder::new(&mut arena, descriptor).string(text).value;
    object.set(id, PropertyValue { arena: &arena, value })
}

#[test]
fn check_custom_kind_value() {
    let mut arena = Arena::default();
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
    let mut arena = Arena::default();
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
