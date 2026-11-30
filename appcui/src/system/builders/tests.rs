use crate::prelude::*;

#[test]
fn check_multi_window_app() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Two windows (Right is focused)')
        Screen.Assert(0xEE2D4597125B108A)
        Mouse.Click(5,3,left)
        Screen.Paint('2. Left window focused')
        Screen.Assert(0x5D488BE0D9FF0282)
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Left,x:1,y:1,w:26,h:7");
            w.add(label!("'Multi-window',a:c,w:14,h:1"));
            w
        })
        .window(|| {
            let mut w = window!("Right,x:30,y:2,w:26,h:7");
            w.add(label!("'mode',a:c,w:6,h:1"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_single_window_app() {
    #[MainWindow(events = CommandBarEvents, internal: true, commands: Ping)]
    struct DemoWindow {
        info: Handle<Label>,
    }
    impl DemoWindow {
        fn new() -> Self {
            let mut w = Self {
                base: MainWindow::new(),
                info: Handle::None,
            };
            w.info = w.add(label!("'Press F1',a:c,w:16,h:1"));
            w
        }
    }
    impl CommandBarEvents for DemoWindow {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Ping", demowindow::Commands::Ping);
        }

        fn on_event(&mut self, command_id: demowindow::Commands) {
            if command_id == demowindow::Commands::Ping {
                let h = self.info;
                if let Some(label) = self.control_mut(h) {
                    label.set_caption("Ping received");
                }
            }
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Single window fills the desktop')
        Screen.Assert(0x9F379C6284FD168A)
        Keyboard.Press(F1)
        Screen.Paint('2. Command bar action updated the label')
        Screen.Assert(0xC80BD2A39DFC42BA)
    ";
    App::main_window(DemoWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .command_bar()
        .run()
        .unwrap();
}

#[test]
fn check_main_window_on_cancel() {
    #[MainWindow(events = WindowEvents, internal: true)]
    struct DemoWindow {}
    impl DemoWindow {
        fn new() -> Self {
            let mut w = Self {
                base: MainWindow::new(),
            };
            w.add(label!("'Press Escape to exit',a:c,w:22,h:1"));
            w
        }
    }
    impl WindowEvents for DemoWindow {
        fn on_cancel(&mut self) -> ActionRequest {
            if dialogs::validate("Exit", "Close application ?") {
                ActionRequest::Allow
            } else {
                ActionRequest::Deny
            }
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial main window')
        Screen.Assert(0xBFF76BD46D05AFA0)
        Keyboard.Press(Escape)
        Screen.Paint('2. Exit question')
        Screen.Assert(0xF2BE1C5B4F33C872)
        Keyboard.Press(Escape)
        Screen.Paint('3. Dialog dismissed, app still running')
        Screen.Assert(0xBFF76BD46D05AFA0)
        Keyboard.Press(Escape)
        Screen.Paint('4. Exit question again')
        Screen.Assert(0xF2BE1C5B4F33C872)
        Keyboard.Press(Alt+Y)
        Screen.Paint('5. App should already be closed')
        Screen.Assert(0x0)
    ";
    App::main_window(DemoWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .run()
        .unwrap();
}

#[test]
fn check_frame_app() {
    struct Demo {
        message: &'static str,
    }
    impl FrameApp for Demo {
        fn on_key_event(&mut self, key: Key, _ch: char) {
            if key.value() == key!("Space") {
                self.message = "Space pressed";
            }
        }

        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Frame app", charattr!("yellow,black"), false);
            surface.write_string(1, 3, self.message, charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial frame')
        Screen.Assert(0xBFFBEFDBE38A038D)
        Keyboard.Press(Space)
        Screen.Paint('2. After Space')
        Screen.Assert(0x5B85D6B71128F54A)
    ";
    App::frame_app(Demo { message: "Waiting..." })
        .size(Size::new(40, 10))
        .debug_script(script)
        .title("Frame")
        .auto_close(false)
        .run()
        .unwrap();
}

#[test]
fn check_input_app() {
    struct Demo {
        message: String,
    }
    impl InputApp for Demo {
        fn on_key_event(&mut self, key: Key, _ch: char) -> EventProcessStatus {
            if key.value() == key!("Enter") {
                self.message = "Enter pressed".to_string();
                EventProcessStatus::Processed
            } else {
                EventProcessStatus::Ignored
            }
        }

        fn on_mouse_event(&mut self, ev: &MouseEvent) -> EventProcessStatus {
            if let MouseEvent::Pressed(data) = ev {
                self.message = format!("Click {},{}", data.x, data.y);
                EventProcessStatus::Processed
            } else {
                EventProcessStatus::Ignored
            }
        }

        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Input app", charattr!("aqua,black"), false);
            surface.write_string(1, 3, &self.message, charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial input surface')
        Screen.Assert(0x584EAE4CD6A78BB3)
        Keyboard.Press(Enter)
        Screen.Paint('2. After Enter')
        Screen.Assert(0xAB25ECE3B88FEB18)
        Mouse.Click(8,6,left)
        Screen.Paint('3. After mouse click')
        Screen.Assert(0x93C5ABD2F47381A)
    ";
    App::input_app(Demo {
        message: "Waiting...".to_string(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .title("Input")
    .auto_close(false)
    .run()
    .unwrap();
}

#[test]
fn check_frame_app_dialog() {
    struct Demo;
    impl FrameApp for Demo {
        fn on_key_event(&mut self, key: Key, _ch: char) {
            if key.value() == key!("Escape") && dialogs::validate("Quit", "Do you want to quit?") {
                App::close();
            }
        }

        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Hello from AppCUI", charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial frame')
        Screen.Assert(0xAE9496644F04E6EF)
        Keyboard.Press(Escape)
        Screen.Paint('2. Quit dialog')
        Screen.Assert(0x386C2EC1F28985CC)
        Keyboard.Press(Escape)
        Screen.Paint('3. Dialog dismissed')
        Screen.Assert(0xAE9496644F04E6EF)
        Keyboard.Press(Escape)
        Screen.Paint('4. Quit dialog again')
        Screen.Assert(0x386C2EC1F28985CC)
        Keyboard.Press(Alt+Y)
    ";
    App::frame_app(Demo {})
        .size(Size::new(40, 10))
        .debug_script(script)
        .title("Frame")
        .auto_close(false)
        .run()
        .unwrap();
}

#[test]
fn check_input_app_dialog() {
    struct Demo;
    impl InputApp for Demo {
        fn on_key_event(&mut self, key: Key, _ch: char) -> EventProcessStatus {
            if key.value() == key!("Escape") {
                if dialogs::validate("Quit", "Do you want to quit?") {
                    App::close();
                }
                EventProcessStatus::Processed
            } else {
                EventProcessStatus::Ignored
            }
        }

        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Hello from AppCUI", charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial input surface')
        Screen.Assert(0xAE9496644F04E6EF)
        Keyboard.Press(Escape)
        Screen.Paint('2. Quit dialog')
        Screen.Assert(0x386C2EC1F28985CC)
        Keyboard.Press(Escape)
        Screen.Paint('3. Dialog dismissed')
        Screen.Assert(0xAE9496644F04E6EF)
        Keyboard.Press(Escape)
        Screen.Paint('4. Quit dialog again')
        Screen.Assert(0x386C2EC1F28985CC)
        Keyboard.Press(Alt+Y)
    ";
    App::input_app(Demo {})
        .size(Size::new(40, 10))
        .debug_script(script)
        .title("Input")
        .auto_close(false)
        .run()
        .unwrap();
}

#[test]
fn check_palette_as_rgb_rejects_terminal_palette() {
    // The default palette is Terminal, so enabling RGB alone is rejected.
    let err = App::new().palette_as_rgb(true).run().unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);

    // Either call order is the same pair once the builder is consumed.
    let err = App::new()
        .palette(crate::backend::Palette::Terminal)
        .palette_as_rgb(true)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);

    let err = App::new()
        .palette_as_rgb(true)
        .palette(crate::backend::Palette::Terminal)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
}
