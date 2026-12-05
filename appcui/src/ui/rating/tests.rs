use crate::prelude::*;

#[test]
fn check_rating_creation_types_and_flags() {
    let script = "
{ screen.visible = false }
        Screen.Paint('rating types and flags')
        Screen.Assert(0x8DD6AB4AAD219AE1)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(rating!("value:0,max:5,x:1,y:1,w:10"));
        w.add(rating!("value:3,max:5,x:1,y:2,w:10"));
        w.add(rating!("value:5,max:5,x:1,y:3,w:10"));
        w.add(rating!("value:3,max:5,type:Circles,x:1,y:4,w:10"));
        w.add(rating!("value:3,max:5,type:Asterix,x:1,y:5,w:10"));
        w.add(rating!("value:3,max:5,type:Hearts,x:1,y:6,w:10"));
        w.add(rating!("value:3,max:5,flags:ShowValue,x:14,y:2,w:12"));
        w.add(rating!("value:3,max:5,flags:Spaced,x:14,y:3,w:12"));
        w.add(rating!("value:3,max:5,flags:ShowValue+Spaced,x:14,y:4,w:20"));
        w.add(rating!("value:3,max:5,enabled:false,x:14,y:5,w:10"));
        w
    }).run().unwrap();
}

#[test]
fn check_rating_clamping() {
    let script = "
{ screen.visible = false }
        Screen.Paint('rating clamping')
        Screen.Assert(0x72EF3FAE58142515)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        // max is clamped to 1..=10: 0 becomes 1, 15 becomes 10.
        w.add(rating!("value:0,max:0,x:1,y:1,w:12"));
        w.add(rating!("value:0,max:15,x:1,y:2,w:12"));
        // a value above max is clamped to max.
        w.add(rating!("value:9,max:3,x:1,y:3,w:12"));
        // set_max re-clamps the value and never raises events
        let mut r = Rating::new(4, 5, layout!("x:1,y:4,w:6"));
        assert_eq!((r.value(), r.max()), (4, 5));
        r.set_max(2);
        assert_eq!((r.value(), r.max()), (2, 2));
        r.set_value(9);
        assert_eq!(r.value(), 2);
        r.clear();
        assert_eq!(r.value(), 0);
        w
    }).run().unwrap();
}

#[test]
fn check_rating_keyboard() {
    #[Window(events = RatingEvents, internal = true)]
    struct MyWin {
        r: Handle<Rating>,
        lb: Handle<Label>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Rating,a:c,w:40,h:10"),
                r: Handle::None,
                lb: Handle::None,
            };
            win.r = win.add(rating!("value:3,max:5,x:2,y:2,w:10"));
            win.lb = win.add(Label::new("", layout!("x:2,y:0,w:35")));
            win
        }
        fn set_label_text(&mut self, txt: &str) {
            let h = self.lb;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(txt);
            }
        }
    }
    impl RatingEvents for MyWin {
        fn on_value_changed(&mut self, _: Handle<Rating>, value: u8) -> EventProcessStatus {
            self.set_label_text(format!("Value: {value}").as_str());
            EventProcessStatus::Processed
        }
    }

    let script = "
{ screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x788CA4C1695FEB59)
        Keyboard.Press(Right)
        // the label should say: Value: 4
        Screen.Paint('right arrow')
        Screen.Assert(0x3A8484D6993EF4CD)
        Keyboard.Press(Left)
        // the label should say: Value: 3
        Screen.Paint('left arrow')
        Screen.Assert(0xBCC4A33DE2D9C2C7)
        Keyboard.Press(End)
        // the label should say: Value: 5
        Screen.Paint('end key')
        Screen.Assert(0xDE595006ABB2324D)
        Keyboard.Press(Right)
        // the label still says: Value: 5 (no event at the edge)
        Screen.Paint('right at max')
        Screen.Assert(0xDE595006ABB2324D)
        Keyboard.Press(Home)
        // the label should say: Value: 0
        Screen.Paint('home key')
        Screen.Assert(0x3FE6951A9B081089)
        Keyboard.Press(Left)
        // the label still says: Value: 0 (no event at the edge)
        Screen.Paint('left at zero')
        Screen.Assert(0x3FE6951A9B081089)
        Keyboard.Press(4)
        // the label should say: Value: 4
        Screen.Paint('digit 4')
        Screen.Assert(0x3A8484D6993EF4CD)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_rating_mouse() {
    #[Window(events = RatingEvents, internal = true)]
    struct MyWin {
        r: Handle<Rating>,
        lb: Handle<Label>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Rating,a:c,w:40,h:10"),
                r: Handle::None,
                lb: Handle::None,
            };
            win.r = win.add(rating!("value:2,max:5,x:2,y:2,w:10"));
            win.lb = win.add(Label::new("", layout!("x:2,y:0,w:35")));
            win
        }
        fn set_label_text(&mut self, txt: &str) {
            let h = self.lb;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(txt);
            }
        }
    }
    impl RatingEvents for MyWin {
        fn on_value_changed(&mut self, _: Handle<Rating>, value: u8) -> EventProcessStatus {
            self.set_label_text(format!("Value: {value}").as_str());
            EventProcessStatus::Processed
        }
    }

    // The rating sits at window column 2 (layout x:2 inside a centered 40x10 window
    // on a 60-wide screen => screen x is 10 + 2 = 12), row 2 => screen y is 4.
    let script = "
{ screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x30B1E0AD0E142690)
        Mouse.Move(14,4)
        // the hover previews glyph 3
        Screen.Paint('hover on glyph 3')
        Screen.Assert(0xBFAC503DDCE02B94)
        Mouse.Click(14,4,left)
        // the label should say: Value: 3
        Screen.Paint('clicked glyph 3')
        Screen.Assert(0x613640896FBFECBD)
        Mouse.Click(14,4,left)
        // the label should say: Value: 0 (click again to clear)
        Screen.Paint('clicked glyph 3 again')
        Screen.Assert(0x286A4D3A68E7F6E3)
        Mouse.Move(15,4)
        Screen.Assert(0x478E9F781BD8985)
        Mouse.Click(13,4,left)
        // the label should say: Value: 2
        Screen.Paint('clicked glyph 2')
        Screen.Assert(0x7C0DF050EF0B5052)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_rating_spaced_hit_testing() {
    let script = "
{ screen.visible = false }
        Screen.Paint('spaced rating')
        Screen.Assert(0x1E71EDF81C5FF805)
        Mouse.Move(13,4)
        Screen.Assert(0x1281E4CC291DFD26)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(rating!("value:3,max:5,flags:Spaced,x:2,y:2,w:12"));
        w
    }).run().unwrap();
}

#[test]
fn check_rating_readonly() {
    let script = "
{ screen.visible = false }
        Screen.Paint('read only rating')
        Screen.Assert(0xD7FB9AA4D754E431)
        Keyboard.Press(Right)
        // the value does not change: the control is skipped by Tab and ignores keys
        Screen.Paint('right arrow on read only')
        Screen.Assert(0xD7FB9AA4D754E431)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(rating!("value:3,max:5,flags:ReadOnly,x:2,y:2,w:10"));
        w
    }).run().unwrap();
}

#[test]
fn check_rating_narrow_control_drops_value_text() {
    let script = "
{ screen.visible = false }
        Screen.Paint('narrow rating')
        Screen.Assert(0xD7FB9AA4D754E431)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:10"), window::Flags::None);
        // The glyph row needs 5 cells and the value text 4 more; with 6 cells the
        // glyphs are drawn and the text is dropped.
        w.add(rating!("value:3,max:5,flags:ShowValue,x:2,y:2,w:6"));
        w
    }).run().unwrap();
}
