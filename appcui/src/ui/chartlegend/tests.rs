use crate::prelude::*;
use std::ops::DerefMut;

fn in_app(test: impl FnOnce() + 'static) {
    App::new()
        .size(Size::new(60, 12))
        .debug_script("{ screen.visible = false }")
        .window(|| {
            test();
            window!("Test,d:f")
        })
        .run()
        .unwrap();
}

fn paint(legend: &ChartLegend) -> Surface {
    let size = legend.size();
    let mut surface = Surface::new(size.width, size.height);
    legend.on_paint(&mut surface, &Theme::new(Themes::Default));
    surface
}

fn rows(legend: &ChartLegend) -> Vec<String> {
    let surface = paint(legend);
    let size = surface.size();
    (0..size.height as i32)
        .map(|y| {
            let row: String = (0..size.width as i32).map(|x| surface.char(x, y).unwrap().code).collect();
            row.trim_end().to_string()
        })
        .collect()
}

fn attr(surface: &Surface, x: i32, y: i32) -> CharAttribute {
    let ch = surface.char(x, y).unwrap();
    CharAttribute::new(ch.foreground, ch.background, ch.flags)
}

const MONTHS: [&str; 6] = ["January", "Feb", "Mar", "Apr", "May", "Jun"];

// a control that is not part of a window has no size until it is set
fn sized(mut legend: ChartLegend, width: u16, height: u16) -> ChartLegend {
    legend.set_size(width, height);
    legend.deref_mut().layout.update(80, 30);
    legend
}

fn legend(arrangement: chartlegend::Arrangement) -> ChartLegend {
    let mut legend = sized(ChartLegend::new(layout!("x:0,y:0,w:58,h:6"), arrangement), 58, 6);
    legend.add_entries(MONTHS);
    legend
}

#[test]
fn check_arrangements() {
    use chartlegend::Arrangement;
    in_app(|| {
        let mut c = legend(Arrangement::Row);
        assert_eq!(c.entries_count(), 6);
        assert_eq!(rows(&c), ["■ January   ■ Feb   ■ Mar   ■ Apr   ■ May   ■ Jun", "", "", "", "", ""]);
        c.set_arrangement(Arrangement::Column);
        assert_eq!(c.arrangement(), Arrangement::Column);
        assert_eq!(rows(&c), ["■ January", "■ Feb", "■ Mar", "■ Apr", "■ May", "■ Jun"]);
        c.set_arrangement(Arrangement::Grid(3));
        assert_eq!(rows(&c), ["■ January   ■ Feb   ■ Mar", "■ Apr       ■ May   ■ Jun", "", "", "", ""]);
        // the last row is not full
        c.set_arrangement(Arrangement::Grid(4));
        assert_eq!(rows(&c), ["■ January   ■ Feb   ■ Mar   ■ Apr", "■ May       ■ Jun", "", "", "", ""]);
        // more columns than entries
        c.set_arrangement(Arrangement::Grid(u16::MAX));
        assert_eq!(rows(&c)[0], "■ January   ■ Feb   ■ Mar   ■ Apr   ■ May   ■ Jun");
        c.set_arrangement(Arrangement::Grid(0));
        assert_eq!(rows(&c), ["■ January", "■ Feb", "■ Mar", "■ Apr", "■ May", "■ Jun"]);
    });
}

#[test]
fn check_empty_legend() {
    use chartlegend::Arrangement;
    in_app(|| {
        for arrangement in [Arrangement::Row, Arrangement::Column, Arrangement::Grid(3)] {
            let mut c = legend(arrangement);
            c.clear();
            assert_eq!(c.entries_count(), 0);
            assert_eq!(rows(&c), [""; 6]);
            c.on_mouse_event(&MouseEvent::Over(Point::new(0, 0)));
            c.add_entry("New");
            assert_eq!(rows(&c)[0], "■ New");
        }
    });
}

#[test]
fn check_long_marker() {
    // a marker keeps the characters that fit in 14 bytes: 4 of 3 bytes, or 3 of 4 bytes
    in_app(|| {
        let mut c = sized(ChartLegend::new(layout!("x:0,y:0,w:20,h:2"), chartlegend::Arrangement::Column), 20, 2);
        c.add_entry(chartlegend::EntryBuilder::new("Bar").marker("▒▒▒▒▒▒").build());
        c.add_entry(chartlegend::EntryBuilder::new("Ducks").marker("🦆🦆🦆🦆").build());
        assert_eq!(rows(&c), ["▒▒▒▒ Bar", "🦆 🦆 🦆  Ducks"]);
    });
}

#[test]
fn check_markers() {
    in_app(|| {
        let mut c = sized(ChartLegend::new(layout!("x:0,y:0,w:40,h:4"), chartlegend::Arrangement::Grid(2)), 40, 4);
        for (marker, label) in [("▒▒", "January"), ("▓▓", "February"), ("🦆", "Duck"), ("x", "Other"), ("", "No marker"), ("🐎", "馬")] {
            c.add_entry(chartlegend::EntryBuilder::new(label).marker(marker).build());
        }
        // a wide character is followed by the cell that it covers
        assert_eq!(rows(&c), ["▒▒ January   ▓▓ February", "🦆  Duck      x Other", "No marker    🐎  馬", ""]);
    });
}

#[test]
fn check_clipped_entries() {
    in_app(|| {
        let mut c = sized(ChartLegend::new(layout!("x:0,y:0,w:6,h:1"), chartlegend::Arrangement::Row), 6, 1);
        c.add_entry("ABCDEFGH");
        c.add_entry("Outside");
        assert_eq!(rows(&c), ["■ ABCD"]);
        // only the first half of the second duck fits
        c.clear();
        c.add_entry(chartlegend::EntryBuilder::new("abc🦆").marker("").build());
        assert_eq!(rows(&c), ["abc🦆"]);
        c.clear();
        c.add_entry(chartlegend::EntryBuilder::new("abcde🦆").marker("").build());
        assert_eq!(rows(&c), ["abcde"]);
    });
}

#[test]
fn check_colors() {
    in_app(|| {
        let theme = Theme::new(Themes::Default);
        let red = CharAttribute::with_color(Color::Red, Color::White);
        let mut c = legend(chartlegend::Arrangement::Column);
        c.clear();
        c.add_entries(["A", "B", "C", "D", "E"]);
        c.add_entry(chartlegend::EntryBuilder::new("F").attr(red).build());
        let s = paint(&c);
        for y in 0..5 {
            assert_eq!(attr(&s, 0, y).foreground, theme.chart.bar[y as usize % 4].foreground);
            assert_eq!(attr(&s, 2, y).foreground, theme.text.normal.foreground);
        }
        assert_eq!(attr(&s, 0, 5), red);
        assert_eq!(attr(&s, 2, 5).foreground, theme.text.normal.foreground);

        let bold = CharAttribute::new(Color::Yellow, Color::Black, CharFlags::Bold);
        assert_eq!(c.text_attr(), None);
        c.set_text_attr(Some(bold));
        assert_eq!(c.text_attr(), Some(bold));
        let s = paint(&c);
        assert_eq!(attr(&s, 0, 5), red);
        assert_eq!(attr(&s, 2, 5), bold);

        c.set_enabled(false);
        let s = paint(&c);
        assert_eq!(attr(&s, 0, 5).foreground, theme.text.inactive.foreground);
        assert_eq!(attr(&s, 2, 5).foreground, theme.text.inactive.foreground);
    });
}

#[test]
fn check_macro() {
    use chartlegend::Arrangement;
    in_app(|| {
        let c = chartlegend!("x:0,y:0,w:10,h:1");
        assert_eq!(c.arrangement(), Arrangement::Row);
        assert_eq!(c.entries_count(), 0);
        assert_eq!(chartlegend!("d:f,entries:[]").entries_count(), 0);
        assert_eq!(chartlegend!("d:f,arrangement:row").arrangement(), Arrangement::Row);
        assert_eq!(chartlegend!("d:f,arrangement:Column").arrangement(), Arrangement::Column);
        assert_eq!(chartlegend!("d:f,arrangement:Grid(3)").arrangement(), Arrangement::Grid(3));

        let c = chartlegend!("x:0,y:0,w:40,h:2,arrangement:Grid(2),items:[CPU,'Video card',{RAM},{text:'Disk, C:',marker:'▓▓'}]");
        let c = sized(c, 40, 2);
        assert_eq!(rows(&c), ["■ CPU   ■ Video card", "■ RAM   ▓▓ Disk, C:"]);

        let c = chartlegend!(
            "x:0,y:0,w:40,h:1,text-attr:{yellow,black,flags:Bold},entries:[
                {Duck, marker: '🦆', color: red, description: 'A bird, not a plane'},
                {caption: Horse, symbol: '🐎', attr: {fore: green, back: white}, tooltip: 'Runs'}
            ]"
        );
        let c = sized(c, 40, 1);
        assert_eq!(rows(&c), ["🦆  Duck   🐎  Horse"]);
        assert_eq!(c.text_attr(), Some(CharAttribute::new(Color::Yellow, Color::Black, CharFlags::Bold)));
        assert_eq!(c.entries[0].attr, Some(CharAttribute::with_fore_color(Color::Red)));
        assert_eq!(c.entries[0].description, "A bird, not a plane");
        assert_eq!(c.entries[1].attr, Some(CharAttribute::with_color(Color::Green, Color::White)));
        assert_eq!(c.entries[1].description, "Runs");
        assert_eq!(
            chartlegend!("d:f,text-color:{fore:red}").text_attr(),
            Some(CharAttribute::with_fore_color(Color::Red))
        );
        assert!(!chartlegend!("d:f,enabled:false").is_enabled());
    });
}

#[test]
fn check_hovered_entry() {
    in_app(|| {
        let mut c = chartlegend!("x:0,y:0,w:14,h:2,arrangement:Grid(2),entries:[{Duck,marker:'🦆',desc:Bird},{Horse},{Cat},{Dog}]");
        let mut over = |x, y| {
            let processed = c.on_mouse_event(&MouseEvent::Over(Point::new(x, y))) == EventProcessStatus::Processed;
            (processed, c.hovered)
        };
        // both cells of the marker, the space after it and the label
        assert_eq!(over(0, 0), (true, Some(0)));
        assert_eq!(over(1, 0), (false, Some(0)));
        assert_eq!(over(6, 0), (false, Some(0)));
        // the space between columns
        assert_eq!(over(7, 0), (true, None));
        assert_eq!(over(9, 0), (false, None));
        assert_eq!(over(10, 0), (true, Some(1)));
        assert_eq!(over(4, 1), (true, Some(2)));
        // after the end of a label that is shorter than its column
        assert_eq!(over(5, 1), (true, None));
        assert_eq!(over(10, 1), (true, Some(3)));
        assert_eq!(over(0, 2), (true, None));
        assert_eq!(over(0, 0), (true, Some(0)));
        c.on_mouse_event(&MouseEvent::Leave);
        assert_eq!(c.hovered, None);
        // the entries move, so nothing is hovered until the next mouse event
        c.on_mouse_event(&MouseEvent::Over(Point::new(0, 0)));
        c.set_arrangement(chartlegend::Arrangement::Column);
        assert_eq!(c.hovered, None);
    });
}

#[test]
fn check_tooltip() {
    let script = "
        { screen.visible = false }
        Screen.Paint('no tooltip')
        Screen.Assert(0x7786D0FB1A0A4F1D)
        Mouse.Move(4,4)
        Screen.Paint('tooltip for CPU')
        Screen.Assert(0x839F9163FBCD9EB4)
        Mouse.Move(12,4)
        Screen.Paint('GPU has no description: no tooltip')
        Screen.Assert(0x7786D0FB1A0A4F1D)
        Mouse.Move(20,4)
        Screen.Paint('tooltip for RAM')
        Screen.Assert(0x39A9559495E92960)
        Mouse.Move(40,8)
        Screen.Paint('outside the legend: no tooltip')
        Screen.Assert(0x7786D0FB1A0A4F1D)
    ";
    App::new()
        .size(Size::new(50, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Test,d:f");
            w.add(chartlegend!(
                "x:1,y:3,w:40,h:1,entries:[{CPU,description:'Processor usage'},GPU,{RAM,description:'Memory usage'}]"
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_legend_does_not_take_the_focus() {
    let script = "
        { screen.visible = false }
        Screen.Paint('second checkbox has the focus')
        Screen.Assert(0xC8B592CCA9BE2E4D)
        Mouse.Click(5,3,left)
        Keyboard.Press(Space)
        Screen.Paint('second checkbox is still focused after a click on the legend, now checked')
        Screen.Assert(0x7F62D2D046ECAEF)
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('Tab moves from the second checkbox to the first one: both are checked')
        Screen.Assert(0xFFC56BBAFD8A828D)
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('Tab skips the legend: the second checkbox is unchecked')
        Screen.Assert(0x32628F0A8305800F)
    ";
    App::new()
        .size(Size::new(40, 8))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Test,d:f");
            w.add(checkbox!("First,x:1,y:1,w:20"));
            w.add(chartlegend!("x:1,y:2,w:30,h:1,entries:[{CPU,description:'Processor usage'},GPU]"));
            w.add(checkbox!("Second,x:1,y:3,w:20"));
            w
        })
        .run()
        .unwrap();
}
