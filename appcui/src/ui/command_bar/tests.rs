use crate::prelude::*;

#[test]
fn check_commands() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x8F46035284DF4B04)
        Keyboard.Press(F1)
        Screen.Paint('MyWin-1-CMD-1 pressed')
        Screen.Assert(0x4CDD9A1678E2E012)
        Mouse.Move(29,9);
        Screen.Paint('MyWin-1-CMD-2 hovered')
        Screen.Assert(0x1EC6A227F348D572)
        Mouse.Click(29,9,left)
        Screen.Paint('MyWin-1-CMD-2 clicked')
        Screen.Assert(0xCF24F44D8821A501)        
    ";

    #[Window(events = CommandBarEvents, internal=true,commands=[Command1,Command2])]
    struct MyWin1 {
        info: Handle<Label>,
    }
    impl MyWin1 {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("x:1,y:1,w:20,h:7"), window::Flags::None),
                info: Handle::None,
            };
            me.info = me.add(Label::new("<none>", layout!("x:0,y:0,w:18")));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl CommandBarEvents for MyWin1 {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "MyWin-1-CMD-1", mywin1::Commands::Command1);
            commandbar.set(key!("F2"), "MyWin-1-CMD-2", mywin1::Commands::Command2);
        }

        fn on_event(&mut self, command_id: mywin1::Commands) {
            match command_id {
                mywin1::Commands::Command1 => self.set_info("Command-1 pressed"),
                mywin1::Commands::Command2 => self.set_info("Command-2 pressed"),
            }
        }
    }

    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin1::new).run().unwrap();
}

#[test]
fn check_state_commands() {
    let script = "
        { screen.visible = false }
        Screen.Paint('F1 State: Hidden')
        Screen.Assert(0x548C746494090210)
        Keyboard.Press(F1)
        Screen.Paint('F1 State: Visible   F2 Option: OFF')
        Screen.Assert(0xEF008634FADFABDE)
        Keyboard.Press(F2)
        Screen.Paint('F1 State: Visible   F2 Option: ON')
        Screen.Assert(0xBBF7A34221338C40)
        Keyboard.Press(F1)
        Screen.Paint('F1 State: Hidden')
        Screen.Assert(0x548C746494090210)
        Keyboard.Press(F1)
        Screen.Paint('F1 State: Visible   F2 Option: ON')
        Screen.Assert(0xBBF7A34221338C40)
    ";

    #[Window(events = CommandBarEvents, internal=true,commands=[ChangeOption,ShowState])]
    struct MyWin {
        option: bool,
        state_is_visible: bool,
    }
    impl MyWin {
        fn new() -> Self {
            Self {
                base: window!("Win,x:1,y:1,w:20,h:7"),
                option: false,
                state_is_visible: false,
            }
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            if self.state_is_visible {
                commandbar.set(key!("F1"), "State: Visible", mywin::Commands::ShowState);
                if self.option {
                    commandbar.set(key!("F2"), "Option: ON", mywin::Commands::ChangeOption);
                } else {
                    commandbar.set(key!("F2"), "Option: OFF", mywin::Commands::ChangeOption);
                }
            } else {
                commandbar.set(key!("F1"), "State: Hidden", mywin::Commands::ShowState);
            }
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            match command_id {
                mywin::Commands::ShowState => self.state_is_visible = !self.state_is_visible,
                mywin::Commands::ChangeOption => self.option = !self.option,
            }
            self.request_update();
        }
    }

    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_mouse_selection() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xBCC08015A93E5C3D)
        Mouse.Move(10,9)
        Screen.Paint('Mouse over F1 command')
        Screen.Assert(0x5DDF2DEC0A8B0785)
        Mouse.Click(10,9,left)
        Screen.Paint('Mouse over F1 command - F1 command should be selected')
        Screen.Assert(0x71DB394D82332DCF)
        Mouse.Move(18,9)        
        Screen.Paint('Mouse moved F1 command - F1 command should be selected')
        Screen.Assert(0x71DB394D82332DCF)
        Mouse.Click(18,9,left)
        Screen.Paint('Mouse OUTISIDE F1 command - F1 command should NOT be selected')
        Screen.Assert(0xBCC08015A93E5C3D)
    ";

    #[Window(events = CommandBarEvents, internal=true,commands=A)]
    struct MyWin {
        state: bool,
    }
    impl MyWin {
        fn new() -> Self {
            Self {
                base: window!("Win,x:1,y:1,w:20,h:7"),
                state: false,
            }
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            if self.state {
                commandbar.set(key!("F1"), "Data is visible", mywin::Commands::A);
            } else {
                commandbar.set(key!("F1"), "Hidden", mywin::Commands::A);
            }
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            match command_id {
                mywin::Commands::A => self.state = !self.state,
            }
            self.request_update();
        }
    }

    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}
