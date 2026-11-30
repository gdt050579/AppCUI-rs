use crate::{prelude::*, ui};

use super::EmptyDesktop;

#[test]
fn check_custom_paint_for_desktop() {
    #[Desktop(overwrite = OnPaint, internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl OnPaint for MyDesktop {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(Character::new('x', Color::Red, Color::Green, CharFlags::None));
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('desktop with red and green')
        Screen.Assert(0xD490E8FF2EC89965)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
fn check_on_start_for_desktop() {
    #[Desktop(overwrite = OnPaint, events = DesktopEvents, internal = true)]
    struct MyDesktop {
        info: String,
    }
    impl MyDesktop {
        fn new() -> Self {
            Self {
                base: Desktop::new(),
                info: String::new(),
            }
        }
    }
    impl OnPaint for MyDesktop {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(Character::new('.', Color::Yellow, Color::Black, CharFlags::None));
            surface.write_string(
                1,
                1,
                self.info.as_str(),
                CharAttribute::new(Color::White, Color::DarkRed, CharFlags::None),
                false,
            );
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_start(&mut self) {
            self.info.push_str("started");
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('desktop with yellow dots and started written with red background')
        Screen.Assert(0x7B0B399907719797)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
fn check_on_resize_for_desktop() {
    #[Desktop(overwrite = OnPaint+OnResize,  internal = true)]
    struct MyDesktop {
        info: String,
    }
    impl MyDesktop {
        fn new() -> Self {
            Self {
                base: Desktop::new(),
                info: String::new(),
            }
        }
    }
    impl OnPaint for MyDesktop {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(Character::new('.', Color::Yellow, Color::Black, CharFlags::None));
            surface.write_string(
                1,
                1,
                self.info.as_str(),
                CharAttribute::new(Color::White, Color::DarkRed, CharFlags::None),
                true,
            );
        }
    }
    impl OnResize for MyDesktop {
        fn on_resize(&mut self, old_size: Size, new_size: Size) {
            self.info.clear();
            self.info.push_str(
                format!(
                    "Old size: {}x{}\nNew size: {}x{}",
                    old_size.width, old_size.height, new_size.width, new_size.height
                )
                .as_str(),
            );
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (30x10)')
        Screen.Assert(0x8608DBE8396759BC)
        Terminal.Resize(40,5)
        Screen.Paint('Old: 30x10, New: 40x5')
        Screen.Assert(0x6CDE4060C8AB8E26)
    ";
    App::new().size(Size::new(30, 7)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
fn check_menus() {
    #[Desktop(events = DesktopEvents + AppBarEvents,  commands: [A,B,C], internal = true)]
    struct MyDesktop {
        file_menu: Handle<ui::appbar::MenuButton>,
    }
    impl MyDesktop {
        fn new() -> Self {
            Self {
                base: Desktop::new(),
                file_menu: Handle::None,
            }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_start(&mut self) {
            self.file_menu = self.appbar().add(appbar::MenuButton::new("&File",
                menu!(
                    "class: MyDesktop, items=[
                        {New,F1,cmd:A},
                        {&Save,F2,cmd:B},
                        {'&Save As ...',Alt+F2,cmd:C},
                        {&Open,F3,cmd:A},
                        {-},
                        {E&xit,Alt+F4,cmd:C}
                    ]"
                ),
                0,
                appbar::Side::Left,
            ));
        }
    }
    impl AppBarEvents for MyDesktop {
        fn on_update(&self, appbar: &mut AppBar) {
            appbar.show(self.file_menu);
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with menus)')
        Screen.Assert(0x8FCFD286F8A503DB)
        Mouse.Click(3,0,left)
        Screen.Paint('Menu opem')
        Screen.Assert(0x610ADBDB875BBED1)
    ";
    App::new().size(Size::new(40, 12)).debug_script(script).desktop(MyDesktop::new()).app_bar().run().unwrap();
}

#[test]
fn check_on_close() {
    #[Desktop(events = DesktopEvents, internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_close(&mut self) -> ActionRequest {
            if dialogs::validate("Exit", "Close application ?") {
                ActionRequest::Allow
            } else {
                ActionRequest::Deny
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with menus)')
        Screen.Assert(0xAB06844D69595285)
        Keyboard.Press(Escape)
        Screen.Paint('Exit question')
        Screen.Assert(0xD156AD73229C5DB6)
        Keyboard.Press(Escape)
        Screen.Paint('Back to original state')
        Screen.Assert(0xAB06844D69595285)
        Keyboard.Press(Escape)
        Screen.Paint('Exit question')
        Screen.Assert(0xD156AD73229C5DB6)
        Keyboard.Press(Alt+Y)
    ";
    App::new().size(Size::new(40, 6)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
fn check_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (Win-3 has focus)')
        Screen.Assert(0x4BFB9A7144462371)
        Keyboard.Press(Ctrl+Tab)
        Screen.Paint('Win-1 has focus')
        Screen.Assert(0xEC4FE4476E3A7665)
        Keyboard.Press(Ctrl+Tab)
        Screen.Paint('Win-2 has focus')
        Screen.Assert(0x14C5966515628B45)
        Keyboard.Press(Ctrl+Tab)
        Screen.Paint('Win-3 has focus (again)')
        Screen.Assert(0x4BFB9A7144462371)
        Keyboard.Press(Ctrl+Shift+Tab)
        Screen.Paint('Win-2 has focus (again)')
        Screen.Assert(0x14C5966515628B45)
        Keyboard.Press(Ctrl+Shift+Tab)
        Screen.Paint('Win-1 has focus (again)')
        Screen.Assert(0xEC4FE4476E3A7665)
        Keyboard.Press(Ctrl+Shift+Tab)
        Screen.Paint('Win-3 has focus (final)')
        Screen.Assert(0x4BFB9A7144462371)
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| window!("Win-1,x:0,y:0,w:20,h:7")).window(|| window!("Win-2,x:20,y:0,w:40,h:7")).window(|| window!("Win-3,x:0,y:7,w:60,h:8")).run().unwrap();
}

#[test]
fn check_arrange() {
    #[Desktop(events =  CommandBarEvents,  commands: [Cascade,Vertical,Horizontal,Grid], internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Cascade", mydesktop::Commands::Cascade);
            commandbar.set(key!("F2"), "Vertical", mydesktop::Commands::Vertical);
            commandbar.set(key!("F3"), "Horizontal", mydesktop::Commands::Horizontal);
            commandbar.set(key!("F4"), "Grid", mydesktop::Commands::Grid);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            match command_id {
                mydesktop::Commands::Cascade => self.arrange_windows(desktop::ArrangeWindowsMethod::Cascade),
                mydesktop::Commands::Vertical => self.arrange_windows(desktop::ArrangeWindowsMethod::Vertical),
                mydesktop::Commands::Horizontal => self.arrange_windows(desktop::ArrangeWindowsMethod::Horizontal),
                mydesktop::Commands::Grid => self.arrange_windows(desktop::ArrangeWindowsMethod::Grid),
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with commandbar)')
        Screen.Assert(0x2F1B69CC9EBAEB2C)
        Keyboard.Press(F1)
        Screen.Paint('Cascade organize')
        Screen.Assert(0x5E252D3B71E80DD2)
        Keyboard.Press(F2)
        Screen.Paint('Vertical organize')
        Screen.Assert(0x7BA6DFEB4FF5DFCE)
        Keyboard.Press(F3)
        Screen.Paint('Horizontal organize')
        Screen.Assert(0xF8776ED5B111BA06)
        Keyboard.Press(F4)
        Screen.Paint('Grid organize')
        Screen.Assert(0x10C3635607CCDB8A)
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().window(|| window!("Win-1,x:1,y:1,w:20,h:10")).window(|| window!("Win-2,x:16,y:1,w:20,h:10")).window(|| window!("Win-3,x:31,y:1,w:20,h:10")).window(|| window!("Win-4,x:46,y:1,w:20,h:10")).window(|| window!("Win-5,x:61,y:1,w:20,h:10")).run().unwrap();
}

#[test]
fn check_arrange_no_windows() {
    #[Desktop(events =  CommandBarEvents,  commands: [Cascade,Vertical,Horizontal,Grid], internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Cascade", mydesktop::Commands::Cascade);
            commandbar.set(key!("F2"), "Vertical", mydesktop::Commands::Vertical);
            commandbar.set(key!("F3"), "Horizontal", mydesktop::Commands::Horizontal);
            commandbar.set(key!("F4"), "Grid", mydesktop::Commands::Grid);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            match command_id {
                mydesktop::Commands::Cascade => self.arrange_windows(desktop::ArrangeWindowsMethod::Cascade),
                mydesktop::Commands::Vertical => self.arrange_windows(desktop::ArrangeWindowsMethod::Vertical),
                mydesktop::Commands::Horizontal => self.arrange_windows(desktop::ArrangeWindowsMethod::Horizontal),
                mydesktop::Commands::Grid => self.arrange_windows(desktop::ArrangeWindowsMethod::Grid),
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with commandbar)')
        Screen.Assert(0xF14FFEF9847C30AF)
        Keyboard.Press(F1)
        Screen.Paint('Cascade organize (nothing happens)')
        Screen.Assert(0xF14FFEF9847C30AF)
        Keyboard.Press(F2)
        Screen.Paint('Vertical organize (nothing happens)')
        Screen.Assert(0xF14FFEF9847C30AF)
        Keyboard.Press(F3)
        Screen.Paint('Horizontal organize (nothing happens)')
        Screen.Assert(0xF14FFEF9847C30AF)
        Keyboard.Press(F4)
        Screen.Paint('Grid organize (nothing happens)')
        Screen.Assert(0xF14FFEF9847C30AF)
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().run().unwrap();
}

#[test]
fn check_arrange_10() {
    #[Desktop(events =  CommandBarEvents,  commands: [Cascade,Vertical,Horizontal,Grid], internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Cascade", mydesktop::Commands::Cascade);
            commandbar.set(key!("F2"), "Vertical", mydesktop::Commands::Vertical);
            commandbar.set(key!("F3"), "Horizontal", mydesktop::Commands::Horizontal);
            commandbar.set(key!("F4"), "Grid", mydesktop::Commands::Grid);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            match command_id {
                mydesktop::Commands::Cascade => self.arrange_windows(desktop::ArrangeWindowsMethod::Cascade),
                mydesktop::Commands::Vertical => self.arrange_windows(desktop::ArrangeWindowsMethod::Vertical),
                mydesktop::Commands::Horizontal => self.arrange_windows(desktop::ArrangeWindowsMethod::Horizontal),
                mydesktop::Commands::Grid => self.arrange_windows(desktop::ArrangeWindowsMethod::Grid),
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with commandbar)')
        Screen.Assert(0x97096A5866923F2F)
        Keyboard.Press(F1)
        Screen.Paint('Cascade organize')
        Screen.Assert(0x1E6593D92DF7369B)
        Keyboard.Press(F2)
        Screen.Paint('Vertical organize')
        Screen.Assert(0xB95352C9DBCD30FC)
        Keyboard.Press(F3)
        Screen.Paint('Horizontal organize')
        Screen.Assert(0x561C682770B3564)
        Keyboard.Press(F4)
        Screen.Paint('Grid organize')
        Screen.Assert(0xAE251A2349BDB8C0)
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().window(|| window!("Win-1,x:1,y:1,w:20,h:10")).window(|| window!("Win-2,x:16,y:1,w:20,h:10")).window(|| window!("Win-3,x:31,y:1,w:20,h:10")).window(|| window!("Win-4,x:46,y:1,w:20,h:10")).window(|| window!("Win-5,x:61,y:1,w:20,h:10")).window(|| window!("Win-6,x:1,y:4,w:20,h:10")).window(|| window!("Win-7,x:16,y:4,w:20,h:10")).window(|| window!("Win-8,x:31,y:4,w:20,h:10")).window(|| window!("Win-9,x:46,y:4,w:20,h:10")).window(|| window!("Win-10,x:61,y:4,w:20,h:10")).run().unwrap();
}

#[test]
fn check_add_window() {
    #[Desktop(events =  CommandBarEvents,  commands: [AddWindow], internal = true)]
    struct MyDesktop {
        index: u32,
    }
    impl MyDesktop {
        fn new() -> Self {
            Self {
                base: Desktop::new(),
                index: 1,
            }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Insert"), "Add new_window", mydesktop::Commands::AddWindow);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            match command_id {
                mydesktop::Commands::AddWindow => {
                    let name = format!("Win-{}", self.index);
                    self.index += 1;
                    self.add_window(Window::new(&name, layout!("a:c,w:20,h:10"), window::Flags::None));
                    self.arrange_windows(desktop::ArrangeWindowsMethod::Grid);
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (no windows)')
        Screen.Assert(0xC7E76D8C5E7F81DC)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 1')
        Screen.Assert(0x5BFA1E0142EF45ED)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 2')
        Screen.Assert(0xD2012C0AB876B397)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 3')
        Screen.Assert(0xC918078AE4AF3A0)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 4')
        Screen.Assert(0xE6DFAA0914BD140C)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 5')
        Screen.Assert(0x3303AB0FB4415E89)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 6')
        Screen.Assert(0x2A9128EBDC49B9AB)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 7')
        Screen.Assert(0x4CAA81F585A26D04)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 8')
        Screen.Assert(0x78EAF9A6F827646C)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 9')
        Screen.Assert(0xB5B9048D1B38E8F9)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 10')
        Screen.Assert(0xC13EF322B9A8FA1B)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 11')
        Screen.Assert(0xBCAC5EC3B4B59F0C)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 12')
        Screen.Assert(0xDC880EC0932210A4)
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().run().unwrap();
}

#[test]
fn check_update_desktop_windows_count() {
    #[Desktop(events =  CommandBarEvents+DesktopEvents,  commands: [AddWindow], internal = true)]
    struct MyDesktop {
        index: u32,
    }
    impl MyDesktop {
        fn new() -> Self {
            Self {
                base: Desktop::new(),
                index: 1,
            }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_update_window_count(&mut self, _count: usize) {
            self.arrange_windows(desktop::ArrangeWindowsMethod::Grid);
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Insert"), "Add new_window", mydesktop::Commands::AddWindow);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            match command_id {
                mydesktop::Commands::AddWindow => {
                    let name = format!("Win-{}", self.index);
                    self.index += 1;
                    self.add_window(Window::new(&name, layout!("a:c,w:20,h:10"), window::Flags::None));
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (no windows)')
        Screen.Assert(0xC7E76D8C5E7F81DC)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 1')
        Screen.Assert(0x5BFA1E0142EF45ED)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 2')
        Screen.Assert(0xD2012C0AB876B397)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 3')
        Screen.Assert(0xC918078AE4AF3A0)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 4')
        Screen.Assert(0xE6DFAA0914BD140C)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 5')
        Screen.Assert(0x3303AB0FB4415E89)
        Mouse.Click(77,0,left)    
        // when we close a window it first receives the focus and them it gets closed
        Screen.Paint('Windows: 1,2,4 and 5, no window has focus')
        Screen.Assert(0x18002E09EF88A2CA)
        Mouse.Click(37,0,left)
        Screen.Paint('Windows: 2,4 and 5, no window has focus')
        Screen.Assert(0xFECF03BAC60063E7)
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().run().unwrap();
}

#[test]
fn check_window_activation_from_hotkeys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('second window active')
        Screen.Assert(0xD9C42D40B16A6F46)
        Keyboard.Press(Ctrl+3)
        Screen.Paint('first window active')
        Screen.Assert(0x775C95F0EB0C41E6)
        Keyboard.Press(F10)
        Screen.Paint('first window active (nothing happens)')
        Screen.Assert(0x775C95F0EB0C41E6)
        Keyboard.Press(Ctrl+Alt+F10)
        Screen.Paint('second window active (again')
        Screen.Assert(0xD9C42D40B16A6F46)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| window!("Test,x:0,y:1,w:30,h:8,hotkey:Ctrl+3")).window(|| window!("Test,x:30,y:1,w:30,h:8,hotkey:Ctrl+Alt+F10")).run().unwrap();
}

#[test]
fn check_auto_hotkey_on_desktop() {
    #[Desktop(events =  CommandBarEvents+DesktopEvents,  commands: [AddWindow], internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_update_window_count(&mut self, _count: usize) {
            self.arrange_windows(desktop::ArrangeWindowsMethod::Grid);
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Insert"), "Add new_window", mydesktop::Commands::AddWindow);
        }

        fn on_event(&mut self, _: mydesktop::Commands) {
            self.add_window(window!("Test,a:c,w:20,h:10,hotkey:auto"));
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (no windows)')
        Screen.Assert(0xC7E76D8C5E7F81DC)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 1')
        Screen.Assert(0x9A7AB8BB639E5770)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 2')
        Screen.Assert(0x4892F1525B336110)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 3')
        Screen.Assert(0xC6C1BF7A99A1488D)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 4')
        Screen.Assert(0x262A939AE8050523)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 5')
        Screen.Assert(0x25D9AAC6C1CB281C)
        Mouse.Click(77,0,left)    
        // when we close a window it first receives the focus and them it gets closed
        Screen.Paint('Windows: 1,2,4 and 5, no window has focus')
        Screen.Assert(0xA7D1E29A09941CCA)
        Mouse.Click(37,0,left)
        Screen.Paint('Windows: 2,4 and 5, no window has focus')
        Screen.Assert(0x4960349156A97285)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 1 (again - but last and with focus)')
        Screen.Assert(0xAD0E893C6548D6B9)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: 3 (again - but last and with focus)')
        Screen.Assert(0x8084FB5EE9C16C34)
        Keyboard.Press(Insert,6)
        Screen.Paint('6 more window but only 4 have keys')
        Screen.Assert(0x5D21AA1DB419FADF)
        Mouse.Click(17,0,left)
        Screen.Paint('Window with hotkey 2 was destroyes')
        Screen.Assert(0x3A0419B78D3634E7)
        Keyboard.Press(Insert)
        Screen.Paint('Windows: hotkey-2 (again - but last and with focus)')
        Screen.Assert(0x42BE6AB1C9A89F8)

    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().run().unwrap();
}

#[test]
fn check_terminal_size() {
    #[Desktop(overwrite = OnPaint, internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl OnPaint for MyDesktop {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(Character::new('x', Color::Red, Color::Green, CharFlags::None));
            let size = self.terminal_size();
            assert_eq!(size.width, 60);
            assert_eq!(size.height, 10);
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('desktop with red and green')
        Screen.Assert(0xD490E8FF2EC89965)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
#[should_panic(expected = "A desktop object can only be created once (when the application is started) !")]
fn check_error_second_desktop() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x0)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).runtime_check(|| {
        let _ = EmptyDesktop::new(); // should panic
    }).run().unwrap();
}

#[test]
fn check_close_method() {
    #[Desktop(events =  CommandBarEvents,  commands: [Close], internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Insert"), "Close", mydesktop::Commands::Close);
        }

        fn on_event(&mut self, _: mydesktop::Commands) {
            self.close();
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (no windows)')
        Screen.Assert(0x39939B3C25F6B388)
        Keyboard.Press(Insert)
        Screen.Paint('Should close the app')
    ";
    App::new().size(Size::new(80, 15)).debug_script(script).desktop(MyDesktop::new()).command_bar().run().unwrap();
}

#[test]
fn check_on_close_allow() {
    #[Desktop(events = DesktopEvents, internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_close(&mut self) -> ActionRequest {
            ActionRequest::Allow
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with menus)')
        Screen.Assert(0xAB06844D69595285)
        Keyboard.Press(Escape)
        Screen.Paint('Exit from app')
        Screen.Assert(0xD156AD73229C5DB6)
    ";
    App::new().size(Size::new(40, 6)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}

#[test]
fn check_commands_ignored() {
    #[Desktop(events = DesktopEvents, internal = true)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl DesktopEvents for MyDesktop {
        fn on_start(&mut self) {
            // nothing should happen - set_size is ignored for desktop
            self.set_size(1, 1);
            self.set_enabled(false);
            self.set_visible(false);
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (with menus)')
        Screen.Assert(0xAB06844D69595285)
    ";
    App::new().size(Size::new(40, 6)).debug_script(script).desktop(MyDesktop::new()).run().unwrap();
}
