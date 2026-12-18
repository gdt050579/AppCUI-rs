use super::control_builder::ControlBuilder;
use super::linechart::parse_scale;
use crate::bar::{parse_bar_attr, validate_bar_number};
use crate::parameter_parser::*;
use proc_macro::*;

static FLAGS: FlagsSignature = FlagsSignature::new(&["ShowValue"]);

static POSILITIONAL_PARAMETERS: &[PositionalParameter] = &[PositionalParameter::new("type", ParamType::String)];
static NAMED_PARAMETERS: &[NamedParameter] = &[
    NamedParameter::new("type", "type", ParamType::String),
    NamedParameter::new("class", "type", ParamType::String),
    // data
    NamedParameter::new("values", "values", ParamType::List),
    NamedParameter::new("data", "values", ParamType::List),
    NamedParameter::new("capacity", "capacity", ParamType::Integer),
    // scale
    NamedParameter::new("scale", "scale", ParamType::String),
    NamedParameter::new("style", "style", ParamType::String),
    NamedParameter::new("displayed-value", "displayed-value", ParamType::String),
    NamedParameter::new("displayedvalue", "displayed-value", ParamType::String),
    // value text
    NamedParameter::new("numeric-format", "numeric-format", ParamType::String),
    NamedParameter::new("nf", "numeric-format", ParamType::String),
    NamedParameter::new("value-width", "value-width", ParamType::Integer),
    NamedParameter::new("vw", "value-width", ParamType::Integer),
    // extra
    NamedParameter::new("attr", "attr", ParamType::String),
    NamedParameter::new("color", "attr", ParamType::String),
    NamedParameter::new("flags", "flags", ParamType::Flags),
];

pub(crate) fn create(input: TokenStream) -> TokenStream {
    let mut cb = ControlBuilder::new("sparkline", input, POSILITIONAL_PARAMETERS, NAMED_PARAMETERS, true);
    cb.init_control_with_template("Sparkline", "new", "type");
    cb.add_layout();
    cb.add_flags_parameter("flags", "sparkline::Flags", &FLAGS);
    cb.finish_control_initialization();
    cb.call_method_with_integer_parameter_and_range("set_capacity", "capacity", 1, i32::MAX);
    // same syntax (and the same BarScale type) as linechart!
    cb.call_method_with_string_parameter_parser("set_scale", "scale", parse_scale);
    cb.call_method_with_string_parameter_parser("set_type", "style", parse_style);
    cb.call_method_with_string_parameter_parser("set_displayed_value", "displayed-value", parse_displayed_value);
    cb.call_method_with_integer_parameter_and_range("set_value_width", "value-width", 0, 255);
    if cb.has_parameter("numeric-format") {
        let str_repr = String::from(cb.get_string_representation());
        let format = if let Some(d) = cb.get_dict("numeric-format") {
            crate::numericformat::builder::create_from_dict(&str_repr, d)
        } else if let Some(v) = cb.get_value("numeric-format") {
            let mut parsed = crate::parameter_parser::parse(v).unwrap_or_else(|e| {
                panic!("Invalid numeric-format: {v} !{e:?}");
            });
            crate::numericformat::builder::create_from_dict(v, &mut parsed)
        } else {
            panic!("Invalid numeric-format ! Expected a number format (e.g. 'dec', 'hex, prefix: 0x' or '{{dec, group: 3}}')");
        };
        cb.add_line(&format!("control.set_number_format({format});"));
    }
    if cb.has_parameter("attr") {
        let str_repr = String::from(cb.get_string_representation());
        let attr = if let Some(d) = cb.get_dict("attr") {
            crate::chars::builder::create_attr_from_dict(&str_repr, d)
        } else {
            parse_bar_attr(cb.get_value("attr").unwrap_or_default(), "attr")
        };
        cb.add_line(&format!("control.set_attr(Some({attr}));"));
    }
    // the values are added last: the capacity must already be set
    if let Some(list) = cb.get_list("values") {
        let values = parse_values(list);
        cb.add_line(&format!("control.set_values({values});"));
    }
    cb.add_basecontrol_operations();
    cb.into()
}

pub(super) fn parse_style(text: &str) -> String {
    let name = text.trim();
    match name.to_ascii_lowercase().as_str() {
        "block" => "sparkline::Type::Block".to_string(),
        "braille" => "sparkline::Type::Braille".to_string(),
        "heatmap" | "heat-map" => "sparkline::Type::HeatMap".to_string(),
        _ => panic!("Invalid style: {name}. Available styles are: Block, Braille, HeatMap"),
    }
}

pub(super) fn parse_displayed_value(text: &str) -> String {
    let name = text.trim();
    match name.to_ascii_lowercase().as_str() {
        "last" => "sparkline::DisplayedValue::Last".to_string(),
        "visibleaverage" | "visible-average" => "sparkline::DisplayedValue::VisibleAverage".to_string(),
        "average" => "sparkline::DisplayedValue::Average".to_string(),
        _ => panic!("Invalid displayed value: {name}. Available displayed values are: Last, VisibleAverage, Average"),
    }
}

fn parse_values(list: &mut [Value]) -> String {
    let values: Vec<String> = list
        .iter_mut()
        .map(|item| {
            assert!(!item.is_list() && !item.is_dict(), "Invalid values format - every value must be a number, for example values: [10, 20, 15] !");
            let value = item.get_string();
            validate_bar_number(value);
            value.to_string()
        })
        .collect();
    format!("[{}]", values.join(","))
}

#[cfg(test)]
mod tests {
    use super::{parse_displayed_value, parse_scale, parse_style};

    #[test]
    fn check_scale() {
        for (text, expected) in [
            ("FitData", "FitData"),
            ("fit", "FitData"),
            ("FromZero", "FromZero"),
            ("zero", "FromZero"),
            ("Fixed(0,100)", "Fixed { min: 0, max: 100 }"),
            ("fix(-1.5, 2.5)", "Fixed { min: -1.5, max: 2.5 }"),
            ("FromZeroMinRange(0,100)", "FromZeroMinRange { min: 0, max: 100 }"),
            ("zero-min-range(0,100)", "FromZeroMinRange { min: 0, max: 100 }"),
        ] {
            assert_eq!(parse_scale(text), format!("linechart::BarScale::{expected}"), "for scale: {text}");
        }
    }

    #[test]
    #[should_panic(expected = "Invalid scale: Percentage")]
    fn check_scale_unknown_name() {
        parse_scale("Percentage");
    }

    #[test]
    #[should_panic(expected = "expecting 2 parameters (min,max)")]
    fn check_scale_missing_limit() {
        parse_scale("Fixed(10)");
    }

    #[test]
    #[should_panic(expected = "expecting a valid number for max but got abc")]
    fn check_scale_invalid_limit() {
        parse_scale("Fixed(0,abc)");
    }

    #[test]
    fn check_style() {
        assert_eq!(parse_style("Block"), "sparkline::Type::Block");
        assert_eq!(parse_style("block"), "sparkline::Type::Block");
        assert_eq!(parse_style(" Braille "), "sparkline::Type::Braille");
        assert_eq!(parse_style("HeatMap"), "sparkline::Type::HeatMap");
        assert_eq!(parse_style("heat-map"), "sparkline::Type::HeatMap");
    }

    #[test]
    #[should_panic(expected = "Invalid style: Dots")]
    fn check_style_unknown_name() {
        parse_style("Dots");
    }

    #[test]
    fn check_displayed_value() {
        assert_eq!(parse_displayed_value("Last"), "sparkline::DisplayedValue::Last");
        assert_eq!(parse_displayed_value(" visible-average "), "sparkline::DisplayedValue::VisibleAverage");
        assert_eq!(parse_displayed_value("Average"), "sparkline::DisplayedValue::Average");
    }

    #[test]
    #[should_panic(expected = "Invalid displayed value: Median")]
    fn check_displayed_value_unknown_name() {
        parse_displayed_value("Median");
    }
}
