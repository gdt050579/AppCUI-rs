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
fn check_rating_ten_stars_all_selected() {
    let script = "
        { screen.visible = false }
        Screen.Paint('ten stars, all selected')
        Screen.Assert(0x12701208301B2768)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        let rating = Rating::new(10, 10, layout!("x:1,y:1,w:12"));
        assert_eq!((rating.value(), rating.max()), (10, 10));
        w.add(rating);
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
    // The row starts at screen column 13: glyphs at 13, 15, 17, 19 and 21, gaps on the even columns.
    let script = "
        { screen.visible = false }
        Screen.Paint('spaced rating')
        Screen.Assert(0x1E71EDF81C5FF805)
        Mouse.Move(13,4)
        // glyph 1 is a single mark, so no gap is inside the preview
        Screen.Paint('hover glyph 1')
        Screen.Assert(0x1281E4CC291DFD26)
        Mouse.Move(14,4)
        // a gap is not a hit, so the preview clears
        Screen.Paint('gap is not a hit')
        Screen.Assert(0x1E71EDF81C5FF805)
        Mouse.Move(17,4)
        // glyph 3 colors the two gaps between the previewed marks
        Screen.Paint('hover glyph 3')
        Screen.Assert(0x9258E64FE80C48FE)
        Mouse.Move(21,4)
        // glyph 5 colors every gap between the marks
        Screen.Paint('hover glyph 5')
        Screen.Assert(0x19DD1F60C154B9AA)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(rating!("value:3,max:5,flags:Spaced,x:2,y:2,w:12"));
        w
    }).run().unwrap();
}

#[test]
fn check_rating_mouse_drag() {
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

    // Glyphs are screen columns 13..=17. A drag presses the start cell, then
    // drags to the end cell. Pressing the current value clears it; the drag
    // then sets the value when it lands on a glyph and leaves it when it misses.
    let script = "
        { screen.visible = false }
        Mouse.Drag(13,4,17,4)
        // press glyph 1 (value becomes 1), drag to glyph 5 -> Value: 5
        Screen.Paint('drag onto glyph 5')
        Screen.Assert(0xDE595006ABB2324D)
        Mouse.Drag(17,4,15,4)
        // press glyph 5 clears it, drag to glyph 3 -> Value: 3
        Screen.Paint('drag onto glyph 3')
        Screen.Assert(0xBCC4A33DE2D9C2C7)
        Mouse.Drag(16,4,30,4)
        // press glyph 4 (value becomes 4), drag misses the marks -> Value: 4
        Screen.Paint('drag misses the marks')
        Screen.Assert(0x3A8484D6993EF4CD)
        Mouse.Drag(16,4,30,4)
        // press glyph 4 clears it, drag misses -> Value: 0
        Screen.Paint('drag miss keeps the cleared value')
        Screen.Assert(0x3FE6951A9B081089)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_rating_mouse_drag_spaced_gap() {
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
            win.r = win.add(rating!("value:3,max:5,flags:Spaced,x:2,y:2,w:12"));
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

    // Spaced glyphs are columns 13, 15, 17, 19 and 21. The even columns are gaps,
    // and a drag that ends on a gap does not change the value.
    let script = "
        { screen.visible = false }
        Mouse.Drag(13,4,14,4)
        // press glyph 1 (value becomes 1), drag onto the following gap -> Value: 1
        Screen.Paint('drag onto a gap')
        Screen.Assert(0x7D5502AA5EBCC5E9)
        Mouse.Drag(15,4,21,4)
        // press glyph 2 (value becomes 2), drag to glyph 5 -> Value: 5
        Screen.Paint('drag onto glyph 5')
        Screen.Assert(0x5BE6CBE3109ADC4D)
        Mouse.Drag(21,4,16,4)
        // press glyph 5 clears it, drag onto a gap -> Value: 0
        Screen.Paint('drag from current onto a gap')
        Screen.Assert(0xE3827A89BD2EF681)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_rating_mouse_wheel() {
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

    // The pointer rests on the marks. Each notch changes the value by one,
    // and further notches at either end leave it there.
    let script = "
        { screen.visible = false }
        Mouse.Scroll(15,4,up,1)
        // Value: 3
        Screen.Paint('wheel up')
        Screen.Assert(0xE8E84C886CFFD134)
        Mouse.Scroll(15,4,up,10)
        // Value: 5
        Screen.Paint('wheel up clamps at max')
        Screen.Assert(0xB89E513B265FECEE)
        Mouse.Scroll(15,4,up,1)
        // still Value: 5
        Screen.Paint('wheel up at max')
        Screen.Assert(0xB89E513B265FECEE)
        Mouse.Scroll(15,4,down,1)
        // Value: 4
        Screen.Paint('wheel down')
        Screen.Assert(0x621AF8103ABAFDC8)
        Mouse.Scroll(15,4,down,20)
        // Value: 0
        Screen.Paint('wheel down clamps at zero')
        Screen.Assert(0x559787F827CE1677)
        Mouse.Scroll(15,4,down,1)
        // still Value: 0
        Screen.Paint('wheel down at zero')
        Screen.Assert(0x559787F827CE1677)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_rating_mouse_leave() {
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

    // Hover paints the preview. Leaving the control clears it, so the screen
    // matches the frame from before the pointer arrived.
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x30B1E0AD0E142690)
        Mouse.Move(15,4)
        Screen.Paint('hover glyph 3')
        Screen.Assert(0xDAB4672EBB8E759E)
        Mouse.Move(0,0)
        Screen.Paint('pointer left the control')
        Screen.Assert(0x30B1E0AD0E142690)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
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
