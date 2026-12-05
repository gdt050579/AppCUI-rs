use super::control_builder::ControlBuilder;
use crate::parameter_parser::*;
use proc_macro::*;

static TYPES: FlagsSignature = FlagsSignature::new(&["Stars", "Circles", "Asterix", "Hearts"]);
static FLAGS: FlagsSignature = FlagsSignature::new(&["ShowValue", "Spaced", "ReadOnly"]);

static NAMED_PARAMETERS: &[NamedParameter] = &[
    NamedParameter::new("value", "value", ParamType::String),
    NamedParameter::new("v", "value", ParamType::String),
    NamedParameter::new("max", "max", ParamType::String),
    NamedParameter::new("count", "max", ParamType::String),
    NamedParameter::new("type", "type", ParamType::String),
    NamedParameter::new("flags", "flags", ParamType::Flags),
];

pub(crate) fn create(input: TokenStream) -> TokenStream {
    let mut cb = ControlBuilder::new("rating", input, &[], NAMED_PARAMETERS, true);
    cb.init_control("Rating::with_type");
    if cb.get_value("value").is_some() {
        cb.add_param_value("value");
    } else {
        cb.add("0");
    }
    cb.add(",");
    if cb.get_value("max").is_some() {
        cb.add_param_value("max");
    } else {
        cb.add("5");
    }
    cb.add_layout();
    cb.add_enum_parameter("type", "rating::Type", &TYPES, Some("Stars"));
    cb.add_flags_parameter("flags", "rating::Flags", &FLAGS);
    cb.finish_control_initialization();
    cb.add_basecontrol_operations();
    cb.into()
}
