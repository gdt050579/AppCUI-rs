use crate::prelude::*;
#[test]
fn check_button_control() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        but1: Handle<Button>,
        but2: Handle<Button>,
        but3: Handle<Button>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("a:c,w:47,h:7"), window::Flags::None),
                info: Handle::None,
                but1: Handle::None,
                but2: Handle::None,
                but3: Handle::None,
            };
            me.info = me.add(Label::new("<none>", layout!("x:0,y:0,w:35")));
            me.but1 = me.add(Button::with_type("Button &1", layout!("x:1,y:3,w:13"), button::Type::Normal));
            me.but2 = me.add(Button::with_type("Button &2", layout!("x:16,y:3,w:13"), button::Type::Normal));
            let mut b3 = Button::with_type("Button &3", layout!("x:31,y:3,w:13"), button::Type::Normal);
            b3.set_enabled(false);
            me.but3 = me.add(b3);
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, button_handle: Handle<Button>) -> EventProcessStatus {
            if self.but1 == button_handle {
                self.set_info("Button 1 presed");
                return EventProcessStatus::Processed;
            }
            if self.but2 == button_handle {
                self.set_info("Button 2 pressed");
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        {
            screen.visible = false
        }
        Screen.Paint('Button 2 has focus (default)')   
        Screen.Assert(0x2D08048B47432DA)   
        Keyboard.Press(Tab)
        Screen.Paint('Button 1 has focus (default)') 
        Screen.Assert(0x4AC33C576575FD4E) 
        Keyboard.Press(Enter)
        Screen.Paint('After first button was pressed')
        Screen.Assert(0xC4D9433CFFBF4A67) 
        Mouse.Move(30,6)
        Screen.Paint('Button 2 is hovered')
        Screen.Assert(0xA477C84D39481B3E) 
        Mouse.Click(30,6,left)
        Screen.Paint('Second button was pressed')
        Screen.Assert(0x30D90A1046C4AC48)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_button_control_2() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        add: Handle<Button>,
        reset: Handle<Button>,
        counter: i32,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: Window::new("My Win", layout!("a:c,w:40,h:6"), window::Flags::None),
                add: Handle::None,
                reset: Handle::None,
                counter: 0,
            };
            win.add = win.add(Button::with_type("Add (0)", layout!("x:25%,y:2,w:13,p:c"), button::Type::Normal));
            win.reset = win.add(Button::with_type("Reset", layout!("x:75%,y:2,w:13,p:c"), button::Type::Normal));
            win
        }
        fn update_add_button(&mut self) {
            let h = self.add;
            let new_text = format!("Add ({})", self.counter);
            if let Some(button) = self.control_mut(h) {
                button.set_caption(new_text.as_str());
            }
        }
    }

    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, button_handle: Handle<Button>) -> EventProcessStatus {
            if button_handle == self.add {
                self.counter += 1;
                self.update_add_button();
                return EventProcessStatus::Processed;
            }
            if button_handle == self.reset {
                self.counter = 0;
                self.update_add_button();
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial focus => Add (0) and Reset')   
        Screen.Assert(0xBAE7A3089D249D76) 
        Mouse.Click(20,4,left) 
        Screen.Paint('Add (1) and Reset')   
        Screen.Assert(0xCD7B633E46CD6D23) 
        Mouse.Click(20,4,left)
        Screen.Paint('Add (2) and Reset') 
        Screen.Assert(0x9194073ED8F578) 
        Mouse.Click(40,4,left) 
        Screen.Paint('After reset: Add (0) and Reset') 
        Screen.Assert(0xBAE7A3089D249D76) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_button_control_with_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('tests')   
        Screen.Assert(0xC656986DBDA863BA)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Macro Test", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(button!("Start,x:2,y:3,w:15"));
        w.add(button!("Disabled,x:20,y:3,w:15,enable:false"));
        w.add(button!("caption:'Not Visible',x:0,y:0,w:100%,visible:false"));
        w.add(button!("Flat,x:2,y:5,w:15,type:flat"));
        w.add(button!("text:'Flat and disabled',x:2,y:7,w:30,p:tl,type:flat,enable:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_button_control_hotkey() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        but: Handle<Button>,
        state: i32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:40,h:7"), window::Flags::None),
                info: Handle::None,
                but: Handle::None,
                state: 0,
            };
            me.info = me.add(Label::new("<none>", layout!("x:0,y:0,w:35")));
            me.but = me.add(button!("&Press,x:2,y:2,w:20"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, button_handle: Handle<Button>) -> EventProcessStatus {
            if self.but == button_handle {
                self.state += 1;
                match self.state {
                    1 => self.set_info("State: 1"),
                    2 => {
                        self.set_info("State: 2");
                        self.control_mut(button_handle).unwrap().set_caption("Another &caption");
                    }
                    3 => {
                        self.set_info("State: 3");
                        self.control_mut(button_handle).unwrap().set_hotkey(Key::None);
                    }
                    4 => {
                        self.set_info("State: 4");
                        self.control_mut(button_handle).unwrap().set_hotkey(key!("Alt+X"));
                    }
                    5 => self.set_info("State: 5 (after pressing Alt+X)"),
                    _ => self.set_info("<none>"),
                }
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (button has focus)')   
        Screen.Assert(0xC0D3A46EDB6311E4)   
        Keyboard.Press(Enter)
        Screen.Paint('State 1') 
        Screen.Assert(0x99D61A6329C6954C) 
        Keyboard.Press(Space)
        Screen.Paint('State 2 (button now is Another caption)') 
        Screen.Assert(0x6DD45A77377FB105) 
        Keyboard.Press(Alt+C)
        Screen.Paint('State 3 (now the button has no hotkey)') 
        Screen.Assert(0x25B2BA6AE6611BF4)
        Keyboard.Press(Alt+C)
        Screen.Paint('State 3 (nothing should happen as Alt+C now has no effect)') 
        Screen.Assert(0x25B2BA6AE6611BF4)
        Keyboard.Press(Enter)
        Screen.Paint('State 4 (Alt+X should be the key)') 
        Screen.Assert(0x2049CCD7BCF64567)
        Keyboard.Press(Alt+X)
        Screen.Paint('State 5') 
        Screen.Assert(0x328373FE7C3CF399)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_button_methods() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        b: Handle<Button>,
        count: i32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("a:c,w:47,h:7"), window::Flags::None),
                b: Handle::None,
                count: 0,
            };
            me.b = me.add(button!("&Press,x:2,y:2,w:40"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            self.count += 1;
            let c = self.count;
            let h = self.b;
            if let Some(b) = self.control_mut(h) {
                b.set_caption(format!("Pressed {c} times").as_str());
                assert!(b.caption().ends_with("times"));
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0xDD94DF7CDA9CDD1E)   
        Keyboard.Press(Enter)
        Screen.Paint('Text is: Pressed 1 times') 
        Screen.Assert(0xC1A8FD4A7482CF5D) 
        Keyboard.Press(Enter,3)
        Screen.Paint('Text is: Pressed 4 times') 
        Screen.Assert(0x517BE60D35938E34) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_tool_tip() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (Button caption = large text for)')   
        Screen.Assert(0x6E6CDEEDE309D115)
        Mouse.Move(20,4)
        Screen.Paint('Tool tip is visible (caption: A realy large text for a button)')   
        Screen.Assert(0xCB2F5888BC193B75)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:10");
        w.add(button!("'A realy large text for a button',x:2,y:3,w:15"));
        w
    }).run().unwrap();
}


#[test]
fn check_mouse_drag_test() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xB10F054B07F2FF0)
        Mouse.Press(20,4,left)
        Screen.Paint('Button is pressed')   
        Screen.Assert(0x410B2EF7D0EB96E7)
        Mouse.Move(20,4)
        Screen.Paint('Drag inside --> remaints pressed')   
        Screen.Assert(0x410B2EF7D0EB96E7)
        Mouse.Move(50,7)
        Screen.Paint('Drag outside button --> becomes unpressed')   
        Screen.Assert(0xB10F054B07F2FF0)
        Mouse.Release(50,7,left)
        Screen.Paint('Back to initial state')   
        Screen.Assert(0xB10F054B07F2FF0)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:10");
        w.add(button!("'Test',x:2,y:3,w:15"));
        w
    }).run().unwrap();
}


#[test]
fn check_visible() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        but1: Handle<Button>,
        but2: Handle<Button>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("a:c,w:47,h:7"), window::Flags::None),
                but1: Handle::None,
                but2: Handle::None,
            };
            me.but1 = me.add(Button::with_type("Button", layout!("x:1,y:3,w:13"), button::Type::Normal));
            me.but2 = me.add(Button::with_type("Show/Hide", layout!("x:16,y:3,w:14"), button::Type::Normal));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, button_handle: Handle<Button>) -> EventProcessStatus {
            if self.but2 == button_handle {
                let h = self.but1;
                if let Some(c) = self.control_mut(h) {
                    let vis = c.is_visible();
                    c.set_visible(!vis);
                }
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1.Initial State')   
        Screen.Assert(0x47599F7DC8243679)
        Keyboard.Press(Space)   
        Screen.Paint('2.Button is hidden')   
        Screen.Assert(0xD1213E5ECD1D97F0)
        Keyboard.Press(Space)   
        Screen.Paint('3.Button is visible')   
        Screen.Assert(0x47599F7DC8243679)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_raised_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x522A7B233FE38A54)
        Mouse.Move(18,3)
        Screen.Paint('2. Hovered state')
        Screen.Assert(0xE2C043377D5CA9B3)
        Mouse.Press(18,3,left)
        Screen.Paint('3. Pressed state over Start Button')
        Screen.Assert(0x7059009FC50069BC)
        Mouse.Release(18,3,left)
        Screen.Paint('4. After releasing the mouse button')
        Screen.Assert(0x5DE594D5A07A8BDC)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Macro Test", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(button!("&Start,x:2,y:1,w:15,type:raised"));
        w.add(button!("Disabled,x:20,y:1,w:15,enable:false,type:raised"));
        w.add(button!("Se&cond,x:2,y:4,w:15,type:raised"));
        w
    }).run().unwrap();
}

#[test]
fn check_border_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x849222782EB13500)
        Mouse.Move(18,3)
        Screen.Paint('2. Hovered state')
        Screen.Assert(0x8FBFD3761C42AE9B)
        Mouse.Press(18,3,left)
        Screen.Paint('3. Pressed state over Start Button')
        Screen.Assert(0x321A60DAE4DDCB4)
        Mouse.Release(18,3,left)
        Screen.Paint('4. After releasing the mouse button')
        Screen.Assert(0x54E3C47A1903DA38)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Macro Test", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(button!("&Start,x:2,y:1,w:15,type:border"));
        w.add(button!("Disabled,x:20,y:1,w:15,enable:false,type:border"));
        w.add(button!("Se&cond,x:2,y:4,w:15,type:border"));
        w
    }).run().unwrap();
}

#[test]
fn check_round_border_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xD35E9857C6F6919C)
        Mouse.Move(18,3)
        Screen.Paint('2. Hovered state')
        Screen.Assert(0x8DF9A4F938F429C7)
        Mouse.Press(18,3,left)
        Screen.Paint('3. Pressed state over Start Button')
        Screen.Assert(0xB7325AF7EE702A20)
        Mouse.Release(18,3,left)
        Screen.Paint('4. After releasing the mouse button')
        Screen.Assert(0x31965E5A7E9949C4)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Macro Test", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(button!("&Start,x:2,y:1,w:15,type:roundborder"));
        w.add(button!("Disabled,x:20,y:1,w:15,enable:false,type:roundborder"));
        w.add(button!("Se&cond,x:2,y:4,w:15,type:roundborder"));
        w
    }).run().unwrap();
}

#[test]
fn check_thick_border_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x59EC230F18C61C8)
        Mouse.Move(18,3)
        Screen.Paint('2. Hovered state')
        Screen.Assert(0x9CE38E9549A20A7B)
        Mouse.Press(18,3,left)
        Screen.Paint('3. Pressed state over Start Button')
        Screen.Assert(0x165995049C11BD1C)
        Mouse.Release(18,3,left)
        Screen.Paint('4. After releasing the mouse button')
        Screen.Assert(0xBC227784CFFDE608)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Macro Test", layout!("a:c,w:40,h:10"), window::Flags::None);
        w.add(button!("&Start,x:2,y:1,w:15,type:thickborder"));
        w.add(button!("Disabled,x:20,y:1,w:15,enable:false,type:thickborder"));
        w.add(button!("Se&cond,x:2,y:4,w:15,type:thickborder"));
        w
    }).run().unwrap();
}