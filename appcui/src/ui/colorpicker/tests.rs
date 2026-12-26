use crate::prelude::*;

#[test]
fn check_colorpicker_header_size() {
    let script = "
        { screen.visible = false }
        // |  0 | ▒▒▒▒▒╔═══════════════════ Title ═══════════════════[x]╗▒▒▒▒▒ |
        // |  1 | ▒▒▒▒▒║                                                ║▒▒▒▒▒ |
        // |  2 | ▒▒▒▒▒║  ■ DarkGreen      ▼                            ║▒▒▒▒▒ |
        // |  3 | ▒▒▒▒▒║                                                ║▒▒▒▒▒ |
        // |  4 | ▒▒▒▒▒║  ■ DarkGree   ▼     ■ D   ▼        ■   ▼       ║▒▒▒▒▒ |
        // |  5 | ▒▒▒▒▒║                                                ║▒▒▒▒▒ |
        // |  6 | ▒▒▒▒▒║  ■ DarkGre   ▼      ■    ▼         ■   ▼       ║▒▒▒▒▒ |
        // |  7 | ▒▒▒▒▒║                                                ║▒▒▒▒▒ |
        // |  8 | ▒▒▒▒▒║  ■ Da   ▼           ■   ▼          ■   ▼       ║▒▒▒▒▒ |
        // |  9 | ▒▒▒▒▒║                                                ║▒▒▒▒▒ |
        // | 10 | ▒▒▒▒▒╚════════════════════════════════════════════════╝▒▒▒▒▒ |
        Screen.Paint('Focus on top colorpicker')
        Screen.Assert(0x292A2027DCD39746)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:3,w:16")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:5,w:15")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:7,w:10")));

        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:20,y:3,w:9")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:20,y:5,w:8")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:20,y:7,w:7")));

        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:35,y:3,w:6")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:35,y:5,w:5")));
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:35,y:7,w:4")));

        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:1,w:20")));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_expand() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Focus on bottom-right control')
        Screen.Assert(0x69AC235869E0C834)   
        Keyboard.Press(Space)
        Screen.Paint('Bottom up control expanded');
        Screen.Assert(0xE01B4D7F5A5D0921)
        Keyboard.Press(Left,2)
        Screen.Paint('Color is now dark-green')
        Screen.Assert(0x3999BB81560252E9)
        Keyboard.Press(Enter)
        Screen.Paint('Close again')
        Screen.Assert(0xFC931A2DAD72A509)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('Top-left colorpicker opened')
        Screen.Assert(0xC9EEC177D8E36F5C)
        Keyboard.Press(Tab)
        Screen.Paint('Focus on second colopicker')
        Screen.Assert(0xFDB4B5D817961295)
        Keyboard.Press(Enter)
        // there is no space on top or bottom to open the second color picker
        Screen.Paint('Second colopicker is not opened')
        Screen.Assert(0xFDB4B5D817961295)
        Keyboard.Press(Tab,2)
        Keyboard.Press(Enter)
        Screen.Paint('Bottom-left colorpicker opened')
        Screen.Assert(0x3C5092DFC5D9281F)
        Keyboard.Press(Escape)
        Screen.Paint('Bottom-left colorpicker closed')
        Screen.Assert(0xFF26EBFE96A11715)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:1,w:46")));
        w.add(colorpicker!("Red,x:1,y:3,w:12"));
        w.add(colorpicker!("Black,x:1,y:5,w:7"));
        w.add(colorpicker!("color:pink,x:1,y:7,w:20"));
        w.add(colorpicker!("transparent,x:37,y:7,w:10"));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xABC9AC41ED0390F3)   
        Keyboard.Press(Down)
        Screen.Paint('Color=Pink')
        Screen.Assert(0x6D86A9AD2EF51D9)  
        Keyboard.Press(Left,20)
        Screen.Paint('Color=Black')
        Screen.Assert(0x1CE9940D71F41ED7)
        Keyboard.Press(Right,1)
        Screen.Paint('Color=DarkBlue')
        Screen.Assert(0xC744F43FB93B523A)
        Keyboard.Press(Down,100);
        // after this we should be on transparent
        Keyboard.Press(Up,2)
        Screen.Paint('Color=Yellow')
        Screen.Assert(0x72D633CE280C1ACE)
        Keyboard.Press(Enter)
        Screen.Paint('Expanded')
        Screen.Assert(0x7765B355C90D8C36)  
        Keyboard.Press(Left)
        Screen.Paint('Color=Pink')
        Screen.Assert(0x1930A74DB0BEA79E)
        Keyboard.Press(Left,2)
        Screen.Paint('Color=Aqua')
        Screen.Assert(0xAEE0020F8B87B003)
        Keyboard.Press(Up,2)
        Screen.Paint('Color=Teal')
        Screen.Assert(0xCA074786AF1579B4)
        Keyboard.Press(Right)
        Screen.Paint('Color=Transparent')
        Screen.Assert(0x81B57ECA929B2BAD)
        Keyboard.Press(Left,4)
        Screen.Paint('Color=Black')
        Screen.Assert(0x23D72BCE00DD50F8)
        Keyboard.Press(Left,3)
        Screen.Paint('Color=DarkGreen')
        Screen.Assert(0x66EDB2D77177B1ED)
        Keyboard.Press(Down,2)
        Screen.Paint('Color=Green')
        Screen.Assert(0xBAD5C0EB916CD335)
        Keyboard.Press(Escape)
        Screen.Paint('Closed')
        Screen.Assert(0xF0CE1F2D9AF9C7A1)
        Keyboard.Press(Enter)
        Screen.Paint('Re-opened')
        Screen.Assert(0xBAD5C0EB916CD335)
        Keyboard.Press(Enter)
        Screen.Paint('Closed again')
        Screen.Assert(0xF0CE1F2D9AF9C7A1)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(colorpicker!("Red,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_cursor_on_transparent() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x62D1C24D1EB6AB17)
        Keyboard.Press(Space)
        Screen.Paint('Opened')
        Screen.Assert(0x81B57ECA929B2BAD)
        Cursor.Assert(23,4)
        Keyboard.Press(Left)
        Screen.Paint('Teal color')
        Screen.Assert(0xCA074786AF1579B4)
        Cursor.Assert(hidden)    
        Keyboard.Press(Right) 
        Keyboard.Press(Escape)  
        Screen.Paint('Transparent color') 
        Screen.Assert(0x62D1C24D1EB6AB17)
        Cursor.Assert(hidden)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(colorpicker!("Transparent,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_mouse() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x8CE7D62D827A3765)
        Mouse.Move(10,2)
        Screen.Paint('Hover over first colorpicker')
        Screen.Assert(0x3681C6F6C06D53EC)
        Mouse.Click(10,2,left)
        Screen.Paint('Opened')
        Screen.Assert(0x78999B76B30F4422)
        Mouse.Move(12,4)
        Screen.Paint('Over blue color')
        Screen.Assert(0xF689A841176DFC04)
        Mouse.Move(15,7)
        Screen.Paint('Over Yellow color')
        Screen.Assert(0xEE67C6A417AAECE0)
        Mouse.Click(15,7,left)
        Screen.Paint('Closed & color=yellow')
        Screen.Assert(0x51551A218F024821)
        Mouse.Click(10,2,left)
        Screen.Paint('re-Opened')
        Screen.Assert(0xAE2D7D4B7C775901)
        Mouse.Move(36,4)
        Screen.Paint('Over transparent color')
        Screen.Assert(0x14A104B2E8257F79)
        Mouse.Click(36,4,left)
        Screen.Paint('transparent color')
        Screen.Assert(0x6A5BA6F70F76D2E4)
        Mouse.Click(20,8,left)
        Screen.Paint('Second opened')
        Screen.Assert(0x10C2B16AC33F9326)
        Mouse.Move(16,3)
        Screen.Paint('Over green')
        Screen.Assert(0x1718FEFC03A4EC8C)
        Mouse.Click(16,3,left)
        Screen.Paint('Green color')
        Screen.Assert(0xDF9C98AEDE4BBC7)
        Mouse.Click(40,2,left)
        Screen.Paint('3rd colorpicker opened')
        Screen.Assert(0xB5DF98E7C0E5F5A)
        Mouse.Move(10,8)
        Screen.Paint('Hover over second')
        Screen.Assert(0x4EB5F2B604D672DA)
        Mouse.Click(10,8,left)
        Screen.Paint('second re-opened')
        Screen.Assert(0x46F9F469CA6B6F00)
        Mouse.Click(40,5,left)
        Screen.Paint('all closed')
        Screen.Assert(0xDF9C98AEDE4BBC7)
        Mouse.Click(10,8,left)
        Screen.Paint('second re-opened (3rd time)')
        Screen.Assert(0x46F9F469CA6B6F00)
        // now we click on the desktop
        Mouse.Click(0,0,left)
        Screen.Paint('all closed')
        Screen.Assert(0xDF9C98AEDE4BBC7)
        Mouse.Click(10,8,left)
        Screen.Paint('second re-opened (4th time)')
        Screen.Assert(0x46F9F469CA6B6F00)
        // click on the expanded panel, but not on a color
        Mouse.Click(24,6,left)
        Screen.Paint('all closed')
        Screen.Assert(0xDF9C98AEDE4BBC7)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(colorpicker!("Transparent,x:1,y:1,w:15"));
        w.add(colorpicker!("Red,x:30,y:1,w:15"));
        w.add(colorpicker!("Blue,x:1,y:7,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_window_move() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x581F2761E3AAC48B)
        Keyboard.Press(Space)
        Screen.Paint('Opened')
        Screen.Assert(0x8916E8419C72033F)
        Mouse.Drag(30,0,28,4)
        Screen.Paint('window move, colorpicker should be closed')
        Screen.Assert(0x1750D911F6D971AB)
        Mouse.Drag(28,4,26,7)
        Screen.Paint('window move over desktop with bottom side')
        Screen.Assert(0xE2404991A12EB4BC)
        Mouse.Click(10,9,left)
        Screen.Paint('Re-opened on top')
        Screen.Assert(0xCD1E85F61C0DD1F5)
        Mouse.Press(1,7,left)
        Screen.Paint('Click on window (colorpicker is closed)')
        Screen.Assert(0x21C93A3BEEFA875F)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:t,w:50,h:6");
        w.add(colorpicker!("Transparent,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_colorpicker_events() {
    #[Window(events = ColorPickerEvents, internal=true)]
    struct MyWin {
        c: Handle<ColorPicker>,
        l: Handle<Label>,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: Window::new("Test", layout!("a:c,w:40,h:10"), window::Flags::None),
                c: Handle::None,
                l: Handle::None,
            };
            win.l = win.add(label!("'',x:1,y:1,w:30,h:1"));
            win.c = win.add(colorpicker!("Black,x:1,y:3,w:30"));
            win
        }
    }

    impl ColorPickerEvents for MyWin {
        fn on_color_changed(&mut self, _handle: Handle<ColorPicker>, color: Color) -> EventProcessStatus {
            let h = self.l;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(color.name());
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x578A8A4BE191708C)
        Keyboard.Press(Down)
        Screen.Paint('1:Color=DarkBlue')
        Screen.Assert(0xF4CF655EC7DBF9C6)
        Keyboard.Press(Down,4)
        Screen.Paint('2:Color=Magenta')
        Screen.Assert(0x6570C1F6240445A9)
        Keyboard.Press(Up,2)
        Screen.Paint('3:Color=Teal')
        Screen.Assert(0x59ADD9074A7194C0)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_colorpicker_tooltip() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x69AC235869E0C834)   
        Mouse.Move(44,8)
        Screen.Paint('Tootip: Transparent')
        Screen.Assert(0x118AC3FDECB5F099)   
        Mouse.Move(10,2)
        Screen.Paint('No tooltip')
        Screen.Assert(0x901C15E081FB51F2)   
        Mouse.Move(10,4)
        Screen.Paint('No tooltip')
        Screen.Assert(0x97D6830EF4A6417E)   
        Mouse.Move(10,6)
        Screen.Paint('Tooltip: Black')
        Screen.Assert(0x8ADE2DD7A21CD097)   
        Mouse.Move(10,8)
        Screen.Paint('No tooltip')
        Screen.Assert(0xD2E4C4A915F660B6)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:50,h:11");
        w.add(ColorPicker::new(Color::DarkGreen, layout!("x:1,y:1,w:46")));
        w.add(colorpicker!("Red,x:1,y:3,w:12"));
        w.add(colorpicker!("Black,x:1,y:5,w:7"));
        w.add(colorpicker!("color:pink,x:1,y:7,w:20"));
        w.add(colorpicker!("transparent,x:37,y:7,w:10"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial: Red')
        Screen.Assert(0x3B43EFC5FB5B524F)
        Mouse.Scroll(6,3,down,1)
        Screen.Paint('down 1: Pink')
        Screen.Assert(0x4B29807BA722B2CD)
        Mouse.Scroll(6,3,down,3)
        Screen.Paint('down 3: Transparent')
        Screen.Assert(0x3ED71E528527B2DE)
        Mouse.Scroll(6,3,up,1)
        Screen.Paint('up 1: White')
        Screen.Assert(0x3C07F15FBB2C8C64)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:6,x:1,y:1,");
        w.add(colorpicker!("Red,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_limits() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial: Black, the first color')
        Screen.Assert(0xCE51B396527CD503)
        Mouse.Scroll(6,3,up,5)
        Screen.Paint('still Black')
        Screen.Assert(0xCE51B396527CD503)
        Mouse.Scroll(6,3,down,40)
        Screen.Paint('Transparent, the last color')
        Screen.Assert(0x3ED71E528527B2DE)
        Mouse.Scroll(6,3,down,5)
        Screen.Paint('still Transparent')
        Screen.Assert(0x3ED71E528527B2DE)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:6,x:1,y:1,");
        w.add(colorpicker!("Black,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_expanded() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Enter)
        Screen.Paint('expanded: Red')
        Screen.Assert(0x748CEF9D91F4EA36)
        Mouse.Scroll(6,3,down,1)
        Screen.Paint('down 1: Black, one row down')
        Screen.Assert(0x5087EFF19B3B0FCA)
        Mouse.Scroll(6,3,down,1)
        Screen.Paint('down 1: DarkRed, one row down again')
        Screen.Assert(0x98541E9EEF19AF66)
        Mouse.Scroll(6,3,up,1)
        Screen.Paint('up 1: Black, one row up')
        Screen.Assert(0x5087EFF19B3B0FCA)
        Mouse.Scroll(6,3,up,3)
        Screen.Paint('up 3: DarkRed, following the grid logic')
        Screen.Assert(0x98541E9EEF19AF66)
    ";
    App::new().size(Size::new(40, 12)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:10,x:1,y:1,");
        w.add(colorpicker!("Red,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_horizontal_ignored() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial: Red')
        Screen.Assert(0x3B43EFC5FB5B524F)
        Mouse.Scroll(6,3,left,1)
        Mouse.Scroll(6,3,right,1)
        Screen.Paint('still Red')
        Screen.Assert(0x3B43EFC5FB5B524F)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:6,x:1,y:1,");
        w.add(colorpicker!("Red,x:1,y:1,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_limits_events() {
    #[Window(events = ColorPickerEvents, internal = true)]
    struct MyWin {
        count: u32,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: Window::new("Title", layout!("x:1,y:1,w:30,h:10"), window::Flags::None),
                count: 0,
            };
            win.add(colorpicker!("Black,x:1,y:1,w:15"));
            win
        }
    }

    impl ColorPickerEvents for MyWin {
        fn on_color_changed(&mut self, _handle: Handle<ColorPicker>, _color: Color) -> EventProcessStatus {
            self.count += 1;
            let text = format!("events: {}", self.count);
            self.set_title(&text);
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Mouse.Scroll(6,3,up,5)
        Screen.Paint('still Black, no event')
        Screen.Assert(0x92585DE5016FF9F3)
        Mouse.Scroll(6,3,down,1)
        Screen.Paint('DarkBlue, one event')
        Screen.Assert(0xC73690FBCE3EF25)
        Mouse.Scroll(6,3,down,40)
        Screen.Paint('Transparent, 16 events in total')
        Screen.Assert(0xCEAEB3EA3E27AFFA)
        Mouse.Scroll(6,3,down,5)
        Screen.Paint('still Transparent, still 16 events')
        Screen.Assert(0xCEAEB3EA3E27AFFA)
        Keyboard.Press(Enter)
        Mouse.Scroll(6,3,down,4)
        Screen.Paint('expanded, wrapped, 20 events')
        Screen.Assert(0x81390EDAF42144AC)
    ";
    App::new().size(Size::new(40, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_mouse_wheel_tooltip() {
    let script = "
        { screen.visible = false }
        Mouse.Move(4,3)
        Screen.Paint('Black, tooltip: Black')
        Screen.Assert(0x35EE2ACC14B6388)
        Mouse.Scroll(4,3,down,1)
        Screen.Paint('DarkBlue, tooltip: DarkBlue')
        Screen.Assert(0xA0F19CBDFCFE05CA)
        Mouse.Scroll(4,3,up,1)
        Screen.Paint('Black, tooltip: Black')
        Screen.Assert(0x35EE2ACC14B6388)
        Mouse.Scroll(4,3,up,3)
        Screen.Paint('still Black, tooltip: Black')
        Screen.Assert(0x35EE2ACC14B6388)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:6,x:1,y:1,");
        w.add(colorpicker!("Black,x:1,y:1,w:7"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_tooltip_hidden_when_name_fits() {
    let script = "
        { screen.visible = false }
        Mouse.Move(4,3)
        Screen.Paint('Green, tooltip: Green')
        Screen.Assert(0xCC082BE236FFFAB6)
        Mouse.Scroll(4,3,down,1)
        Screen.Paint('Aqua fits, no tooltip')
        Screen.Assert(0xFAC60EE584E2AF1D)
        Mouse.Scroll(4,3,up,1)
        Screen.Paint('Green, tooltip: Green again')
        Screen.Assert(0xCC082BE236FFFAB6)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,w:30,h:6,x:1,y:1,");
        w.add(colorpicker!("Green,x:1,y:1,w:12"));
        w
    }).run().unwrap();
}
