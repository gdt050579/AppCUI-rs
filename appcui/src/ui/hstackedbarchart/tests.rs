use crate::prelude::*;
use std::ops::DerefMut;
use crate::ui::hstackedbarchart::{BarsStack, BarsStackBuilder, StackBarBuilder, StackBarDrawMode, StackBarScale, YAxisLabelMode};
use super::YAxisLabelFormat;
use crate::ui::components::BarFillType;

fn in_app(f: impl FnOnce() + 'static) {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xC887F274FA2B5C69)
    ";
    App::new()
        .size(Size::new(30, 10))
        .debug_script(script)
        .window(move || {
            f();
            window!("Test,d:f")
        })
        .run()
        .unwrap();
}

fn new_chart() -> HStackedBarChart<i32> {
    HStackedBarChart::<i32>::new(layout!("x:1,y:1,w:10,h:5"), hstackedbarchart::Flags::None)
}

fn values_of(stack: &BarsStack<i32>) -> Vec<i32> {
    (0..stack.count()).map(|i| stack.get(i).unwrap().value()).collect()
}

fn rect() -> StackBarDrawMode {
    StackBarDrawMode::Rectangle(LineType::Single)
}

fn filled_rect() -> StackBarDrawMode {
    StackBarDrawMode::FilledRectangle(LineType::Single)
}

fn fill() -> StackBarDrawMode {
    StackBarDrawMode::Fill(BarFillType::Solid)
}

#[test]
fn check_creation() {
    in_app(|| {
        let chart = new_chart();
        assert_eq!(chart.stacks_count(), 0);
        assert!(chart.get_stack(0).is_none());
    });
}

#[test]
fn check_creation_with_scrollbars() {
    in_app(|| {
        let chart = HStackedBarChart::<f64>::new(
            layout!("x:1,y:1,w:10,h:5"),
            hstackedbarchart::Flags::ScrollBars | hstackedbarchart::Flags::ShowZeroLineOnXAxis,
        );
        assert_eq!(chart.stacks_count(), 0);
    });
}

#[test]
fn check_add_stack_keeps_negative_and_positive_values_in_order() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([5, -3, 2, -1]);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![5, -3, 2, -1]);
    });
}

#[test]
fn check_add_stack_flat_list_is_one_stack() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2, 3]);
        assert_eq!(chart.stacks_count(), 1);
        assert_eq!(chart.get_stack(0).unwrap().count(), 3);
    });
}

#[test]
fn check_add_stack_computes_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        let mut stack = BarsStack::<i32>::new();
        stack.add_bar(StackBarBuilder::new(1).draw_mode(filled_rect()).build());
        chart.add_stack(stack);
        chart.add_stack([1, 2]);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 3);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 1);
    });
}

#[test]
fn check_add_stack_uses_requested_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(BarsStackBuilder::<i32>::new().bars([1, 2]).thickness(4).build());
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 4);
    });
}

#[test]
fn check_add_stacks_from_stacks() {
    in_app(|| {
        let mut chart = new_chart();
        let stacks = vec![BarsStack::from([1, 2]), BarsStack::from([3]), BarsStack::from([4, 5, 6])];
        chart.add_stacks(stacks);
        assert_eq!(chart.stacks_count(), 3);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, 2]);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![3]);
        assert_eq!(values_of(chart.get_stack(2).unwrap()), vec![4, 5, 6]);
    });
}

#[test]
fn check_add_stacks_from_stack_references() {
    in_app(|| {
        let mut chart = new_chart();
        let stacks = vec![BarsStack::from([1, 2]), BarsStack::from([3])];
        chart.add_stacks(&stacks);
        assert_eq!(chart.stacks_count(), 2);
        assert_eq!(stacks.len(), 2);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![3]);
    });
}

#[test]
fn check_add_stacks_from_array_matrix() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(chart.stacks_count(), 2);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, 2, 3]);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![4, 5, 6]);
    });
}

#[test]
fn check_add_stacks_from_ragged_vec_matrix() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks(vec![vec![1, 2, 3], vec![4], vec![]]);
        assert_eq!(chart.stacks_count(), 3);
        assert_eq!(chart.get_stack(0).unwrap().count(), 3);
        assert_eq!(chart.get_stack(1).unwrap().count(), 1);
        assert_eq!(chart.get_stack(2).unwrap().count(), 0);
    });
}

#[test]
fn check_add_stacks_from_slice_of_slices() {
    in_app(|| {
        let mut chart = new_chart();
        let rows: Vec<&[i32]> = vec![&[1, 2][..], &[3, 4, 5][..]];
        chart.add_stacks(rows.iter().copied());
        assert_eq!(chart.stacks_count(), 2);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![3, 4, 5]);
    });
}

#[test]
fn check_add_stacks_empty_iterator() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks(Vec::<BarsStack<i32>>::new());
        assert_eq!(chart.stacks_count(), 0);
    });
}

#[test]
fn check_add_stacks_appends_after_existing() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1]);
        chart.add_stacks([[2], [3]]);
        chart.add_stack([4]);
        assert_eq!(chart.stacks_count(), 4);
        let first: Vec<i32> = (0..4).map(|i| chart.get_stack(i).unwrap().get(0).unwrap().value()).collect();
        assert_eq!(first, vec![1, 2, 3, 4]);
    });
}

#[test]
fn check_add_stacks_computes_thickness_for_every_stack() {
    in_app(|| {
        let mut chart = new_chart();
        let mut rect_stack = BarsStack::<i32>::new();
        rect_stack.add_bar(StackBarBuilder::new(1).draw_mode(rect()).build());
        chart.add_stacks(vec![rect_stack, BarsStack::from([1, 2])]);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 2);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 1);
    });
}

#[test]
fn check_get_stack_out_of_range() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1]);
        assert!(chart.get_stack(0).is_some());
        assert!(chart.get_stack(1).is_none());
        assert!(chart.get_stack(usize::MAX).is_none());
    });
}

#[test]
fn check_update_stack_modifies_values() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2, 3]);
        chart.update_stack(0, |stack| {
            stack.get_mut(1).unwrap().set_value(20);
            stack.add_bar(-4);
        });
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, 20, 3, -4]);
    });
}

#[test]
fn check_update_stack_recomputes_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2, 3]);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
        chart.update_stack(0, |stack| {
            stack.get_mut(0).unwrap().set_draw_mode(rect());
        });
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 2);
        chart.update_stack(0, |stack| {
            stack.get_mut(1).unwrap().set_draw_mode(filled_rect());
        });
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 3);
        chart.update_stack(0, |stack| {
            stack.get_mut(1).unwrap().clear_draw_mode();
            stack.get_mut(0).unwrap().clear_draw_mode();
        });
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
    });
}

#[test]
fn check_update_stack_thickness_request() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2]);
        chart.update_stack(0, |stack| {
            stack.set_thickness(6);
        });
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 6);
        assert_eq!(chart.get_stack(0).unwrap().thickness(), Some(6));
    });
}

#[test]
fn check_update_stack_touches_only_the_selected_stack() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        chart.update_stack(1, |stack| {
            stack.get_mut(0).unwrap().set_value(30).set_draw_mode(filled_rect());
        });
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, 2]);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![30, 4]);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 3);
    });
}

#[test]
fn check_update_stack_out_of_range_does_nothing() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2]);
        let mut called = false;
        chart.update_stack(5, |_| called = true);
        assert!(!called);
        assert_eq!(chart.stacks_count(), 1);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, 2]);
    });
}

#[test]
fn check_update_stack_on_empty_chart() {
    in_app(|| {
        let mut chart = new_chart();
        let mut called = false;
        chart.update_stack(0, |_| called = true);
        assert!(!called);
        assert_eq!(chart.stacks_count(), 0);
    });
}

#[test]
fn check_clear() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        assert_eq!(chart.stacks_count(), 2);
        chart.clear();
        assert_eq!(chart.stacks_count(), 0);
        assert!(chart.get_stack(0).is_none());
        chart.add_stack([9]);
        assert_eq!(chart.stacks_count(), 1);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![9]);
    });
}

#[test]
fn check_clear_on_empty_chart() {
    in_app(|| {
        let mut chart = new_chart();
        chart.clear();
        assert_eq!(chart.stacks_count(), 0);
    });
}

#[test]
fn check_float_chart_with_mixed_signs() {
    in_app(|| {
        let mut chart = HStackedBarChart::<f64>::new(layout!("x:1,y:1,w:10,h:5"), hstackedbarchart::Flags::None);
        chart.add_stack([1.5, -2.5, 0.0]);
        chart.add_stacks(vec![vec![-1.0, 2.0], vec![3.25]]);
        assert_eq!(chart.stacks_count(), 3);
        let first = chart.get_stack(0).unwrap();
        assert_eq!(first.get(0).unwrap().value(), 1.5);
        assert_eq!(first.get(1).unwrap().value(), -2.5);
        assert_eq!(first.get(2).unwrap().value(), 0.0);
        assert_eq!(chart.get_stack(2).unwrap().get(0).unwrap().value(), 3.25);
    });
}

#[test]
fn check_zero_values_are_kept() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([0, 0, 0]);
        assert_eq!(chart.get_stack(0).unwrap().count(), 3);
    });
}

#[test]
fn check_chart_keeps_stack_label() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(BarsStackBuilder::<i32>::new().label("A").bars([1]).build());
        chart.update_stack(0, |stack| {
            stack.set_label("B");
        });
        assert_eq!(chart.get_stack(0).unwrap().label(), "B");
    });
}

#[test]
fn check_yaxis_label_format_height() {
    use super::YAxisLabelFormat;
    assert!(YAxisLabelFormat::None.is_none());
    assert!(!YAxisLabelFormat::Index(0).is_none());
    assert!(!YAxisLabelFormat::StackLabels.is_none());
    assert!(!YAxisLabelFormat::Custom.is_none());
    assert_eq!(YAxisLabelFormat::None.width(), 0);
    assert_eq!(YAxisLabelFormat::Index(5).width(), 2);
    assert_eq!(YAxisLabelFormat::StackLabels.width(), 2);
    assert_eq!(YAxisLabelFormat::Custom.width(), 2);
    assert!(YAxisLabelFormat::Index(1) == YAxisLabelFormat::Index(1));
    assert!(YAxisLabelFormat::Index(1) != YAxisLabelFormat::Index(2));
}

fn format_float(format: &FormatNumber, value: f64) -> Option<String> {
    let mut buffer = [0u8; 32];
    format.write_float(value, &mut buffer).map(|text| text.to_string())
}

#[test]
fn check_new_chart_defaults() {
    in_app(|| {
        let chart = new_chart();
        assert!(chart.scale == StackBarScale::FromZero);
        assert_eq!(chart.defaults.thickness, 1);
        assert_eq!(chart.defaults.spacing, 1);
        assert_eq!(chart.defaults.draw_mode, fill());
        assert!(chart.defaults.attr.is_none());
        assert_eq!(chart.yaxis.width, 6);
        assert_eq!(chart.xaxis.step, 3);
        assert!(chart.xaxis.visible);
        assert!(chart.xaxis.show_grid);
        assert!(chart.yaxis.label_format == YAxisLabelFormat::None);
        assert!(chart.yaxis.spans.is_empty());
    });
}

#[test]
fn check_set_stacks_scale() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_stacks_scale(StackBarScale::Fixed { min: -5, max: 20 });
        assert!(chart.scale == StackBarScale::Fixed { min: -5, max: 20 });
        chart.set_stacks_scale(StackBarScale::Percentage);
        assert!(chart.scale == StackBarScale::Percentage);
        chart.set_stacks_scale(StackBarScale::FitData);
        assert!(chart.scale == StackBarScale::FitData);
        chart.set_stacks_scale(StackBarScale::FromZeroMinRange { min: -1, max: 1 });
        assert!(chart.scale == StackBarScale::FromZeroMinRange { min: -1, max: 1 });
        chart.set_stacks_scale(StackBarScale::FromZero);
        assert!(chart.scale == StackBarScale::FromZero);
    });
}

#[test]
fn check_set_number_format() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_number_format(FormatNumber::new(10).decimals(3));
        let custom = FormatNumber::new(10).decimals(3);
        assert_eq!(format_float(&chart.number_format, 1.0), format_float(&custom, 1.0));
        assert_eq!(format_float(&chart.number_format, 2.5), format_float(&custom, 2.5));
        let default_chart = new_chart();
        assert_ne!(format_float(&default_chart.number_format, 1.0), format_float(&custom, 1.0));
    });
}

#[test]
fn check_default_number_format_depends_on_value_type() {
    in_app(|| {
        let int_chart = new_chart();
        let float_chart = HStackedBarChart::<f64>::new(layout!("x:1,y:1,w:10,h:5"), hstackedbarchart::Flags::None);
        assert_ne!(format_float(&int_chart.number_format, 1.0), format_float(&float_chart.number_format, 1.0));
    });
}

#[test]
fn check_set_default_bar_height() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_default_bar_height(4);
        assert_eq!(chart.defaults.thickness, 4);
        chart.set_default_bar_height(0);
        assert_eq!(chart.defaults.thickness, 1);
    });
}

#[test]
fn check_set_default_bar_height_refreshes_every_stack() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        chart.add_stack(BarsStackBuilder::<i32>::new().bars([5]).thickness(2).build());
        chart.set_default_bar_height(5);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 5);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 5);
        assert_eq!(chart.get_stack(2).unwrap().actual_thickness(), 2);
        chart.set_default_bar_height(1);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
        assert_eq!(chart.get_stack(2).unwrap().actual_thickness(), 2);
    });
}

#[test]
fn check_set_default_bar_spacing() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_default_bar_spacing(3);
        assert_eq!(chart.defaults.spacing, 3);
        chart.set_default_bar_spacing(0);
        assert_eq!(chart.defaults.spacing, 0);
    });
}

#[test]
fn check_set_default_bar_drawmode() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_default_bar_drawmode(rect());
        assert_eq!(chart.defaults.draw_mode, rect());
        chart.set_default_bar_drawmode(filled_rect());
        assert_eq!(chart.defaults.draw_mode, filled_rect());
    });
}

#[test]
fn check_set_default_bar_drawmode_refreshes_every_stack() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        let mut override_stack = BarsStack::<i32>::new();
        override_stack.add_bar(StackBarBuilder::new(1).draw_mode(fill()).build());
        chart.add_stack(override_stack);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
        chart.set_default_bar_drawmode(rect());
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 2);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 2);
        assert_eq!(chart.get_stack(2).unwrap().actual_thickness(), 1);
        chart.set_default_bar_drawmode(filled_rect());
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 3);
        assert_eq!(chart.get_stack(1).unwrap().actual_thickness(), 3);
        assert_eq!(chart.get_stack(2).unwrap().actual_thickness(), 1);
        chart.set_default_bar_drawmode(fill());
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 1);
    });
}

#[test]
fn check_stacks_added_after_defaults_change_use_new_defaults() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_default_bar_height(3);
        chart.set_default_bar_drawmode(rect());
        chart.add_stack([1, 2]);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 3);
        chart.set_default_bar_height(1);
        assert_eq!(chart.get_stack(0).unwrap().actual_thickness(), 2);
    });
}

#[test]
fn check_set_default_bar_attr() {
    in_app(|| {
        let mut chart = new_chart();
        assert!(chart.defaults.attr.is_none());
        chart.set_default_bar_attr(CharAttribute::with_fore_color(Color::Yellow));
        assert!(chart.defaults.attr.is_some());
    });
}

#[test]
fn check_set_xaxis_visible_and_grid() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_xaxis_visible(false);
        assert!(!chart.xaxis.visible);
        assert!(chart.xaxis.show_grid);
        chart.set_xaxis_show_grid(false);
        assert!(!chart.xaxis.show_grid);
        chart.set_xaxis_visible(true);
        chart.set_xaxis_show_grid(true);
        assert!(chart.xaxis.visible);
        assert!(chart.xaxis.show_grid);
    });
}

#[test]
fn check_set_yaxis_width() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_yaxis_width(9);
        assert_eq!(chart.yaxis.width, 9);
        chart.set_yaxis_width(0);
        assert_eq!(chart.yaxis.width, 1);
    });
}

#[test]
fn check_set_xaxis_step() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_xaxis_step(5);
        assert_eq!(chart.xaxis.step, 5);
        chart.set_xaxis_step(0);
        assert_eq!(chart.xaxis.step, 1);
    });
}

#[test]
fn check_set_yaxis_label_mode_simple_modes() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_yaxis_label_mode(YAxisLabelMode::Index(5));
        assert!(chart.yaxis.label_format == YAxisLabelFormat::Index(5));
        chart.set_yaxis_label_mode(YAxisLabelMode::StackLabels);
        assert!(chart.yaxis.label_format == YAxisLabelFormat::StackLabels);
        chart.set_yaxis_label_mode(YAxisLabelMode::None);
        assert!(chart.yaxis.label_format == YAxisLabelFormat::None);
    });
}

#[test]
fn check_set_yaxis_label_mode_custom_sorts_spans() {
    in_app(|| {
        let mut chart = new_chart();
        let spans = [BarSpan::new(6, 2, "C"), BarSpan::new(0, 3, "A"), BarSpan::new(3, 2, "B")];
        chart.set_yaxis_label_mode(YAxisLabelMode::Custom(&spans));
        assert!(chart.yaxis.label_format == YAxisLabelFormat::Custom);
        let starts: Vec<u32> = chart.yaxis.spans.iter().map(|span| span.start).collect();
        assert_eq!(starts, vec![0, 3, 6]);
    });
}

#[test]
fn check_set_yaxis_label_mode_custom_drops_overlapping_spans() {
    in_app(|| {
        let mut chart = new_chart();
        let spans = [
            BarSpan::new(6, 2, "C"),
            BarSpan::new(0, 3, "A"),
            BarSpan::new(2, 2, "B"),
            BarSpan::new(3, 1, "D"),
        ];
        chart.set_yaxis_label_mode(YAxisLabelMode::Custom(&spans));
        let ranges: Vec<(u32, u32)> = chart.yaxis.spans.iter().map(|span| (span.start, span.end)).collect();
        assert_eq!(ranges, vec![(0, 2), (3, 3), (6, 7)]);
    });
}

#[test]
fn check_set_yaxis_label_mode_custom_replaces_previous_spans() {
    in_app(|| {
        let mut chart = new_chart();
        let first = [BarSpan::new(0, 2, "A"), BarSpan::new(2, 2, "B")];
        chart.set_yaxis_label_mode(YAxisLabelMode::Custom(&first));
        assert_eq!(chart.yaxis.spans.len(), 2);
        let second = [BarSpan::new(1, 1, "X")];
        chart.set_yaxis_label_mode(YAxisLabelMode::Custom(&second));
        assert_eq!(chart.yaxis.spans.len(), 1);
        assert_eq!(chart.yaxis.spans[0].start, 1);
        chart.set_yaxis_label_mode(YAxisLabelMode::Custom(&[]));
        assert!(chart.yaxis.spans.is_empty());
        assert!(chart.yaxis.label_format == YAxisLabelFormat::Custom);
    });
}

#[test]
fn check_setters_do_not_change_stacks_data() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, -2], [3, 4]]);
        chart.set_stacks_scale(StackBarScale::Percentage);
        chart.set_default_bar_height(2);
        chart.set_default_bar_spacing(2);
        chart.set_yaxis_width(4);
        chart.set_yaxis_label_mode(YAxisLabelMode::Index(1));
        assert_eq!(chart.stacks_count(), 2);
        assert_eq!(values_of(chart.get_stack(0).unwrap()), vec![1, -2]);
        assert_eq!(values_of(chart.get_stack(1).unwrap()), vec![3, 4]);
    });
}

#[test]
fn check_percentage_format_default() {
    in_app(|| {
        let chart = new_chart();
        let expected = FormatNumber::new(10).suffix("%");
        assert_eq!(format_float(&chart.percentage_format, 50.0), format_float(&expected, 50.0));
        let text = format_float(&chart.percentage_format, 50.0).unwrap();
        assert!(text.ends_with('%'));
        assert!(text.starts_with("50"));
    });
}

#[test]
fn check_percentage_format_has_no_decimals() {
    in_app(|| {
        let chart = new_chart();
        let text = format_float(&chart.percentage_format, 33.333).unwrap();
        assert!(!text.contains('.'));
        assert!(text.ends_with('%'));
        let float_chart = HStackedBarChart::<f64>::new(layout!("x:1,y:1,w:10,h:5"), hstackedbarchart::Flags::None);
        let float_text = format_float(&float_chart.percentage_format, 33.333).unwrap();
        assert!(!float_text.contains('.'));
        assert!(float_text.ends_with('%'));
    });
}

#[test]
fn check_set_percentage_format() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_percentage_format(FormatNumber::new(10).decimals(1).suffix(" pct"));
        let custom = FormatNumber::new(10).decimals(1).suffix(" pct");
        assert_eq!(format_float(&chart.percentage_format, 12.5), format_float(&custom, 12.5));
        let default_chart = new_chart();
        assert_ne!(format_float(&default_chart.percentage_format, 12.5), format_float(&chart.percentage_format, 12.5));
    });
}

#[test]
fn check_set_percentage_format_keeps_number_format() {
    in_app(|| {
        let mut chart = new_chart();
        let before = format_float(&chart.number_format, 1234.0);
        chart.set_percentage_format(FormatNumber::new(10).decimals(2).suffix("%"));
        assert_eq!(format_float(&chart.number_format, 1234.0), before);
    });
}

#[test]
fn check_xaxis_format_follows_scale() {
    in_app(|| {
        let mut chart = new_chart();
        let plain = format_float(chart.xaxis_format(), 50.0);
        assert_eq!(plain, format_float(&chart.number_format, 50.0));
        assert!(!plain.unwrap().ends_with('%'));

        chart.set_stacks_scale(StackBarScale::Percentage);
        let percent = format_float(chart.xaxis_format(), 50.0);
        assert_eq!(percent, format_float(&chart.percentage_format, 50.0));
        assert!(percent.unwrap().ends_with('%'));

        chart.set_stacks_scale(StackBarScale::FitData);
        assert_eq!(format_float(chart.xaxis_format(), 50.0), format_float(&chart.number_format, 50.0));
    });
}

#[test]
fn check_xaxis_format_uses_custom_formats() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_number_format(FormatNumber::new(10).decimals(3));
        chart.set_percentage_format(FormatNumber::new(10).decimals(1).suffix("%"));
        let number = format_float(chart.xaxis_format(), 2.0);
        assert_eq!(number, format_float(&FormatNumber::new(10).decimals(3), 2.0));
        chart.set_stacks_scale(StackBarScale::Percentage);
        let percent = format_float(chart.xaxis_format(), 2.0);
        assert_eq!(percent, format_float(&FormatNumber::new(10).decimals(1).suffix("%"), 2.0));
        assert_ne!(number, percent);
    });
}

#[test]
fn check_other_scales_use_number_format() {
    in_app(|| {
        let mut chart = new_chart();
        let expected = format_float(&chart.number_format, 7.0);
        chart.set_stacks_scale(StackBarScale::FromZero);
        assert_eq!(format_float(chart.xaxis_format(), 7.0), expected);
        chart.set_stacks_scale(StackBarScale::FromZeroMinRange { min: -1, max: 1 });
        assert_eq!(format_float(chart.xaxis_format(), 7.0), expected);
        chart.set_stacks_scale(StackBarScale::Fixed { min: 0, max: 10 });
        assert_eq!(format_float(chart.xaxis_format(), 7.0), expected);
    });
}

fn make_stack(thickness: Option<u8>, spacing: Option<u8>) -> BarsStack<i32> {
    let mut stack = BarsStack::<i32>::from([1, 2]);
    if let Some(value) = thickness {
        stack.set_thickness(value);
    }
    if let Some(value) = spacing {
        stack.set_spacing(value);
    }
    stack
}

fn positions(chart: &HStackedBarChart<i32>) -> Vec<i32> {
    chart.stacks.iter().map(|entry| entry.pos).collect()
}

#[test]
fn check_rows_layout_empty_chart() {
    in_app(|| {
        let chart = new_chart();
        assert_eq!(chart.stacks_height, 0);
        assert!(positions(&chart).is_empty());
    });
}

#[test]
fn check_rows_layout_single_stack() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2]);
        assert_eq!(positions(&chart), vec![1]);
        assert_eq!(chart.stacks_height, 3);
    });
}

#[test]
fn check_rows_layout_default_spacing_and_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
        assert_eq!(positions(&chart), vec![1, 3, 5]);
        assert_eq!(chart.stacks_height, 7);
    });
}

#[test]
fn check_rows_layout_per_stack_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(make_stack(Some(3), None));
        chart.add_stack(make_stack(Some(1), None));
        chart.add_stack(make_stack(Some(2), None));
        assert_eq!(positions(&chart), vec![1, 5, 7]);
        assert_eq!(chart.stacks_height, 10);
    });
}

#[test]
fn check_rows_layout_per_stack_spacing() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(make_stack(None, Some(0)));
        chart.add_stack(make_stack(None, Some(2)));
        chart.add_stack(make_stack(None, Some(3)));
        assert_eq!(positions(&chart), vec![0, 3, 7]);
        assert_eq!(chart.stacks_height, 8);
    });
}

#[test]
fn check_rows_layout_trailing_margin_is_first_stack_spacing() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(make_stack(None, Some(5)));
        chart.add_stack(make_stack(None, None));
        assert_eq!(positions(&chart), vec![5, 7]);
        assert_eq!(chart.stacks_height, 13);
    });
}

#[test]
fn check_rows_layout_default_spacing_change() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
        chart.set_default_bar_spacing(2);
        assert_eq!(positions(&chart), vec![2, 5, 8]);
        assert_eq!(chart.stacks_height, 11);
        chart.set_default_bar_spacing(0);
        assert_eq!(positions(&chart), vec![0, 1, 2]);
        assert_eq!(chart.stacks_height, 3);
    });
}

#[test]
fn check_rows_layout_default_height_change() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
        chart.set_default_bar_height(3);
        assert_eq!(positions(&chart), vec![1, 5, 9]);
        assert_eq!(chart.stacks_height, 13);
        chart.set_default_bar_height(1);
        assert_eq!(positions(&chart), vec![1, 3, 5]);
        assert_eq!(chart.stacks_height, 7);
    });
}

#[test]
fn check_rows_layout_default_drawmode_raises_thickness() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
        chart.set_default_bar_drawmode(rect());
        assert_eq!(positions(&chart), vec![1, 4, 7]);
        assert_eq!(chart.stacks_height, 10);
        chart.set_default_bar_drawmode(fill());
        assert_eq!(positions(&chart), vec![1, 3, 5]);
    });
}

#[test]
fn check_rows_layout_stack_with_wider_draw_mode() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2]);
        let mut wide = BarsStack::<i32>::new();
        wide.add_bar(StackBarBuilder::new(1).draw_mode(filled_rect()).build());
        chart.add_stack(wide);
        chart.add_stack([3]);
        assert_eq!(positions(&chart), vec![1, 3, 7]);
        assert_eq!(chart.stacks_height, 9);
    });
}

#[test]
fn check_rows_layout_update_stack_moves_following_rows() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4], [5, 6]]);
        chart.update_stack(0, |stack| {
            stack.set_thickness(4);
        });
        assert_eq!(positions(&chart), vec![1, 6, 8]);
        assert_eq!(chart.stacks_height, 10);
        chart.update_stack(1, |stack| {
            stack.set_spacing(0);
        });
        assert_eq!(positions(&chart), vec![1, 5, 7]);
        assert_eq!(chart.stacks_height, 9);
    });
}

#[test]
fn check_rows_layout_update_stack_draw_mode_moves_following_rows() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        chart.update_stack(0, |stack| {
            stack.get_mut(0).unwrap().set_draw_mode(filled_rect());
        });
        assert_eq!(positions(&chart), vec![1, 5]);
        assert_eq!(chart.stacks_height, 7);
    });
}

#[test]
fn check_rows_layout_add_after_add() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack([1, 2]);
        chart.add_stack([3, 4]);
        assert_eq!(positions(&chart), vec![1, 3]);
        chart.add_stack([5, 6]);
        assert_eq!(positions(&chart), vec![1, 3, 5]);
        assert_eq!(chart.stacks_height, 7);
    });
}

#[test]
fn check_rows_layout_clear_resets_width() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stacks([[1, 2], [3, 4]]);
        assert!(chart.stacks_height > 0);
        chart.clear();
        assert_eq!(chart.stacks_height, 0);
        assert!(positions(&chart).is_empty());
        chart.add_stack([1]);
        assert_eq!(positions(&chart), vec![1]);
        assert_eq!(chart.stacks_height, 3);
    });
}

#[test]
fn check_rows_layout_empty_stack_still_takes_space() {
    in_app(|| {
        let mut chart = new_chart();
        chart.add_stack(BarsStack::<i32>::new());
        chart.add_stack(BarsStack::<i32>::new());
        assert_eq!(positions(&chart), vec![1, 3]);
        assert_eq!(chart.stacks_height, 5);
    });
}

#[test]
fn check_rows_layout_rows_never_overlap() {
    in_app(|| {
        let mut chart = new_chart();
        for index in 0..40u8 {
            chart.add_stack(make_stack(Some(1 + index % 5), Some(index % 4)));
        }
        let mut previous_end = i32::MIN;
        for (index, entry) in chart.stacks.iter().enumerate() {
            let spacing = entry.stack.actual_spacing(chart.defaults.spacing) as i32;
            assert!(entry.pos >= previous_end + spacing, "stack {} overlaps the previous one", index);
            previous_end = entry.pos + entry.stack.actual_thickness() as i32;
        }
        let first_spacing = chart.stacks[0].stack.actual_spacing(chart.defaults.spacing) as u32;
        assert_eq!(chart.stacks_height, previous_end as u32 + first_spacing);
    });
}

#[test]
fn check_rows_layout_many_stacks() {
    in_app(|| {
        let mut chart = new_chart();
        chart.set_default_bar_height(10);
        chart.set_default_bar_spacing(2);
        chart.add_stacks((0..1000).map(|_| [1, 2]));
        assert_eq!(chart.stacks_count(), 1000);
        assert_eq!(chart.stacks[0].pos, 2);
        assert_eq!(chart.stacks[999].pos, 999 * 12 + 2);
        assert_eq!(chart.stacks_height, 1000 * 12 + 2);
    });
}

fn scroll_chart(flags: hstackedbarchart::Flags, stacks: usize) -> HStackedBarChart<i32> {
    let mut chart = HStackedBarChart::<i32>::new(layout!("x:0,y:0,w:30,h:8"), flags);
    chart.deref_mut().layout.update(60, 20);
    for i in 0..stacks {
        chart.add_stack([(i as i32 % 4) + 1]);
    }
    chart
}

#[test]
fn check_scroll_max_top_scroll_zero_when_content_fits() {
    in_app(|| {
        let chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 2);
        assert_eq!(chart.max_top_scroll(), 0);
    });
}

#[test]
fn check_scroll_max_top_scroll_when_content_is_wider() {
    in_app(|| {
        let chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        let expected = chart.stacks_height as i32 + chart.bottom_rows() + 1 - chart.size().height as i32;
        assert!(expected > 0);
        assert_eq!(chart.max_top_scroll(), expected);
    });
}

#[test]
fn check_scroll_top_scroll_is_clamped_after_repaint() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        let last = chart.stacks[19].pos;
        chart.top_scroll = last + 50;
        chart.update_scroll_state();
        assert_eq!(chart.top_scroll, last);
        chart.top_scroll = -5;
        chart.update_scroll_state();
        assert_eq!(chart.top_scroll, 0);
    });
}

#[test]
fn check_scroll_top_scroll_is_clamped_when_stacks_are_removed() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = chart.max_top_scroll();
        chart.clear();
        assert_eq!(chart.top_scroll, 0);
        assert_eq!(chart.first_visible_stack, 0);
    });
}

#[test]
fn check_scroll_first_visible_stack_follows_top_scroll() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = 0;
        chart.update_scroll_state();
        assert_eq!(chart.first_visible_stack, 0);
        for scroll in 1..=chart.max_top_scroll() {
            chart.top_scroll = scroll;
            chart.update_scroll_state();
            let first = chart.first_visible_stack as usize;
            assert!(chart.stacks[first].pos <= scroll || first == 0);
            if first + 1 < chart.stacks.len() {
                assert!(chart.stacks[first + 1].pos >= scroll);
            }
        }
    });
}

#[test]
fn check_scroll_scrollbar_index_follows_top_scroll() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = 4;
        chart.update_scroll_state();
        assert_eq!(chart.scrollbars.vertical_index(), 4);
    });
}

#[test]
fn check_scroll_position_from_scrollbars() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.scrollbars.set_indexes(0, 7);
        chart.update_scroll_pos_from_scrollbars();
        assert_eq!(chart.top_scroll, 7);
        assert_eq!(chart.scrollbars.vertical_index(), 7);
    });
}

#[test]
fn check_scroll_resize_keeps_scroll_in_range() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = chart.max_top_scroll();
        chart.on_resize(Size::new(30, 8), Size::new(30, 16));
        assert!(chart.top_scroll <= chart.max_top_scroll());
        assert_eq!(chart.surface.size().height, 16);
    });
}

fn thick_chart(stacks: usize) -> HStackedBarChart<i32> {
    let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 0);
    for _ in 0..stacks {
        chart.add_stack(BarsStackBuilder::new().thickness(40).bars([3]).build());
    }
    chart
}

#[test]
fn check_ensure_visible_out_of_range_is_ignored() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(20);
        assert_eq!(chart.top_scroll, 0);
    });
}

#[test]
fn check_ensure_visible_already_visible_does_not_scroll() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(0);
        assert_eq!(chart.top_scroll, 0);
        chart.top_scroll = 6;
        chart.update_scroll_state();
        chart.ensure_visible(5);
        assert_eq!(chart.top_scroll, 6);
    });
}

#[test]
fn check_ensure_visible_scrolls_right_to_last_stack() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(19);
        let plot_width = chart.plot_rows();
        let last_right = chart.stacks[19].pos + chart.stacks[19].stack.actual_thickness() as i32;
        assert_eq!(chart.top_scroll, last_right - plot_width);
        assert!(chart.top_scroll <= chart.max_top_scroll());
        assert_eq!(chart.scrollbars.vertical_index(), chart.top_scroll as u64);
    });
}

#[test]
fn check_ensure_visible_makes_stack_fit_in_view() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(10);
        let plot_width = chart.plot_rows();
        let left = chart.stacks[10].pos - chart.top_scroll;
        let right = left + chart.stacks[10].stack.actual_thickness() as i32;
        assert!(left >= 0);
        assert!(right <= plot_width);
        assert_eq!(chart.stacks[10].pos + chart.stacks[10].stack.actual_thickness() as i32 - plot_width, chart.top_scroll);
    });
}

#[test]
fn check_ensure_visible_scrolls_back_left() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(19);
        chart.ensure_visible(2);
        assert_eq!(chart.top_scroll, chart.stacks[2].pos);
        assert_eq!(chart.first_visible_stack, 1);
    });
}

#[test]
fn check_ensure_visible_updates_first_visible_stack() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.ensure_visible(19);
        assert!(chart.first_visible_stack > 0);
        chart.ensure_visible(0);
        assert_eq!(chart.top_scroll, chart.stacks[0].pos);
        assert_eq!(chart.first_visible_stack, 0);
    });
}

#[test]
fn check_ensure_visible_wider_than_view_partially_visible_is_kept() {
    in_app(|| {
        let mut chart = thick_chart(3);
        chart.top_scroll = chart.stacks[1].pos + 5;
        chart.update_scroll_state();
        let before = chart.top_scroll;
        chart.ensure_visible(1);
        assert_eq!(chart.top_scroll, before);
    });
}

#[test]
fn check_ensure_visible_wider_than_view_scrolls_to_left_edge() {
    in_app(|| {
        let mut chart = thick_chart(3);
        chart.ensure_visible(2);
        assert_eq!(chart.top_scroll, chart.stacks[2].pos.min(chart.max_top_scroll()));
    });
}

fn press(chart: &mut HStackedBarChart<i32>, key: u16) -> EventProcessStatus {
    chart.on_key_pressed(Key::from(key), '\0')
}

#[test]
fn check_keys_home_and_end() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        press(&mut chart, key!("End"));
        assert_eq!(chart.top_scroll, chart.max_top_scroll());
        assert!(chart.first_visible_stack > 0);
        press(&mut chart, key!("Home"));
        assert_eq!(chart.top_scroll, 0);
        assert_eq!(chart.first_visible_stack, 0);
    });
}

#[test]
fn check_keys_ctrl_down_aligns_to_next_stack() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        assert_eq!(chart.top_scroll, 0);
        press(&mut chart, key!("Ctrl+Down"));
        assert_eq!(chart.top_scroll, chart.stacks[1].pos);
        press(&mut chart, key!("Ctrl+Down"));
        assert_eq!(chart.top_scroll, chart.stacks[2].pos);
        press(&mut chart, key!("Ctrl+Down"));
        assert_eq!(chart.top_scroll, chart.stacks[3].pos);
        assert_eq!(chart.scrollbars.vertical_index(), chart.top_scroll as u64);
    });
}

#[test]
fn check_keys_ctrl_down_from_between_stacks() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = chart.stacks[3].pos + 1;
        chart.update_scroll_state();
        press(&mut chart, key!("Ctrl+Down"));
        assert_eq!(chart.top_scroll, chart.stacks[4].pos);
    });
}

#[test]
fn check_keys_ctrl_down_stops_at_last_stack() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        for _ in 0..40 {
            press(&mut chart, key!("Ctrl+Down"));
        }
        assert_eq!(chart.top_scroll, chart.stacks[19].pos);
        assert!(chart.top_scroll > chart.max_top_scroll());
        press(&mut chart, key!("Ctrl+Up"));
        assert_eq!(chart.top_scroll, chart.stacks[18].pos);
    });
}

#[test]
fn check_keys_ctrl_up_aligns_to_previous_stack() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        chart.top_scroll = chart.stacks[5].pos + 1;
        chart.update_scroll_state();
        assert_eq!(chart.scroll_anchor, 5);
        press(&mut chart, key!("Ctrl+Up"));
        assert_eq!(chart.top_scroll, chart.stacks[4].pos);
        press(&mut chart, key!("Ctrl+Up"));
        assert_eq!(chart.top_scroll, chart.stacks[3].pos);
        chart.top_scroll = chart.stacks[0].pos;
        chart.update_scroll_state();
        press(&mut chart, key!("Ctrl+Up"));
        assert_eq!(chart.top_scroll, chart.stacks[0].pos);
    });
}

#[test]
fn check_keys_ctrl_down_on_empty_chart() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 0);
        assert!(matches!(press(&mut chart, key!("Ctrl+Down")), EventProcessStatus::Processed));
        assert_eq!(chart.top_scroll, 0);
    });
}

#[test]
fn check_keys_unknown_key_is_ignored() {
    in_app(|| {
        let mut chart = scroll_chart(hstackedbarchart::Flags::ScrollBars, 20);
        assert!(matches!(press(&mut chart, key!("A")), EventProcessStatus::Ignored));
        assert_eq!(chart.top_scroll, 0);
    });
}
