use super::control_builder::ControlBuilder;
use crate::parameter_parser::*;
use proc_macro::*;

static FLAGS: FlagsSignature = FlagsSignature::new(&["ScrollBars", "SearchBar"]);

static POSILITIONAL_PARAMETERS: &[PositionalParameter] = &[];
static NAMED_PARAMETERS: &[NamedParameter] = &[NamedParameter::new("flags", "flags", ParamType::Flags)];

pub(crate) fn create(input: TokenStream) -> TokenStream {
    let mut cb = ControlBuilder::new("propertygrid", input, POSILITIONAL_PARAMETERS, NAMED_PARAMETERS, true);
    cb.init_control("PropertyGrid::new");
    cb.add_layout();
    cb.add_flags_parameter("flags", "propertygrid::Flags", &FLAGS);
    cb.finish_control_initialization();
    cb.add_basecontrol_operations();
    cb.into()
}
