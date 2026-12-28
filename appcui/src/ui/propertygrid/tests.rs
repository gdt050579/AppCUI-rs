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
