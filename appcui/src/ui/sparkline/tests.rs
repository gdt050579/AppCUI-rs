use super::sparkline::{compute_range, mean, plot_width_with_text, value_to_level, visible_plot_width};
use super::{BarScale, Type};
use crate::prelude::*;

const SAMPLE: [i32; 8] = [10, 14, 9, 22, 30, 41, 35, 18];

/// Draws the values as one row of characters, using only the functions that do not need a surface
fn render<T: Number + 'static>(values: &[T], scale: BarScale<T>) -> String {
    render_with(values, scale, Type::Block)
}

fn render_with<T: Number + 'static>(values: &[T], scale: BarScale<T>, glyph_type: Type) -> String {
    let range = compute_range(&scale, values.iter().map(|v| v.to_f64()));
    let levels = glyph_type.levels();
    values
        .iter()
        .map(|v| match range {
            Some((low, high)) if v.to_f64().is_finite() => glyph_type.glyph(value_to_level(v.to_f64(), low, high, levels)),
            _ => ' ',
        })
        .collect()
}

fn run(width: u32, height: u32, script: &str, window: impl FnOnce() -> Window + 'static) {
    App::new().size(Size::new(width, height)).debug_script(script).window(window).run().unwrap();
}

/// Runs `test` inside an application (a control can not be created without one)
fn run_in_app(test: fn()) {
    run(20, 10, "{ screen.visible = false }", move || {
        test();
        window!("Test,d:f")
    });
}

// ---------------------------------------------------------------- level calculation

#[test]
fn check_level_reference_scales() {
    assert_eq!(render(&SAMPLE, BarScale::FitData), "▁▂▁▄▆█▇▃");
    assert_eq!(render(&SAMPLE, BarScale::FromZero), "▃▃▃▅▆█▇▄");
    assert_eq!(render(&SAMPLE, BarScale::Fixed { min: 0, max: 100 }), "▂▂▂▃▃▄▃▂");
}

#[test]
fn check_level_braille() {
    // the same samples as the block tests, with four levels: ⣀ ⣤ ⣶ ⣿
    assert_eq!(render_with(&SAMPLE, BarScale::FitData, Type::Braille), "⣀⣀⣀⣤⣶⣿⣶⣤");
    assert_eq!(render_with(&SAMPLE, BarScale::FromZero, Type::Braille), "⣤⣤⣤⣶⣶⣿⣿⣤");
    assert_eq!(render_with(&SAMPLE, BarScale::Fixed { min: 0, max: 100 }, Type::Braille), "⣀⣀⣀⣤⣤⣤⣤⣤");
    assert_eq!(render_with(&[0, 1, 2, 3, 4, 5, 6, 7], BarScale::FitData, Type::Braille), "⣀⣀⣤⣤⣶⣶⣿⣿");
    assert_eq!(render_with(&[-4, -2, 0, 2, 4], BarScale::FitData, Type::Braille), "⣀⣤⣶⣶⣿");
    // an empty range is drawn at half height: the second Braille character
    assert_eq!(render_with(&[5, 5, 5, 5], BarScale::FitData, Type::Braille), "⣤⣤⣤⣤");
    assert_eq!(render_with(&[7], BarScale::FitData, Type::Braille), "⣤");
    assert_eq!(render_with(&[1, 50, 99], BarScale::Fixed { min: 10, max: 10 }, Type::Braille), "⣤⣤⣤");
    let gaps = [0.0, f64::NAN, 7.0, f64::INFINITY, 3.0, f64::NEG_INFINITY];
    assert_eq!(render_with(&gaps, BarScale::FitData, Type::Braille), "⣀ ⣿ ⣤ ");
    assert_eq!(render_with(&[f64::MIN, 0.0, f64::MAX], BarScale::FitData, Type::Braille), "⣀⣶⣿");
}

#[test]
fn check_level_heatmap() {
    // the same samples as the Braille tests: four levels, ░ ▒ ▓ █
    assert_eq!(render_with(&SAMPLE, BarScale::FitData, Type::HeatMap), "░░░▒▓█▓▒");
    assert_eq!(render_with(&SAMPLE, BarScale::FromZero, Type::HeatMap), "▒▒▒▓▓██▒");
    assert_eq!(render_with(&SAMPLE, BarScale::Fixed { min: 0, max: 100 }, Type::HeatMap), "░░░▒▒▒▒▒");
    assert_eq!(render_with(&[0, 1, 2, 3, 4, 5, 6, 7], BarScale::FitData, Type::HeatMap), "░░▒▒▓▓██");
    assert_eq!(render_with(&[-4, -2, 0, 2, 4], BarScale::FitData, Type::HeatMap), "░▒▓▓█");
    assert_eq!(render_with(&[5, 5, 5, 5], BarScale::FitData, Type::HeatMap), "▒▒▒▒");
    assert_eq!(render_with(&[7], BarScale::FitData, Type::HeatMap), "▒");
    assert_eq!(render_with(&[1, 50, 99], BarScale::Fixed { min: 10, max: 10 }, Type::HeatMap), "▒▒▒");
    let gaps = [0.0, f64::NAN, 7.0, f64::INFINITY, 3.0, f64::NEG_INFINITY];
    assert_eq!(render_with(&gaps, BarScale::FitData, Type::HeatMap), "░ █ ▒ ");
    assert_eq!(render_with(&[f64::MIN, 0.0, f64::MAX], BarScale::FitData, Type::HeatMap), "░▓█");
}

#[test]
fn check_level_reference_other_cases() {
    assert_eq!(render(&[0, 1, 2, 3, 4, 5, 6, 7], BarScale::FitData), "▁▂▃▄▅▆▇█");
    assert_eq!(render(&[-4, -2, 0, 2, 4], BarScale::FitData), "▁▃▅▆█");
    assert_eq!(render(&[5, 5, 5, 5], BarScale::FitData), "▄▄▄▄");
    assert_eq!(render(&[10, 20, 30, 200, 40], BarScale::Fixed { min: 0, max: 100 }), "▂▂▃█▄");
}

#[test]
fn check_level_from_zero_min_range() {
    // 0..100 covers every value, so the result is the same as Fixed(0, 100)
    assert_eq!(render(&SAMPLE, BarScale::FromZeroMinRange { min: 0, max: 100 }), "▂▂▂▃▃▄▃▂");
    // a range smaller than the data is the same as FromZero
    assert_eq!(render(&SAMPLE, BarScale::FromZeroMinRange { min: 5, max: 10 }), "▃▃▃▅▆█▇▄");
}

#[test]
fn check_level_single_value() {
    assert_eq!(render(&[7], BarScale::FitData), "▄");
    assert_eq!(render(&[0], BarScale::FromZero), "▄");
}

#[test]
fn check_level_invalid_fixed_range() {
    assert_eq!(render(&[1, 50, 99], BarScale::Fixed { min: 10, max: 10 }), "▄▄▄");
    assert_eq!(render(&[1, 50, 99], BarScale::Fixed { min: 100, max: 0 }), "▄▄▄");
    assert_eq!(render(&[1.0, 50.0], BarScale::Fixed { min: f64::NAN, max: 10.0 }), "▄▄");
}

#[test]
fn check_level_gaps() {
    let values = [0.0, f64::NAN, 7.0, f64::INFINITY, 3.0, f64::NEG_INFINITY];
    assert_eq!(compute_range(&BarScale::<f64>::FitData, values.into_iter()), Some((0.0, 7.0)));
    assert_eq!(render(&values, BarScale::FitData), "▁ █ ▄ ");
}

#[test]
fn check_range_without_data() {
    assert_eq!(compute_range(&BarScale::<f32>::FitData, std::iter::empty()), None);
    assert_eq!(compute_range(&BarScale::<f32>::FromZero, [f64::NAN].into_iter()), None);
    assert_eq!(compute_range(&BarScale::Fixed { min: 0.0f32, max: 1.0 }, [f64::INFINITY].into_iter()), None);
}

#[test]
fn check_level_extreme_range() {
    // high - low does not fit in a f64
    assert_eq!(render(&[f64::MIN, 0.0, f64::MAX], BarScale::FitData), "▁▅█");
    assert_eq!(render(&[i128::MIN, 0, i128::MAX], BarScale::FitData), "▁▅█");
}

#[test]
fn check_plot_width_with_text() {
    assert_eq!(plot_width_with_text(20, 6, 3), Some(13));
    assert_eq!(plot_width_with_text(20, 6, 10), Some(9));
    // without values the space is still reserved
    assert_eq!(plot_width_with_text(20, 6, 0), Some(13));
    assert_eq!(plot_width_with_text(20, 0, 0), Some(19));
    // at least one column must be left for the bars
    assert_eq!(plot_width_with_text(8, 6, 3), Some(1));
    assert_eq!(plot_width_with_text(7, 6, 3), None);
    assert_eq!(plot_width_with_text(1, 0, 0), None);
    assert_eq!(plot_width_with_text(1, 255, 300), None);
}

#[test]
fn check_mean() {
    assert_eq!(mean(std::iter::empty()), None);
    assert!(mean([f64::NAN, f64::INFINITY].into_iter()).unwrap().is_nan());
    assert_eq!(mean([1.0, f64::NAN, 3.0].into_iter()), Some(2.0));
    assert_eq!(mean([10.0, 0.0, 0.0, 4.0].into_iter()), Some(3.5));
}

#[test]
fn check_visible_plot_width() {
    // the text is shorter than value_width, so the reservation stays at value_width
    assert_eq!(visible_plot_width(9, 6, |_| 4), Some(2));
    // a longer text narrows the window; the shorter text of that window does not widen it
    assert_eq!(visible_plot_width(20, 6, |columns| if columns > 10 { 10 } else { 3 }), Some(9));
    // the text and one bar do not fit
    assert_eq!(visible_plot_width(10, 0, |_| 20), None);
}

// ---------------------------------------------------------------- data

fn stored<T: Number + 'static>(s: &Sparkline<T>) -> Vec<T> {
    s.values().copied().collect()
}

#[test]
fn check_new() {
    run_in_app(|| {
        let s = Sparkline::<i32>::new(layout!("x:1,y:1,w:10"), sparkline::Flags::None);
        assert_eq!((s.count(), s.capacity(), s.last_value()), (0, 1024, None));
    });
}

#[test]
fn check_capacity_drops_oldest() {
    run_in_app(|| {
        let mut s = Sparkline::<i32>::new(layout!("x:1,y:1,w:10"), sparkline::Flags::None);
        s.add_values(0..2000);
        assert_eq!((s.count(), s.last_value()), (1024, Some(1999)));
        assert_eq!(s.values().next(), Some(&976));

        s.set_capacity(3);
        assert_eq!(stored(&s), [1997, 1998, 1999]);
        s.add_value(5);
        assert_eq!(stored(&s), [1998, 1999, 5]);
        s.add_values([6, 7]);
        assert_eq!(stored(&s), [5, 6, 7]);
        s.set_values([1, 2, 3, 4, 5]);
        assert_eq!(stored(&s), [3, 4, 5]);
        s.set_values([9]);
        assert_eq!(stored(&s), [9]);
        // a larger capacity keeps the existing values
        s.set_capacity(4);
        s.add_values([10, 11, 12]);
        assert_eq!(stored(&s), [9, 10, 11, 12]);
    });
}

#[test]
fn check_zero_capacity() {
    run_in_app(|| {
        let mut s = Sparkline::<i32>::new(layout!("x:1,y:1,w:10"), sparkline::Flags::None);
        s.add_values([1, 2, 3]);
        s.set_capacity(0);
        assert_eq!(s.capacity(), 1);
        assert_eq!(stored(&s), [3]);
        s.add_value(4);
        assert_eq!(stored(&s), [4]);
    });
}

#[test]
fn check_clear_keeps_settings() {
    // both rows must look the same: the second control is cleared after it was configured
    let script = "
        { screen.visible = false }
        Screen.Paint('clear keeps the scale, format, color and capacity')
        Screen.Assert(0x2C0F2FC158125309)
    ";
    run(40, 10, script, || {
        let mut w = window!("Test,d:f");
        for use_clear in [false, true] {
            let y = 1 + use_clear as i32;
            let mut s = Sparkline::<i32>::new(LayoutBuilder::new().x(1).y(y).width(20).height(1).build(), sparkline::Flags::ShowValue);
            s.set_scale(sparkline::BarScale::Fixed { min: 0, max: 100 });
            s.set_number_format(FormatNumber::new(10).suffix("%"));
            s.set_attr(Some(charattr!("yellow,black")));
            s.set_capacity(5);
            if use_clear {
                s.add_values([1, 2, 3]);
                s.clear();
                assert_eq!((s.count(), s.capacity(), s.last_value()), (0, 5, None));
            }
            s.add_values([90, 90, 10, 20, 30, 200, 40]);
            assert_eq!(s.count(), 5);
            w.add(s);
        }
        w
    });
}

// ---------------------------------------------------------------- painting

#[test]
fn check_paint_value_counts() {
    let script = "
        { screen.visible = false }
        Screen.Paint('no values, fewer values than columns, as many, more')
        Screen.Assert(0xF62BDB8B04FACFED)
    ";
    run(40, 10, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,x:1,y:0,w:10"));
        w.add(sparkline!("i32,values:[1,2,3,4],x:1,y:2,w:10"));
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8],x:1,y:4,w:8"));
        // the first three values are not visible, so they do not change the scale
        w.add(sparkline!("i32,values:[900,-900,900,1,2,3,4,5,6,7,8],x:1,y:6,w:8"));
        w
    });
}

#[test]
fn check_height_is_always_one() {
    #[Window(events = TimerEvents, internal = true)]
    struct Probe {
        one: Handle<Sparkline<i32>>,
        tall: Handle<Sparkline<i32>>,
        anchored: Handle<Sparkline<i32>>,
    }
    impl Probe {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Test,d:f"),
                one: Handle::None,
                tall: Handle::None,
                anchored: Handle::None,
            };
            w.one = w.add(sparkline!("i32,x:1,y:1,w:8,h:1"));
            w.tall = w.add(sparkline!("i32,x:1,y:3,w:8,h:5"));
            // top and bottom anchors would otherwise stretch the control over the parent
            w.anchored = w.add(sparkline!("i32,l:1,r:1,t:1,b:1"));
            if let Some(timer) = w.timer() {
                timer.start(std::time::Duration::from_secs(1));
            }
            w
        }
    }
    impl TimerEvents for Probe {
        fn on_update(&mut self, _ticks: u64) -> EventProcessStatus {
            for handle in [self.one, self.tall, self.anchored] {
                let sparkline = self.control_mut(handle).expect("sparkline");
                assert_eq!(sparkline.size().height, 1);
            }
            // the anchored sparkline was laid out, so its width is the parent width minus the margins
            let anchored = self.anchored;
            let anchored = self.control_mut(anchored).expect("anchored");
            assert!(anchored.size().width > 1);
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Timer.Tick(1)
    ";
    App::new().size(Size::new(20, 12)).debug_script(script).window(Probe::new).run().unwrap();
}

#[test]
fn check_paint_show_value() {
    let script = "
        { screen.visible = false }
        Screen.Paint('value text')
        Screen.Assert(0xF45448C15396AD03)
    ";
    run(40, 14, script, || {
        let mut w = window!("Test,d:f");
        // no values: no text, only the background
        w.add(sparkline!("i32,flags:ShowValue,x:1,y:0,w:20"));
        // default format for integers and for floating-point values
        w.add(sparkline!("i32,values:[900,1500,1234],flags:ShowValue,x:1,y:1,w:20"));
        w.add(sparkline!("f64,values:[1.0,2.0,1.5],flags:ShowValue,x:1,y:2,w:20"));
        // text wider than value_width
        w.add(sparkline!("i32,values:[1,2,1234567],flags:ShowValue,x:1,y:3,w:20"));
        // small reserved width
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8,9],vw:0,flags:ShowValue,x:1,y:4,w:8"));
        // only one column left for the bars
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8,9],flags:ShowValue,x:1,y:5,w:8"));
        // too narrow: no text, and the bars use the full width
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8,9],flags:ShowValue,x:1,y:6,w:7"));
        // too narrow only because the text is long
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8,9,1234567],flags:ShowValue,x:1,y:7,w:10"));
        // gaps: in the middle and as the newest value
        let mut gap = Sparkline::<f32>::new(layout!("x:1,y:8,w:20"), sparkline::Flags::ShowValue);
        gap.add_values([1.0, 2.0, f32::NAN, 3.0, f32::INFINITY, 4.0]);
        w.add(gap);
        let mut gap = Sparkline::<f32>::new(layout!("x:1,y:9,w:20"), sparkline::Flags::ShowValue);
        gap.add_values([1.0, 2.0, 3.0, f32::NAN]);
        w.add(gap);
        // only gaps
        let mut gap = Sparkline::<f32>::new(layout!("x:1,y:10,w:20"), sparkline::Flags::ShowValue);
        gap.add_values([f32::NAN, f32::NAN]);
        w.add(gap);
        // the width of a text is measured in characters, not in bytes
        let mut s = Sparkline::<i32>::new(layout!("x:1,y:11,w:20"), sparkline::Flags::ShowValue);
        s.set_number_format(FormatNumber::new(10).suffix("°C"));
        s.add_values([18, 21, 19]);
        w.add(s);
        w
    });
}

#[test]
fn check_paint_colors() {
    let script = "
        { screen.visible = false }
        Screen.Paint('theme color, custom color, disabled, disabled with a custom color')
        Screen.Assert(0x6E76E47F67BE5B89)
    ";
    run(40, 10, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,values:[1,2,3,4],flags:ShowValue,x:1,y:0,w:20"));
        w.add(sparkline!("i32,values:[1,2,3,4],color:'yellow,red',flags:ShowValue,x:1,y:1,w:20"));
        w.add(sparkline!("i32,values:[1,2,3,4],flags:ShowValue,enabled:false,x:1,y:2,w:20"));
        w.add(sparkline!("i32,values:[1,2,3,4],color:'yellow,red',flags:ShowValue,enabled:false,x:1,y:3,w:20"));
        w
    });
}

#[test]
fn check_set_attr_none_restores_theme_color() {
    let script = "
        { screen.visible = false }
        Screen.Paint('both use the theme color')
        Screen.Assert(0x687AADD685B09B99)
    ";
    run(20, 10, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,values:[1,2,3,4],x:1,y:0,w:10"));
        let mut s = sparkline!("i32,values:[1,2,3,4],color:red,x:1,y:1,w:10");
        s.set_attr(None);
        w.add(s);
        w
    });
}

#[test]
fn check_resize_reveals_older_values() {
    let script = "
        { screen.visible = false }
        Screen.Paint('only the newest values are visible')
        Screen.Assert(0xDB2F71AD8F476E8E)
        Terminal.Resize(20,10)
        Screen.Paint('all values are visible, and the scale includes the old ones')
        Screen.Assert(0xA37FDA50E67DE75)
        Terminal.Resize(12,10)
        Screen.Paint('same as the first one')
        Screen.Assert(0xDB2F71AD8F476E8E)
    ";
    run(12, 10, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,values:[100,50,1,2,3,4,5,6,7,8],l:1,r:1,t:1"));
        w
    });
}

#[test]
fn check_live_updates() {
    #[Window(events = TimerEvents, internal = true)]
    struct Monitor {
        cpu: Handle<Sparkline<u32>>,
    }
    impl Monitor {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Monitor,d:f"),
                cpu: Handle::None,
            };
            w.cpu = w.add(sparkline!("u32,values:[1,2,1000],x:1,y:1,w:4"));
            if let Some(timer) = w.timer() {
                timer.start(std::time::Duration::from_secs(1));
            }
            w
        }
    }
    impl TimerEvents for Monitor {
        fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
            let h = self.cpu;
            if let Some(cpu) = self.control_mut(h) {
                cpu.add_value(ticks as u32);
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Timer.Tick(3)
        Screen.Paint('1000, 1, 2, 3: the spike is still visible')
        Screen.Assert(0x427468D599F9DFFD)
        Timer.Tick(1)
        Screen.Paint('1, 2, 3, 4: the spike no longer affects the scale')
        Screen.Assert(0x2C344132102BA9FC)
    ";
    App::new().size(Size::new(20, 10)).debug_script(script).window(Monitor::new).run().unwrap();
}

#[test]
fn check_tab_skips_control() {
    let script = "
        { screen.visible = false }
        Screen.Paint('the first button has the focus')
        Screen.Assert(0xA3510525D3DD1B03)
        Keyboard.Press(Tab)
        Screen.Paint('the second button has the focus')
        Screen.Assert(0xFE3CDE79AE2F85BF)
        Keyboard.Press(Tab)
        Screen.Paint('back to the first button')
        Screen.Assert(0xA3510525D3DD1B03)
        Mouse.Click(5,3,left)
        Screen.Paint('a click on the sparkline does not move the focus')
        Screen.Assert(0xA3510525D3DD1B03)
    ";
    run(30, 10, script, || {
        let mut w = window!("Test,d:f");
        let first = w.add(button!("First,x:1,y:0,w:10,type:Flat"));
        w.add(sparkline!("i32,values:[1,2,3,4,5,6,7,8],x:1,y:2,w:10"));
        w.add(button!("Second,x:1,y:4,w:10,type:Flat"));
        w.request_focus_for_control(first);
        w
    });
}

#[test]
fn check_paint_braille() {
    let script = "
        { screen.visible = false }
        Screen.Paint('block, Braille, and the lower-case alias of Braille')
        Screen.Assert(0x334C61057C996259)
    ";
    run(40, 8, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],x:1,y:0,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],style:Braille,x:1,y:2,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],style:braille,x:11,y:2,w:8"));
        w
    });
}

#[test]
fn check_paint_displayed_value() {
    // width 9 and value width 6 leave 2 columns: the visible mean is the last two values
    let script = "
        { screen.visible = false }
        Screen.Paint('last 4.00, visible mean 2.00, stored mean 3.50')
        Screen.Assert(0xFE70C124B8E3FFE)
    ";
    run(30, 8, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("f64,values:[10.0,0.0,0.0,4.0],displayed-value:Last,flags:ShowValue,x:1,y:0,w:9"));
        w.add(sparkline!("f64,values:[10.0,0.0,0.0,4.0],displayed-value:VisibleAverage,flags:ShowValue,x:1,y:2,w:9"));
        w.add(sparkline!("f64,values:[10.0,0.0,0.0,4.0],displayedvalue:average,flags:ShowValue,x:1,y:4,w:9"));
        w
    });
}

#[test]
fn check_paint_heatmap() {
    let script = "
        { screen.visible = false }
        Screen.Paint('HeatMap and its heat-map alias')
        Screen.Assert(0x5920FB5778265311)
    ";
    run(40, 8, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],style:HeatMap,x:1,y:0,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],style:heat-map,x:1,y:2,w:8"));
        w
    });
}

// ---------------------------------------------------------------- sparkline! macro

#[test]
fn check_macro_defaults() {
    run_in_app(|| {
        let s = sparkline!("i32,x:1,y:1,w:20");
        assert_eq!((s.count(), s.capacity()), (0, 1024));
        let s = sparkline!("class:f32,values:[],x:1,y:1,w:20");
        assert_eq!(s.count(), 0);
    });
}

#[test]
fn check_macro_capacity_is_set_before_values() {
    run_in_app(|| {
        // only the newest values that fit in the capacity are kept
        let s = sparkline!("type:i32,values:[1,2,3,4,5],capacity:3,x:1,y:1,w:20");
        assert_eq!(s.capacity(), 3);
        assert_eq!(stored(&s), [3, 4, 5]);
        let s = sparkline!("type:f64,data:[-1.5,2.0,3e2],capacity:5000,x:1,y:1,w:20");
        assert_eq!(s.capacity(), 5000);
        assert_eq!(stored(&s), [-1.5, 2.0, 300.0]);
    });
}

#[test]
fn check_macro_parameters() {
    // every pair of rows uses the two names of the same parameters and must look the same
    let script = "
        { screen.visible = false }
        Screen.Paint('all parameters and aliases')
        Screen.Assert(0xF332EE7047187119)
    ";
    run(40, 14, script, || {
        let mut w = window!("Test,d:f");
        w.add(sparkline!("u32,values:[10,20,30,200,40],scale:Fixed(0,100),nf:{dec,suffix:'%'},vw:4,color:green,flags:ShowValue,x:1,y:0,w:20"));
        w.add(sparkline!("type:u32,data:[10,20,30,200,40],scale:fix(0,100),numeric-format:{dec,suffix:'%'},value-width:4,attr:{green},flags:[ShowValue],x:1,y:1,w:20"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],scale:FitData,x:1,y:3,w:8"));
        w.add(sparkline!("class:i32,values:[10,14,9,22,30,41,35,18],scale:fit,x:1,y:4,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],scale:FromZero,x:1,y:6,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],scale:zero,x:1,y:7,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],scale:FromZeroMinRange(0,100),x:1,y:9,w:8"));
        w.add(sparkline!("i32,values:[10,14,9,22,30,41,35,18],scale:zero-min-range(0,100),x:1,y:10,w:8"));
        // hidden
        w.add(sparkline!("i32,values:[1,2,3],visible:false,x:1,y:11,w:8"));
        w
    });
}
