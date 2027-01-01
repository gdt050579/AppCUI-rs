use super::control_builder::ControlBuilder;
use crate::parameter_parser::*;
use proc_macro::*;

static FLAGS: FlagsSignature = FlagsSignature::new(&[
    "ScrollBars",
    "CheckBoxes",
    "HighlightSelectedItemWhenInactive",
    "WordWrap",
    "MultiLine",
    "SmallIcons",
    "LargeIcons",
    "AutoScroll",
]);

static POSILITIONAL_PARAMETERS: &[PositionalParameter] = &[];
static NAMED_PARAMETERS: &[NamedParameter] = &[
    NamedParameter::new("count", "count", ParamType::Integer),
    NamedParameter::new("c", "count", ParamType::Integer),
    NamedParameter::new("flags", "flags", ParamType::Flags),
    NamedParameter::new("selected_index", "index", ParamType::Integer),
    NamedParameter::new("index", "index", ParamType::Integer),
    NamedParameter::new("empty-message", "em", ParamType::String),
    NamedParameter::new("em", "em", ParamType::String),
    NamedParameter::new("max-item-height", "mih", ParamType::Integer),
    NamedParameter::new("mih", "mih", ParamType::Integer),
    NamedParameter::new("loading-text", "lt", ParamType::String),
    NamedParameter::new("lt", "lt", ParamType::String),
    NamedParameter::new("error-text", "et", ParamType::String),
    NamedParameter::new("et", "et", ParamType::String),
];

pub(crate) fn create(input: TokenStream) -> TokenStream {
    let mut cb = ControlBuilder::new("virtuallistbox", input, POSILITIONAL_PARAMETERS, NAMED_PARAMETERS, true);
    let count = if cb.has_parameter("count") {
        let value = cb.get_i32("count").expect("Parameter `count` in virtuallistbox must be an integer !");
        if value < 0 {
            panic!("Parameter `count` in virtuallistbox can not be a negative number (found {value}) !");
        }
        value
    } else {
        0
    };
    cb.init_control("VirtualListBox::new");
    cb.add(&format!("{count}usize"));
    cb.add_layout();
    cb.add_flags_parameter("flags", "virtuallistbox::Flags", &FLAGS);
    cb.finish_control_initialization();
    cb.call_method_with_integer_parameter_and_range("set_current_item", "index", 0, i32::MAX);
    cb.call_method_with_integer_parameter_and_range("set_max_item_height", "mih", 1, 255);
    cb.call_method_with_string_parameter("set_empty_message", "em");
    cb.call_method_with_string_parameter("set_loading_text", "lt");
    cb.call_method_with_string_parameter("set_error_text", "et");
    cb.add_basecontrol_operations();
    cb.into()
}
