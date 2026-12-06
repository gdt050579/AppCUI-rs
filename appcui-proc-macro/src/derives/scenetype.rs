use super::enumeration::Enum;
use core::panic;
use proc_macro::*;
use std::str::FromStr;
use std::fmt::Write;

static TEMPLATE: &str = r#"
impl SceneType for $(ENUM_NAME) {
    const COUNT: usize = $(COUNT);

    fn index(&self) -> usize {
        match self {
            $(INDEX_MATCH)
        }
    }

    fn name(&self) -> &'static str {
        match self {
            $(NAME_MATCH)
            _ => "$(ENUM_NAME)",
        }
    }

    fn from_index(index: usize) -> Option<Self> {
        match index {
            $(FROM_INDEX_MATCH)
            _ => None,
        }
    }
}
"#;

fn build_scenetype_code(en: &Enum) -> TokenStream {
    let count = en.variants.len();
    let mut index_match = String::new();
    let mut from_index_match = String::new();
    let mut name_match = String::new();

    for (i, variant) in en.variants.iter().enumerate() {
        writeln!(index_match, "\t\tSelf::{} => {},", variant.name, i).unwrap();
        writeln!(name_match, "\t\tSelf::{} => \"{}\",", variant.name, variant.name).unwrap();
        writeln!(from_index_match, "\t\t{} => Some(Self::{}),", i, variant.name).unwrap();
    }
    
    let output = TEMPLATE
        .replace("$(ENUM_NAME)", &en.name)
        .replace("$(COUNT)", &count.to_string())
        .replace("$(INDEX_MATCH)", &index_match)
        .replace("$(NAME_MATCH)", &name_match)
        .replace("$(FROM_INDEX_MATCH)", &from_index_match);

    TokenStream::from_str(&output)
        .expect("Failed to convert enumselector derived definition to token stream")
}

pub fn derive(input: TokenStream) -> TokenStream {
    match Enum::from(input) {
        Ok(en) => build_scenetype_code(&en),
        Err(err) => panic!("Fail to derive EnumSelector for enum: {}", err),
    }
}
