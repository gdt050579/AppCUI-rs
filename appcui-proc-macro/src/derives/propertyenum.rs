use super::enumeration::Enum;
use super::enumeration::EnumVariant;
use proc_macro::*;
use std::str::FromStr;

static TEMPLATE: &str = r#"
impl propertygrid::PropertyEnum for $(ENUM_NAME) {
    const NAMES: &'static [&'static str] = &[$(NAMES)];

    fn to_index(&self) -> u32 {
        match self {
            $(TO_INDEX_MATCH)
        }
    }

    fn from_index(index: u32) -> Option<Self> {
        match index {
            $(FROM_INDEX_MATCH)
            _ => None,
        }
    }
}
"#;

fn variant_name(variant: &EnumVariant) -> &str {
    let mut name: Option<&String> = None;
    for (attr_name, value) in variant.attributes.iter() {
        if let Some(key) = attr_name.strip_prefix("Property.") {
            match key.trim() {
                "name" | "Name" | "N" | "n" => {
                    if name.is_some() {
                        panic!("Duplicate 'name' attributes found for variant '{}'. Use only one!", variant.name);
                    }
                    name = Some(value);
                }
                _ => panic!(
                    "Unknown attribute: '{}' for variant '{}'. The only available attribute is 'name'.",
                    key, variant.name
                ),
            }
        }
    }
    name.unwrap_or(&variant.name)
}

fn build_propertyenum_code(en: &Enum) -> TokenStream {
    if en.variants.is_empty() {
        panic!("Enum '{}' has no variants. A PropertyEnum needs at least one variant!", en.name);
    }
    let mut names = String::new();
    let mut to_index_match = String::new();
    let mut from_index_match = String::new();
    let mut used: Vec<&str> = Vec::with_capacity(en.variants.len());
    for (index, variant) in en.variants.iter().enumerate() {
        if variant.fields.is_some() {
            panic!(
                "Variant '{}' of enum '{}' has fields. A PropertyEnum can only have variants without fields!",
                variant.name, en.name
            );
        }
        let name = variant_name(variant);
        if name.is_empty() {
            panic!("Variant '{}' of enum '{}' has an empty name!", variant.name, en.name);
        }
        if used.contains(&name) {
            panic!("Name '{}' is used by more than one variant of enum '{}'. Names must be unique!", name, en.name);
        }
        used.push(name);
        names.push_str(&format!("\"{}\", ", name));
        to_index_match.push_str(&format!("Self::{} => {},\n", variant.name, index));
        from_index_match.push_str(&format!("{} => Some(Self::{}),\n", index, variant.name));
    }
    let output = TEMPLATE
        .replace("$(ENUM_NAME)", &en.name)
        .replace("$(NAMES)", &names)
        .replace("$(TO_INDEX_MATCH)", &to_index_match)
        .replace("$(FROM_INDEX_MATCH)", &from_index_match);
    TokenStream::from_str(&output).expect("Failed to convert PropertyEnum derived definition to token stream")
}

pub fn derive(input: TokenStream) -> TokenStream {
    match Enum::from(input) {
        Ok(en) => build_propertyenum_code(&en),
        Err(err) => panic!("Fail to derive PropertyEnum for enum: {}", err),
    }
}
