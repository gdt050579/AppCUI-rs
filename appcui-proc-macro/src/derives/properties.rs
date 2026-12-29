use super::structure::Structure;
use proc_macro::*;
use std::collections::HashMap;
use std::str::FromStr;

const PREFIX: &str = "Property";

#[derive(Clone, PartialEq)]
enum Kind {
    Bool,
    String,
    Password,
    Custom,
    Integer,
    Unsigned,
    Float,
    Char,
    Color,
    Key,
    Size,
    Point,
    Rect,
    Rating(u8),
    Enum(String),
    Flags(String),
}

impl Kind {
    fn is_number(&self) -> bool {
        matches!(self, Kind::Integer | Kind::Unsigned | Kind::Float)
    }
    fn is_text(&self) -> bool {
        matches!(self, Kind::String | Kind::Password | Kind::Custom)
    }
    fn label(&self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::String => "string",
            Kind::Password => "password",
            Kind::Custom => "custom",
            Kind::Integer => "integer",
            Kind::Unsigned => "unsigned",
            Kind::Float => "float",
            Kind::Char => "char",
            Kind::Color => "color",
            Kind::Key => "key",
            Kind::Size => "size",
            Kind::Point => "point",
            Kind::Rect => "rect",
            Kind::Rating(_) => "rating",
            Kind::Enum(_) => "enum",
            Kind::Flags(_) => "flags",
        }
    }
    fn value_variant(&self) -> &'static str {
        match self {
            Kind::Bool => "Bool",
            Kind::String | Kind::Password | Kind::Custom => "String",
            Kind::Integer => "Integer",
            Kind::Unsigned => "Unsigned",
            Kind::Float => "Float",
            Kind::Char => "Char",
            Kind::Color => "Color",
            Kind::Key => "Key",
            Kind::Size => "Size",
            Kind::Point => "Point",
            Kind::Rect => "Rectangle",
            Kind::Rating(_) => "Rating",
            Kind::Enum(_) => "Enum",
            Kind::Flags(_) => "Flags",
        }
    }
    fn builder_method(&self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::String | Kind::Password | Kind::Custom => "string",
            Kind::Integer => "integer",
            Kind::Unsigned => "unsigned",
            Kind::Float => "float",
            Kind::Char => "char",
            Kind::Color => "color",
            Kind::Key => "key",
            Kind::Size => "size",
            Kind::Point => "point",
            Kind::Rect => "rectangle",
            Kind::Rating(_) => "rating",
            Kind::Enum(_) => "enum_index",
            Kind::Flags(_) => "flags",
        }
    }
}

#[derive(Copy, Clone)]
struct KnownType {
    kind: KnownKind,
    min: i128,
    max: i128,
    min_expr: &'static str,
    max_expr: &'static str,
}

#[derive(Copy, Clone, PartialEq)]
enum KnownKind {
    Bool,
    String,
    Integer,
    Unsigned,
    Float,
    Char,
    Color,
    Key,
    Size,
    Point,
    Rect,
}

impl KnownType {
    const fn simple(kind: KnownKind) -> Self {
        Self {
            kind,
            min: 0,
            max: 0,
            min_expr: "",
            max_expr: "",
        }
    }
    const fn number(kind: KnownKind, min: i128, max: i128, min_expr: &'static str, max_expr: &'static str) -> Self {
        Self {
            kind,
            min,
            max,
            min_expr,
            max_expr,
        }
    }
    fn from(ty: &str) -> Option<Self> {
        if ty.contains('<') {
            return None;
        }
        let name = ty.rsplit("::").next().unwrap_or(ty);
        Some(match name {
            "bool" => Self::simple(KnownKind::Bool),
            "String" => Self::simple(KnownKind::String),
            "char" => Self::simple(KnownKind::Char),
            "Color" => Self::simple(KnownKind::Color),
            "Key" => Self::simple(KnownKind::Key),
            "Size" => Self::simple(KnownKind::Size),
            "Point" => Self::simple(KnownKind::Point),
            "Rect" => Self::simple(KnownKind::Rect),
            "i8" => Self::number(KnownKind::Integer, i8::MIN as i128, i8::MAX as i128, "i8::MIN as i64", "i8::MAX as i64"),
            "i16" => Self::number(KnownKind::Integer, i16::MIN as i128, i16::MAX as i128, "i16::MIN as i64", "i16::MAX as i64"),
            "i32" => Self::number(KnownKind::Integer, i32::MIN as i128, i32::MAX as i128, "i32::MIN as i64", "i32::MAX as i64"),
            "i64" => Self::number(KnownKind::Integer, i64::MIN as i128, i64::MAX as i128, "i64::MIN", "i64::MAX"),
            "isize" => Self::number(KnownKind::Integer, i64::MIN as i128, i64::MAX as i128, "isize::MIN as i64", "isize::MAX as i64"),
            "u8" => Self::number(KnownKind::Unsigned, 0, u8::MAX as i128, "0", "u8::MAX as u64"),
            "u16" => Self::number(KnownKind::Unsigned, 0, u16::MAX as i128, "0", "u16::MAX as u64"),
            "u32" => Self::number(KnownKind::Unsigned, 0, u32::MAX as i128, "0", "u32::MAX as u64"),
            "u64" => Self::number(KnownKind::Unsigned, 0, u64::MAX as i128, "0", "u64::MAX"),
            "usize" => Self::number(KnownKind::Unsigned, 0, u64::MAX as i128, "0", "usize::MAX as u64"),
            "f32" => Self::number(KnownKind::Float, 0, 0, "f32::MIN as f64", "f32::MAX as f64"),
            "f64" => Self::number(KnownKind::Float, 0, 0, "f64::NEG_INFINITY", "f64::INFINITY"),
            _ => return None,
        })
    }
    fn default_kind(&self) -> Kind {
        match self.kind {
            KnownKind::Bool => Kind::Bool,
            KnownKind::String => Kind::String,
            KnownKind::Integer => Kind::Integer,
            KnownKind::Unsigned => Kind::Unsigned,
            KnownKind::Float => Kind::Float,
            KnownKind::Char => Kind::Char,
            KnownKind::Color => Kind::Color,
            KnownKind::Key => Kind::Key,
            KnownKind::Size => Kind::Size,
            KnownKind::Point => Kind::Point,
            KnownKind::Rect => Kind::Rect,
        }
    }
    fn accepts(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Rating(_) => self.kind == KnownKind::Unsigned,
            Kind::Password => self.kind == KnownKind::String,
            Kind::Custom => true,
            Kind::Enum(_) | Kind::Flags(_) => false,
            _ => self.default_kind() == *kind,
        }
    }
}

enum Source {
    Field(String),
    Computed,
}

struct Property {
    const_name: String,
    name: String,
    group: String,
    kind: Kind,
    optional: bool,
    readonly: bool,
    source: Source,
    get: Option<String>,
    set: Option<String>,
    format: String,
    min: String,
    max: String,
}

fn split_option(ty: &str) -> (bool, &str) {
    for prefix in ["Option<", "std::option::Option<", "core::option::Option<"] {
        if let Some(inner) = ty.strip_prefix(prefix) {
            if let Some(inner) = inner.strip_suffix('>') {
                return (true, inner);
            }
        }
    }
    (false, ty)
}

fn readable_name(field: &str) -> String {
    let text = field.trim_start_matches("r#").replace('_', " ");
    let text = text.trim();
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn const_name(text: &str) -> String {
    let mut result = String::new();
    let mut last_underscore = true;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            result.push(c.to_ascii_uppercase());
            last_underscore = false;
        } else if !last_underscore {
            result.push('_');
            last_underscore = true;
        }
    }
    while result.ends_with('_') {
        result.pop();
    }
    if result.is_empty() || result.starts_with(|c: char| c.is_ascii_digit()) {
        result.insert(0, '_');
    }
    result
}

fn property_attributes(attributes: &HashMap<String, String>) -> Option<HashMap<String, String>> {
    let mut found = false;
    let mut result = HashMap::new();
    for (key, value) in attributes.iter() {
        if key == PREFIX {
            found = true;
        } else if let Some(rest) = key.strip_prefix("Property.") {
            found = true;
            result.insert(rest.to_string(), value.clone());
        }
    }
    if found {
        Some(result)
    } else {
        None
    }
}

fn check_keys(attributes: &HashMap<String, String>, owner: &str) {
    for key in attributes.keys() {
        let valid = matches!(
            key.as_str(),
            "name" | "group" | "type" | "type.args" | "readonly" | "format" | "min" | "max" | "get" | "set"
        ) || key
            .strip_prefix("format.")
            .is_some_and(|k| matches!(k, "base" | "decimals" | "prefix" | "suffix" | "group" | "separator" | "fill" | "fill_char" | "digits"));
        if !valid {
            panic!(
                "Unknown parameter '{}' for {}. Available parameters are: name, group, type, readonly, format, min, max, get and set.",
                key, owner
            );
        }
    }
}

fn parse_bool(attributes: &HashMap<String, String>, key: &str, owner: &str) -> bool {
    match attributes.get(key).map(|v| v.as_str()) {
        None => false,
        Some("") | Some("true") => true,
        Some("false") => false,
        Some(value) => panic!("Invalid value '{}' for '{}' of {} (expected true or false)", value, key, owner),
    }
}

fn parse_kind(attributes: &HashMap<String, String>, inner_type: Option<&str>, owner: &str) -> Option<Kind> {
    let value = attributes.get("type")?;
    let args: Option<String> = attributes.get("type.args").map(|a| a.chars().filter(|c| !c.is_whitespace()).collect());
    let no_args = |kind: Kind| {
        if args.is_some() {
            panic!("Type '{}' of {} does not take arguments", value, owner);
        }
        kind
    };
    let type_argument = |label: &str| -> String {
        match (&args, inner_type) {
            (Some(a), _) if !a.is_empty() => a.clone(),
            (_, Some(ty)) => ty.to_string(),
            _ => panic!(
                "Type '{}' of {} needs the name of the type, for example `type: {}(MyType)`",
                label, owner, label
            ),
        }
    };
    Some(match value.as_str() {
        "bool" => no_args(Kind::Bool),
        "string" => no_args(Kind::String),
        "password" => no_args(Kind::Password),
        "custom" => no_args(Kind::Custom),
        "integer" => no_args(Kind::Integer),
        "unsigned" => no_args(Kind::Unsigned),
        "float" => no_args(Kind::Float),
        "char" => no_args(Kind::Char),
        "color" => no_args(Kind::Color),
        "key" => no_args(Kind::Key),
        "size" => no_args(Kind::Size),
        "point" => no_args(Kind::Point),
        "rect" => no_args(Kind::Rect),
        "rating" => {
            let stars = args.as_deref().unwrap_or_else(|| panic!("Type 'rating' of {} needs the number of stars, for example `type: rating(5)`", owner));
            match stars.parse::<u8>() {
                Ok(n) if (1..=10).contains(&n) => Kind::Rating(n),
                _ => panic!("Invalid number of stars '{}' for {} (expected a number between 1 and 10)", stars, owner),
            }
        }
        "enum" => Kind::Enum(type_argument("enum")),
        "flags" => Kind::Flags(type_argument("flags")),
        other => panic!(
            "Unknown type '{}' for {}. Available types are: bool, string, password, custom, integer, unsigned, float, char, color, key, size, point, rect, rating(n), enum and flags.",
            other, owner
        ),
    })
}

fn single_char(value: &str, key: &str, owner: &str) -> char {
    let mut chars = value.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if (' '..='~').contains(&c) => c,
        _ => panic!("Invalid value '{}' for 'format.{}' of {} (expected one printable ASCII character)", value, key, owner),
    }
}

fn parse_u8(value: &str, key: &str, owner: &str) -> u8 {
    value
        .parse::<u8>()
        .unwrap_or_else(|_| panic!("Invalid value '{}' for 'format.{}' of {} (expected a number between 0 and 255)", value, key, owner))
}

fn build_format(attributes: &HashMap<String, String>, kind: &Kind, owner: &str) -> String {
    let has_format = attributes.keys().any(|k| k == "format" || k.starts_with("format."));
    if has_format && !kind.is_number() {
        panic!("'format' can only be used with integer, unsigned or float properties ({})", owner);
    }
    let get = |key: &str| attributes.get(&format!("format.{key}"));
    let base = match get("base").map(|v| v.as_str()) {
        None => 10,
        Some("2") => 2,
        Some("8") => 8,
        Some("10") => 10,
        Some("16") => 16,
        Some(value) => panic!("Invalid value '{}' for 'format.base' of {} (expected 2, 8, 10 or 16)", value, owner),
    };
    let mut result = format!("FormatNumber::new({base})");
    if let Some(group) = get("group") {
        let size = match group.as_str() {
            "3" => 3,
            "4" => 4,
            _ => panic!("Invalid value '{}' for 'format.group' of {} (expected 3 or 4)", group, owner),
        };
        let separator = get("separator").map(|s| single_char(s, "separator", owner)).unwrap_or(',');
        result.push_str(&format!(".group({size}, b'{}')", escape_byte(separator)));
    } else if get("separator").is_some() {
        panic!("'format.separator' of {} needs 'format.group'", owner);
    }
    if let Some(fill) = get("fill") {
        let size = parse_u8(fill, "fill", owner);
        let fill_char = get("fill_char").map(|s| single_char(s, "fill_char", owner)).unwrap_or(' ');
        result.push_str(&format!(".fill({size}, b'{}')", escape_byte(fill_char)));
    } else if get("fill_char").is_some() {
        panic!("'format.fill_char' of {} needs 'format.fill'", owner);
    }
    if let Some(digits) = get("digits") {
        result.push_str(&format!(".representation_digits({})", parse_u8(digits, "digits", owner)));
    }
    if let Some(decimals) = get("decimals") {
        if *kind != Kind::Float {
            panic!("'format.decimals' can only be used with float properties ({})", owner);
        }
        result.push_str(&format!(".decimals({})", parse_u8(decimals, "decimals", owner)));
    }
    if let Some(prefix) = get("prefix") {
        result.push_str(&format!(".prefix(\"{prefix}\")"));
    }
    if let Some(suffix) = get("suffix") {
        result.push_str(&format!(".suffix(\"{suffix}\")"));
    }
    result
}

fn escape_byte(c: char) -> String {
    match c {
        '\'' => "\\'".to_string(),
        '\\' => "\\\\".to_string(),
        _ => c.to_string(),
    }
}

fn build_range(attributes: &HashMap<String, String>, kind: &Kind, known: Option<KnownType>, owner: &str) -> (String, String) {
    let min = attributes.get("min");
    let max = attributes.get("max");
    if !kind.is_number() {
        if min.is_some() || max.is_some() {
            panic!("'min' and 'max' can only be used with integer, unsigned or float properties ({})", owner);
        }
        return (String::new(), String::new());
    }
    let (default_min, default_max) = match known {
        Some(k) => (k.min_expr, k.max_expr),
        None => match kind {
            Kind::Integer => ("i64::MIN", "i64::MAX"),
            Kind::Unsigned => ("0", "u64::MAX"),
            _ => ("f64::NEG_INFINITY", "f64::INFINITY"),
        },
    };
    if *kind == Kind::Float {
        let parse = |value: &String, key: &str| -> f64 {
            value
                .parse::<f64>()
                .unwrap_or_else(|_| panic!("Invalid value '{}' for '{}' of {} (expected a number)", value, key, owner))
        };
        let lo = min.map(|v| parse(v, "min"));
        let hi = max.map(|v| parse(v, "max"));
        if let (Some(lo), Some(hi)) = (lo, hi) {
            if lo > hi {
                panic!("'min' ({}) is greater than 'max' ({}) for {}", lo, hi, owner);
            }
        }
        let expr = |value: Option<&String>, default: &str| value.map(|v| format!("({v}f64)")).unwrap_or_else(|| default.to_string());
        return (expr(min, default_min), expr(max, default_max));
    }
    let (lowest, highest) = match (known, kind) {
        (Some(k), _) => (k.min, k.max),
        (None, Kind::Integer) => (i64::MIN as i128, i64::MAX as i128),
        _ => (0, u64::MAX as i128),
    };
    let parse = |value: &String, key: &str| -> i128 {
        let number = value
            .replace('_', "")
            .parse::<i128>()
            .unwrap_or_else(|_| panic!("Invalid value '{}' for '{}' of {} (expected an integer number)", value, key, owner));
        if number < lowest || number > highest {
            panic!("Value {} for '{}' of {} is outside the range of its type ({} to {})", number, key, owner, lowest, highest);
        }
        number
    };
    let lo = min.map(|v| parse(v, "min"));
    let hi = max.map(|v| parse(v, "max"));
    if let (Some(lo), Some(hi)) = (lo, hi) {
        if lo > hi {
            panic!("'min' ({}) is greater than 'max' ({}) for {}", lo, hi, owner);
        }
    }
    let suffix = if *kind == Kind::Integer { "i64" } else { "u64" };
    let expr = |value: Option<i128>, default: &str| value.map(|v| format!("({v}{suffix})")).unwrap_or_else(|| default.to_string());
    (expr(lo, default_min), expr(hi, default_max))
}

fn field_property(name: &str, ty: &str, attributes: &HashMap<String, String>) -> Property {
    let owner = format!("field '{name}'");
    check_keys(attributes, &owner);
    let (optional, inner) = split_option(ty);
    let known = KnownType::from(inner);
    let kind = match (parse_kind(attributes, Some(inner), &owner), known) {
        (Some(kind), Some(k)) => {
            if !k.accepts(&kind) {
                panic!(
                    "Field '{}' is of type '{}' but its property type is '{}'. Use `type: {}` or remove the 'type' parameter.",
                    name,
                    inner,
                    kind.label(),
                    k.default_kind().label()
                );
            }
            kind
        }
        (Some(kind), None) => kind,
        (None, Some(k)) => k.default_kind(),
        (None, None) => panic!(
            "Can not determine the property type of field '{}' (type '{}'). Add a `type: ...` parameter (for example `type: enum` for a type that implements PropertyEnum).",
            name, inner
        ),
    };
    let readonly = parse_bool(attributes, "readonly", &owner);
    let get = attributes.get("get").cloned();
    let set = attributes.get("set").cloned();
    if get.is_some() && set.is_none() && !readonly {
        panic!("Field '{}' has a 'get' method but no 'set' method. Add a 'set' method or make it `readonly`.", name);
    }
    if readonly && set.is_some() {
        panic!("Field '{}' is `readonly` and has a 'set' method. Use only one of them.", name);
    }
    if kind == Kind::Custom && known.is_none_or(|k| k.kind != KnownKind::String) && (get.is_none() || (set.is_none() && !readonly)) {
        panic!(
            "Field '{}' of type '{}' uses `type: custom` and needs a 'get' method (returning a String or &str) and a 'set' method (receiving a &str) to convert it.",
            name, inner
        );
    }
    let format = build_format(attributes, &kind, &owner);
    let (min, max) = build_range(attributes, &kind, if kind.is_number() { known } else { None }, &owner);
    Property {
        const_name: const_name(name.trim_start_matches("r#")),
        name: attributes.get("name").cloned().unwrap_or_else(|| readable_name(name)),
        group: attributes.get("group").cloned().unwrap_or_else(|| "General".to_string()),
        kind,
        optional,
        readonly,
        source: Source::Field(name.to_string()),
        get,
        set,
        format,
        min,
        max,
    }
}

fn computed_property(attributes: &HashMap<String, String>, index: usize) -> Property {
    let label = attributes.get("name").cloned();
    let owner = match &label {
        Some(n) => format!("property '{n}'"),
        None => format!("struct property #{}", index + 1),
    };
    check_keys(attributes, &owner);
    let name = label.unwrap_or_else(|| panic!("The {} needs a 'name' parameter (it has no field to take the name from)", owner));
    let kind = parse_kind(attributes, None, &owner)
        .unwrap_or_else(|| panic!("The {} needs a 'type' parameter (it has no field to take the type from)", owner));
    let get = attributes
        .get("get")
        .cloned()
        .unwrap_or_else(|| panic!("The {} needs a 'get' method (it has no field to read the value from)", owner));
    let set = attributes.get("set").cloned();
    let readonly = parse_bool(attributes, "readonly", &owner);
    if readonly && set.is_some() {
        panic!("The {} is `readonly` and has a 'set' method. Use only one of them.", owner);
    }
    let format = build_format(attributes, &kind, &owner);
    let (min, max) = build_range(attributes, &kind, None, &owner);
    Property {
        const_name: const_name(&name),
        group: attributes.get("group").cloned().unwrap_or_else(|| "General".to_string()),
        readonly: readonly || set.is_none(),
        name,
        kind,
        optional: false,
        source: Source::Computed,
        get: Some(get),
        set,
        format,
        min,
        max,
    }
}

fn kind_expr(p: &Property) -> String {
    match &p.kind {
        Kind::Bool => "propertygrid::PropertyKind::Bool".to_string(),
        Kind::String => "propertygrid::PropertyKind::String".to_string(),
        Kind::Password => "propertygrid::PropertyKind::Password".to_string(),
        Kind::Custom => "propertygrid::PropertyKind::Custom".to_string(),
        Kind::Char => "propertygrid::PropertyKind::Char".to_string(),
        Kind::Color => "propertygrid::PropertyKind::Color".to_string(),
        Kind::Key => "propertygrid::PropertyKind::Key".to_string(),
        Kind::Size => "propertygrid::PropertyKind::Size".to_string(),
        Kind::Point => "propertygrid::PropertyKind::Point".to_string(),
        Kind::Rect => "propertygrid::PropertyKind::Rectangle".to_string(),
        Kind::Rating(n) => format!("propertygrid::PropertyKind::Rating({n})"),
        Kind::Enum(ty) => format!("propertygrid::PropertyKind::Enum(<{ty} as propertygrid::PropertyEnum>::NAMES)"),
        Kind::Flags(ty) => format!("propertygrid::PropertyKind::Flags(<{ty} as propertygrid::PropertyFlags>::NAMES)"),
        Kind::Integer => format!("propertygrid::PropertyKind::Integer {{ format: {}, min: {}, max: {} }}", p.format, p.min, p.max),
        Kind::Unsigned => format!("propertygrid::PropertyKind::Unsigned {{ format: {}, min: {}, max: {} }}", p.format, p.min, p.max),
        Kind::Float => format!("propertygrid::PropertyKind::Float {{ format: {}, min: {}, max: {} }}", p.format, p.min, p.max),
    }
}

fn get_expr(p: &Property) -> String {
    let source = match (&p.get, &p.source) {
        (Some(method), _) => format!("self.{method}()"),
        (None, Source::Field(field)) => format!("self.{field}"),
        (None, Source::Computed) => unreachable!(),
    };
    let method = p.kind.builder_method();
    if p.optional {
        let value = match &p.kind {
            Kind::String | Kind::Password | Kind::Custom => format!("{source}.as_deref()"),
            Kind::Enum(_) => format!("{source}.map(|v| propertygrid::PropertyEnum::to_index(&v))"),
            Kind::Flags(_) => format!("{source}.map(|v| propertygrid::PropertyFlags::to_u64(&v))"),
            Kind::Rating(_) => format!("{source}.map(|v| ::core::convert::TryFrom::try_from(v).unwrap_or(u8::MAX))"),
            _ => source,
        };
        format!("builder.optional_{method}({value})")
    } else {
        let value = match &p.kind {
            Kind::String | Kind::Password | Kind::Custom => format!("::core::convert::AsRef::<str>::as_ref(&{source})"),
            Kind::Enum(_) => format!("propertygrid::PropertyEnum::to_index(&{source})"),
            Kind::Flags(_) => format!("propertygrid::PropertyFlags::to_u64(&{source})"),
            Kind::Rating(_) => format!("::core::convert::TryFrom::try_from({source}).unwrap_or(u8::MAX)"),
            _ => source,
        };
        format!("builder.{method}({value})")
    }
}

fn convert_expr(p: &Property) -> String {
    let name = &p.name;
    match &p.kind {
        Kind::Integer | Kind::Unsigned | Kind::Rating(_) => {
            format!("::core::convert::TryFrom::try_from(v).map_err(|_| String::from(\"{name}: value out of range\"))?")
        }
        Kind::Float => "v as _".to_string(),
        Kind::Enum(_) => format!("propertygrid::PropertyEnum::from_index(v).ok_or_else(|| String::from(\"{name}: invalid value\"))?"),
        Kind::Flags(_) => format!("propertygrid::PropertyFlags::from_u64(v).ok_or_else(|| String::from(\"{name}: invalid combination\"))?"),
        _ => "v".to_string(),
    }
}

fn set_arm(p: &Property) -> String {
    let name = &p.name;
    if p.readonly {
        return format!("Self::{} => Err(String::from(\"{name} is read-only\")),\n", p.const_name);
    }
    let variant = p.kind.value_variant();
    let convert = convert_expr(p);
    let (store, store_none) = match (&p.set, &p.source) {
        (Some(method), _) => {
            let value = if p.optional { format!("Some({convert})") } else { convert };
            (
                format!("propertygrid::PropertySetResult::into_result(self.{method}({value}))"),
                format!("propertygrid::PropertySetResult::into_result(self.{method}(None))"),
            )
        }
        (None, Source::Field(field)) => {
            let store = match (&p.kind, p.optional) {
                (kind, false) if kind.is_text() => format!("{{ self.{field}.clear(); self.{field}.push_str(v); Ok(()) }}"),
                (kind, true) if kind.is_text() => format!(
                    "{{ match &mut self.{field} {{ Some(s) => {{ s.clear(); s.push_str(v); }} None => self.{field} = Some(String::from(v)), }} Ok(()) }}"
                ),
                (_, false) => format!("{{ self.{field} = {convert}; Ok(()) }}"),
                (_, true) => format!("{{ self.{field} = Some({convert}); Ok(()) }}"),
            };
            (store, format!("{{ self.{field} = None; Ok(()) }}"))
        }
        (None, Source::Computed) => unreachable!(),
    };
    let none_arm = if p.optional {
        format!("propertygrid::ValueRef::None => {store_none},\n")
    } else {
        String::new()
    };
    format!(
        "Self::{} => match value.as_ref() {{\npropertygrid::ValueRef::{variant}(v) => {store},\n{none_arm}_ => Err(String::from(\"{name}: unexpected value\")),\n}},\n",
        p.const_name
    )
}

static TEMPLATE: &str = r#"
impl $(NAME) {
$(CONSTANTS)
}

impl propertygrid::Properties for $(NAME) {
    fn descriptors(&self) -> &'static [propertygrid::PropertyDescriptor] {
        static DESCRIPTORS: [propertygrid::PropertyDescriptor; $(COUNT)] = [
$(DESCRIPTORS)
        ];
        &DESCRIPTORS
    }

    #[allow(unused_variables)]
    fn get<'a>(&self, id: propertygrid::PropertyId, builder: propertygrid::PropertyValueBuilder<'a>) -> Option<propertygrid::PropertyValue<'a>> {
        match id {
$(GET_ARMS)
            _ => None,
        }
    }

    #[allow(unused_variables)]
    fn set(&mut self, id: propertygrid::PropertyId, value: propertygrid::PropertyValue<'_>) -> Result<(), String> {
        match id {
$(SET_ARMS)
            _ => Err(String::from("Unknown property")),
        }
    }
}
"#;

fn build_properties_code(st: &Structure) -> TokenStream {
    if !st._generics.is_empty() {
        panic!("Properties can not be derived for structures with generics or lifetimes ('{}')", st.name);
    }
    let mut properties = Vec::new();
    for field in st.fields.iter() {
        if let Some(attributes) = property_attributes(&field.attributes) {
            properties.push(field_property(&field.name, &field.ty, &attributes));
        }
    }
    let mut computed_index = 0;
    for attribute in st.attributes.iter() {
        if let Some(attributes) = property_attributes(attribute) {
            properties.push(computed_property(&attributes, computed_index));
            computed_index += 1;
        }
    }
    let mut seen: HashMap<String, String> = HashMap::new();
    for p in properties.iter() {
        if let Some(other) = seen.insert(p.const_name.clone(), p.name.clone()) {
            panic!(
                "Properties '{}' and '{}' of '{}' produce the same constant '{}'. Rename one of them.",
                other, p.name, st.name, p.const_name
            );
        }
    }
    let mut constants = String::new();
    let mut descriptors = String::new();
    let mut get_arms = String::new();
    let mut set_arms = String::new();
    for (index, p) in properties.iter().enumerate() {
        constants.push_str(&format!(
            "    pub const {}: propertygrid::PropertyId = propertygrid::PropertyId::new({index});\n",
            p.const_name
        ));
        let optional = if p.optional { ".optional()" } else { "" };
        descriptors.push_str(&format!(
            "propertygrid::PropertyDescriptor::new(propertygrid::PropertyId::new({index}), \"{}\", \"{}\", {}, {}){optional},\n",
            p.group,
            p.name,
            kind_expr(p),
            p.readonly
        ));
        get_arms.push_str(&format!("Self::{} => Some({}),\n", p.const_name, get_expr(p)));
        set_arms.push_str(&set_arm(p));
    }
    let output = TEMPLATE
        .replace("$(NAME)", &st.name)
        .replace("$(CONSTANTS)", &constants)
        .replace("$(COUNT)", &properties.len().to_string())
        .replace("$(DESCRIPTORS)", &descriptors)
        .replace("$(GET_ARMS)", &get_arms)
        .replace("$(SET_ARMS)", &set_arms);
    TokenStream::from_str(&output).expect("Failed to convert Properties derived definition to token stream")
}

pub fn derive(input: TokenStream) -> TokenStream {
    match Structure::from(input) {
        Ok(st) => build_properties_code(&st),
        Err(err) => panic!("Fail to derive Properties for structure: {}", err),
    }
}
