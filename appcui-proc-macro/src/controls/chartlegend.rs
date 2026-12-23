use super::control_builder::ControlBuilder;
use crate::bar::parse_bar_attr;
use crate::parameter_parser::*;
use proc_macro::*;

static ARRANGEMENTS: &[(&str, &str)] = &[("Row", "row"), ("Column", "column"), ("Grid", "grid")];

static ENTRY_POSITIONAL: &[PositionalParameter] = &[PositionalParameter::new("label", ParamType::String)];
static ENTRY_NAMED: &[NamedParameter] = &[
    NamedParameter::new("label", "label", ParamType::String),
    NamedParameter::new("text", "label", ParamType::String),
    NamedParameter::new("caption", "label", ParamType::String),
    NamedParameter::new("marker", "marker", ParamType::String),
    NamedParameter::new("symbol", "marker", ParamType::String),
    NamedParameter::new("attr", "attr", ParamType::String),
    NamedParameter::new("attribute", "attr", ParamType::String),
    NamedParameter::new("charattr", "attr", ParamType::String),
    NamedParameter::new("color", "attr", ParamType::String),
    NamedParameter::new("description", "description", ParamType::String),
    NamedParameter::new("desc", "description", ParamType::String),
    NamedParameter::new("tooltip", "description", ParamType::String),
];

static POSILITIONAL_PARAMETERS: &[PositionalParameter] = &[];
static NAMED_PARAMETERS: &[NamedParameter] = &[
    NamedParameter::new("entries", "entries", ParamType::List),
    NamedParameter::new("items", "entries", ParamType::List),
    NamedParameter::new("arrangement", "arrangement", ParamType::String),
    NamedParameter::new("text-attr", "text-attr", ParamType::String),
    NamedParameter::new("text-color", "text-attr", ParamType::String),
];

pub(crate) fn create(input: TokenStream) -> TokenStream {
    let mut cb = ControlBuilder::new("chartlegend", input, POSILITIONAL_PARAMETERS, NAMED_PARAMETERS, true);
    cb.init_control("ChartLegend::new");
    cb.add_layout();
    let arrangement = cb.get_value("arrangement").map_or(String::from("Row"), parse_arrangement);
    cb.add(&format!(", chartlegend::Arrangement::{arrangement}"));
    cb.finish_control_initialization();
    cb.call_method_with_value_parser("set_text_attr", "text-attr", |value| format!("Some({})", parse_attr(value)));
    let str_repr = String::from(cb.get_string_representation());
    if let Some(list) = cb.get_list("entries") {
        let entries: Vec<String> = list.iter_mut().map(|item| parse_entry(item, &str_repr)).collect();
        cb.add_line(&format!(
            "control.add_entries([{}] as [chartlegend::Entry; {}]);",
            entries.join(","),
            entries.len()
        ));
    }
    cb.add_basecontrol_operations();
    cb.into()
}

fn parse_arrangement(repr: &str) -> String {
    let fncall = crate::fncall::FnCall::new(repr.trim());
    let name = fncall.as_ref().and_then(|f| f.match_name(ARRANGEMENTS));
    match (name, fncall) {
        (Some("Grid"), Some(f)) if f.params_count() == 1 => {
            if let Ok(columns @ 1..) = f.param(0).unwrap().trim().parse::<u16>() {
                return format!("Grid({columns})");
            }
        }
        (Some(name), Some(f)) if (name != "Grid") && (f.params_count() == 0) => return String::from(name),
        _ => {}
    }
    panic!("Invalid arrangement: {repr} - expected Row, Column or Grid(number of columns), for example Grid(3) !");
}

fn parse_attr(value: &mut Value) -> String {
    let repr = value.get_string().to_string();
    match value.get_dict() {
        Some(d) => crate::chars::builder::create_attr_from_dict(&repr, d),
        None => parse_bar_attr(&repr, "attr"),
    }
}

fn parse_entry(item: &mut Value, param_list: &str) -> String {
    if item.is_list() {
        panic!("Invalid entry - an entry must be a label or a dictionary {{label, marker: '▓▓', color: red, description: 'text'}} !");
    }
    let Some(dict) = item.get_dict() else {
        return format!("chartlegend::EntryBuilder::new({:?}).build()", item.get_string());
    };
    dict.validate_positional_parameters(param_list, ENTRY_POSITIONAL).unwrap();
    dict.validate_named_parameters(param_list, ENTRY_NAMED).unwrap();
    dict.check_unkwnon_params(param_list, ENTRY_POSITIONAL, ENTRY_NAMED, None).unwrap();
    let Some(label) = dict.get("label") else {
        panic!("Invalid entry - missing 'label' ! Expected {{label, marker: '▓▓', color: red, description: 'text'}}");
    };
    let mut code = format!("chartlegend::EntryBuilder::new({:?})", label.get_string());
    for name in ["marker", "description"] {
        if let Some(value) = dict.get(name) {
            code.push_str(&format!(".{name}({:?})", value.get_string()));
        }
    }
    if let Some(value) = dict.get_mut("attr") {
        code.push_str(&format!(".attr({})", parse_attr(value)));
    }
    code.push_str(".build()");
    code
}
