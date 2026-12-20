use std::sync::{Arc, Mutex};

use crate::prelude::*;

fn record(log: &Arc<Mutex<Vec<String>>>, entry: impl Into<String>) {
    log.lock().unwrap().push(entry.into());
}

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
            let mut w = Self { base: MainWindow::new() };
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
fn check_frame_app_fps() {
    struct Demo;
    impl FrameApp for Demo {
        fn on_paint(&self, _: &mut Surface) {}
    }

    App::frame_app(Demo)
        .size(Size::new(20, 10))
        .debug_script("{ screen.visible = false }")
        .auto_close(false)
        .fps(60)
        .run()
        .unwrap();
}

#[test]
fn check_frame_app_default_input() {
    // on_key_event and on_mouse_event keep the empty defaults.
    struct Demo;
    impl FrameApp for Demo {
        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Still here", charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial frame')
        Screen.Assert(0xA217FB5E50E7C291)
        Keyboard.Press(Space)
        Screen.Paint('2. After Space')
        Screen.Assert(0xA217FB5E50E7C291)
        Mouse.Click(4,2,left)
        Screen.Paint('3. After click')
        Screen.Assert(0xA217FB5E50E7C291)
    ";
    App::frame_app(Demo)
        .size(Size::new(40, 10))
        .debug_script(script)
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
fn check_input_app_default_input() {
    // on_key_event and on_mouse_event keep the empty defaults.
    struct Demo;
    impl InputApp for Demo {
        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "Still here", charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial input surface')
        Screen.Assert(0xA217FB5E50E7C291)
        Keyboard.Press(Space)
        Screen.Paint('2. After Space')
        Screen.Assert(0xA217FB5E50E7C291)
        Mouse.Click(4,2,left)
        Screen.Paint('3. After click')
        Screen.Assert(0xA217FB5E50E7C291)
    ";
    App::input_app(Demo)
        .size(Size::new(40, 10))
        .debug_script(script)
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
fn check_frame_app_clear_char() {
    struct Demo;
    impl FrameApp for Demo {
        fn on_paint(&self, _: &mut Surface) {}
    }

    // Nothing is painted, so the screen is the fill character.
    let script = "
        { screen.visible = false }
        Screen.Paint('1. X, red on black')
        Screen.Assert(0xB5A9F96EDF9F9A25)
    ";
    App::frame_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("X,red,black")))
        .run()
        .unwrap();

    let script = "
        { screen.visible = false }
        Screen.Paint('2. Dot, yellow on blue')
        Screen.Assert(0x67BD8446D72D06A5)
    ";
    App::frame_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!(".,yellow,blue")))
        .run()
        .unwrap();
}

#[test]
fn check_input_app_clear_char() {
    struct Demo;
    impl InputApp for Demo {
        fn on_paint(&self, _: &mut Surface) {}
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. X, red on black')
        Screen.Assert(0xB5A9F96EDF9F9A25)
    ";
    App::input_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("X,red,black")))
        .run()
        .unwrap();

    let script = "
        { screen.visible = false }
        Screen.Paint('2. Dot, yellow on blue')
        Screen.Assert(0x67BD8446D72D06A5)
    ";
    App::input_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!(".,yellow,blue")))
        .run()
        .unwrap();
}

#[test]
fn check_scene_app_clear_char_fill() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main;
    impl Scene<Data, Screens> for Main {
        fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. X, red on black')
        Screen.Assert(0xB5A9F96EDF9F9A25)
    ";
    App::scene_app(Data)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("X,red,black")))
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();

    let script = "
        { screen.visible = false }
        Screen.Paint('2. Dot, yellow on blue')
        Screen.Assert(0x67BD8446D72D06A5)
    ";
    App::scene_app(Data)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!(".,yellow,blue")))
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_palette_as_rgb_rejects_terminal_palette() {
    const MESSAGE: &str = "palette_as_rgb(true) has no effect with Palette::Terminal. Select Palette::BuiltIn or Palette::Custom as well.";

    // The default palette is Terminal, so enabling RGB alone is rejected.
    let err = App::new().palette_as_rgb(true).run().unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert_eq!(err.to_string(), MESSAGE);

    // Either call order is the same pair once the builder is consumed.
    let err = App::new()
        .palette(crate::backend::Palette::Terminal)
        .palette_as_rgb(true)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert_eq!(err.to_string(), MESSAGE);

    let err = App::new()
        .palette_as_rgb(true)
        .palette(crate::backend::Palette::Terminal)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert_eq!(err.to_string(), MESSAGE);
}

#[test]
fn check_restore_screen() {
    let mut builder = super::InternalBuilder::new();
    assert!(builder.restore_screen);

    builder.restore_screen(false);
    assert!(!builder.restore_screen);

    builder.restore_screen(true);
    assert!(builder.restore_screen);
}

#[test]
fn check_app_restore_screen() {
    App::new()
        .size(Size::new(20, 10))
        .debug_script("{ screen.visible = false }")
        .restore_screen(false)
        .run()
        .unwrap();

    App::new()
        .size(Size::new(20, 10))
        .debug_script("{ screen.visible = false }")
        .restore_screen(true)
        .run()
        .unwrap();
}

#[test]
fn check_is_palette_changed() {
    let mut builder = super::InternalBuilder::new();
    // Terminal, without RGB, is the default and is not a palette change.
    assert!(!builder.is_palette_changed());

    builder.palette = crate::backend::Palette::BuiltIn;
    assert!(builder.is_palette_changed());

    builder.palette = crate::backend::Palette::Custom(crate::backend::ColorPalette::built_in());
    assert!(builder.is_palette_changed());

    // RGB mode reports the palette as unchanged, including for BuiltIn and Custom.
    builder.use_rgb_for_palette = true;
    assert!(!builder.is_palette_changed());

    builder.palette = crate::backend::Palette::BuiltIn;
    assert!(!builder.is_palette_changed());

    builder.palette = crate::backend::Palette::Terminal;
    assert!(!builder.is_palette_changed());
}

#[test]
fn check_scene_app() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        message: &'static str,
    }
    impl Scene<Data, Screens> for Main {
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, _ch: char) {
            if key.value() == key!("Space") {
                self.message = "Space pressed";
            }
        }

        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            surface.write_string(1, 1, "Scene app", charattr!("yellow,black"), false);
            surface.write_string(1, 3, self.message, charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial scene')
        Screen.Assert(0xDB88A169DD7965EE)
        Keyboard.Press(Space)
        Screen.Paint('2. After Space')
        Screen.Assert(0xB1E3862555FA0229)
    ";
    App::scene_app(Data)
        .size(Size::new(40, 10))
        .debug_script(script)
        .scene(Screens::Main, Main { message: "Waiting..." })
        .start_scene(Screens::Main)
        .auto_close(false)
        .run()
        .unwrap();
}

#[test]
fn check_scene_app_fps() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main;
    impl Scene<Data, Screens> for Main {
        fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    }

    App::scene_app(Data)
        .size(Size::new(20, 10))
        .debug_script("{ screen.visible = false }")
        .auto_close(false)
        .fps(60)
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_scene_app_default_input() {
    // on_key_pressed and on_mouse_event keep the empty defaults.
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main;
    impl Scene<Data, Screens> for Main {
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            surface.write_string(1, 1, "Still here", charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial scene')
        Screen.Assert(0xA217FB5E50E7C291)
        Keyboard.Press(Space)
        Screen.Paint('2. After Space')
        Screen.Assert(0xA217FB5E50E7C291)
        Mouse.Click(4,2,left)
        Screen.Paint('3. After click')
        Screen.Assert(0xA217FB5E50E7C291)
    ";
    App::scene_app(Data)
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_scene_app_switch() {
    #[derive(SharedData)]
    struct Data {
        visits: u32,
        log: Arc<Mutex<Vec<String>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Title,
        Play,
        Credits,
    }
    struct Title;
    impl Scene<Data, Screens> for Title {
        fn on_init(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "init:Title");
        }
        fn on_enter(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "enter:Title");
        }
        fn on_exit(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "exit:Title");
        }
        fn on_close(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "close:Title");
        }
        fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, key: Key, _ch: char) {
            if key.value() == key!("Enter") {
                ctx.goto_scene(Screens::Play);
            } else if key.value() == key!("S") {
                ctx.goto_scene(Screens::Title);
            } else if key.value() == key!("Q") {
                ctx.close();
            }
        }
        fn on_paint(&self, ctx: &Context<Data, Screens>, surface: &mut Surface) {
            let text = format!("Title {}", ctx.data().visits);
            surface.write_string(1, 1, &text, charattr!("white,black"), false);
        }
    }
    struct Play;
    impl Scene<Data, Screens> for Play {
        fn on_init(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "init:Play");
        }
        fn on_enter(&mut self, ctx: &mut Context<Data, Screens>) {
            ctx.data_mut().visits += 1;
            record(&ctx.data().log, "enter:Play");
        }
        fn on_exit(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "exit:Play");
        }
        fn on_close(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "close:Play");
        }
        fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, _key: Key, _ch: char) {
            ctx.goto_scene(Screens::Title);
        }
        fn on_paint(&self, ctx: &Context<Data, Screens>, surface: &mut Surface) {
            let text = format!("Play {}", ctx.data().visits);
            surface.write_string(1, 1, &text, charattr!("aqua,black"), false);
        }
    }
    struct Credits;
    impl Scene<Data, Screens> for Credits {
        fn on_init(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "init:Credits");
        }
        fn on_enter(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "enter:Credits");
        }
        fn on_close(&mut self, ctx: &mut Context<Data, Screens>) {
            record(&ctx.data().log, "close:Credits");
        }
        fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Title')
        Screen.Assert(0x26605A0D70230AB5)
        Keyboard.Press(S)
        Screen.Paint('2. Staying on the title does nothing')
        Screen.Assert(0x26605A0D70230AB5)
        Keyboard.Press(Enter)
        Screen.Paint('3. Play')
        Screen.Assert(0xD705C9D2C2E27130)
        Keyboard.Press(Space)
        Screen.Paint('4. Title after one visit')
        Screen.Assert(0xE4F1FAFC1B7CDBB4)
        Keyboard.Press(Q)
        Screen.Paint('5. App should already be closed')
        Screen.Assert(0x0)
    ";
    App::scene_app(Data { visits: 0, log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ', white, black")))
        .scene(Screens::Title, Title)
        .scene(Screens::Play, Play)
        .scene(Screens::Credits, Credits)
        .start_scene(Screens::Title)
        .run()
        .unwrap();

    // Credits is registered but never entered, so it is absent.
    // Close runs in index order after the current scene's on_exit.
    assert_eq!(
        log.lock().unwrap().as_slice(),
        [
            "init:Title",
            "enter:Title",
            "exit:Title",
            "init:Play",
            "enter:Play",
            "exit:Play",
            "enter:Title",
            "exit:Title",
            "close:Title",
            "close:Play",
        ]
    );
}

#[test]
fn check_scene_app_mouse() {
    #[derive(SharedData)]
    struct Data {
        log: Arc<Mutex<Vec<String>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        message: String,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if let MouseEvent::Pressed(data) = ev {
                self.message = format!("Click {},{}", data.x, data.y);
                record(&ctx.data().log, self.message.clone());
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            surface.write_string(1, 1, "Mouse", charattr!("aqua,black"), false);
            surface.write_string(1, 3, &self.message, charattr!("white,black"), false);
        }
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial scene')
        Screen.Assert(0x1FC3563CD7ED9E0B)
        Mouse.Click(8,6,left)
        Screen.Paint('2. After mouse click')
        Screen.Assert(0xE8C27722FA293F4C)
    ";
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ', white, black")))
        .scene(
            Screens::Main,
            Main {
                message: "Ready".to_string(),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["Click 8,6"]);

    // Fixed 10x4 is centered at (15, 3) in a 40x10 terminal, so a click at
    // terminal (17, 5) is scene-local (2, 2).
    let log = Arc::new(Mutex::new(Vec::new()));
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Fixed scene')
        Screen.Assert(0x295C625535BF2C8B)
        Mouse.Click(17,5,left)
        Screen.Paint('2. Scene-local click')
        Screen.Assert(0x5E3F392FC6A5A242)
    ";
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ', white, black")))
        .scene_size(SceneSize::Fixed(Size::new(10, 4)))
        .scene(
            Screens::Main,
            Main {
                message: "Ready".to_string(),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["Click 2,2"]);
}

#[test]
fn check_scene_app_clear_char() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        text: &'static str,
    }
    impl Scene<Data, Screens> for Main {
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, _ch: char) {
            if key.value() == key!("Space") {
                self.text = "Hi";
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            surface.write_string(1, 1, self.text, charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Hello')
        Screen.Assert(0xF55B3A54C200707)
        Keyboard.Press(Space)
        Screen.Paint('2. Hi leaves the rest of Hello')
        Screen.Assert(0x17C8427FCD1F770B)
    ";
    App::scene_app(Data)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .scene(Screens::Main, Main { text: "Hello" })
        .start_scene(Screens::Main)
        .run()
        .unwrap();

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Hello')
        Screen.Assert(0xF55B3A54C200707)
        Keyboard.Press(Space)
        Screen.Paint('2. Hi on a cleared screen')
        Screen.Assert(0x1AC9029EA6541244)
    ";
    App::scene_app(Data)
        .size(Size::new(20, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ', white, black")))
        .scene(Screens::Main, Main { text: "Hello" })
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_scene_app_scene_size() {
    #[derive(SharedData)]
    struct Data {
        log: Arc<Mutex<Vec<String>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main;
    impl Scene<Data, Screens> for Main {
        fn on_enter(&mut self, ctx: &mut Context<Data, Screens>) {
            let size = ctx.scene_size();
            record(&ctx.data().log, format!("enter:{}x{}", size.width, size.height));
        }
        fn on_resize(&mut self, ctx: &mut Context<Data, Screens>, size: Size) {
            record(&ctx.data().log, format!("resize:{}x{}", size.width, size.height));
        }
        fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script("{ screen.visible = false }\nTerminal.Resize(20, 8)")
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    // The scene is entered before the desktop is laid out, then resized to the terminal.
    assert_eq!(log.lock().unwrap().as_slice(), ["enter:0x0", "resize:40x10", "resize:20x8"]);

    // Fixed keeps its size, so a terminal resize does not call on_resize.
    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script("{ screen.visible = false }\nTerminal.Resize(30, 12)")
        .scene_size(SceneSize::Fixed(Size::new(10, 4)))
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["enter:10x4"]);

    // A zero-size desktop uses scale 1 (8x4). Layout then fits 40x10 at scale 2 (16x8).
    // 6x5 is smaller than 8x4, so the scale stays 1.
    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script("{ screen.visible = false }\nTerminal.Resize(6, 5)")
        .scene_size(SceneSize::Fit(Size::new(8, 4)))
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["enter:8x4", "resize:16x8", "resize:8x4"]);

    // A zero-size desktop yields 1x1. Layout then fits 2:1 into 40x10 (20x10).
    // In 30x20 the width is the limit, so the scene is 30x15.
    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script("{ screen.visible = false }\nTerminal.Resize(30, 20)")
        .scene_size(SceneSize::AspectRatio(2, 1))
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["enter:1x1", "resize:20x10", "resize:30x15"]);
}

#[test]
fn check_scene_app_auto_close() {
    #[derive(SharedData)]
    struct Data {
        log: Arc<Mutex<Vec<String>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        message: &'static str,
    }
    impl Scene<Data, Screens> for Main {
        fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, key: Key, _ch: char) {
            if key.value() == key!("Escape") {
                self.message = "Escape pressed";
                record(&ctx.data().log, "escape");
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            surface.write_string(1, 1, self.message, charattr!("white,black"), false);
        }
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Before Escape')
        Screen.Assert(0x9F321AE3F16CB52E)
        Keyboard.Press(Escape)
        Screen.Paint('2. App should already be closed')
        Screen.Assert(0x0)
    ";
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .scene(Screens::Main, Main { message: "Waiting" })
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert!(log.lock().unwrap().is_empty());

    let log = Arc::new(Mutex::new(Vec::new()));
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Before Escape')
        Screen.Assert(0x9F321AE3F16CB52E)
        Keyboard.Press(Escape)
        Screen.Paint('2. Escape reached the scene')
        Screen.Assert(0xB433E571FDD5A962)
    ";
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .scene(Screens::Main, Main { message: "Waiting" })
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(log.lock().unwrap().as_slice(), ["escape"]);
}

#[test]
fn check_scene_app_rejects_invalid_setup() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
        Other,
    }
    struct Page;
    impl Scene<Data, Screens> for Page {
        fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    }

    #[derive(Copy, Clone)]
    enum BadScreens {
        Main,
        Ghost,
    }
    impl SceneType for BadScreens {
        const COUNT: usize = 1;
        fn index(&self) -> usize {
            match self {
                BadScreens::Main => 0,
                BadScreens::Ghost => 9,
            }
        }
        fn name(&self) -> &'static str {
            match self {
                BadScreens::Main => "Main",
                BadScreens::Ghost => "Ghost",
            }
        }
        fn from_index(index: usize) -> Option<Self> {
            if index == 0 {
                Some(BadScreens::Main)
            } else {
                None
            }
        }
    }
    struct BadPage;
    impl Scene<Data, BadScreens> for BadPage {
        fn on_paint(&self, _: &Context<Data, BadScreens>, _: &mut Surface) {}
    }

    let err = App::scene_app(Data).scene(Screens::Main, Page).run().unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Start scene not defined"));

    let err = App::scene_app(Data)
        .scene(Screens::Other, Page)
        .start_scene(Screens::Main)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Main"));

    let err = App::scene_app(Data)
        .scene(Screens::Main, Page)
        .scene(Screens::Main, Page)
        .start_scene(Screens::Main)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("multiple times"));

    let err = App::scene_app(Data)
        .scene(Screens::Main, Page)
        .start_scene(Screens::Main)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InitializationFailure);
    assert!(err.to_string().contains("Other"));

    let err = App::scene_app(Data)
        .scene(BadScreens::Ghost, BadPage)
        .start_scene(BadScreens::Main)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("out of bounds"));

    let err = App::scene_app(Data)
        .scene(BadScreens::Main, BadPage)
        .start_scene(BadScreens::Ghost)
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Start scene index out of bounds"));

    let err = App::scene_app(Data)
        .scene(Screens::Main, Page)
        .scene(Screens::Other, Page)
        .start_scene(Screens::Main)
        .scene_size(SceneSize::Fixed(Size::new(0, 4)))
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Scene size is not valid"));

    let err = App::scene_app(Data)
        .scene(Screens::Main, Page)
        .scene(Screens::Other, Page)
        .start_scene(Screens::Main)
        .scene_size(SceneSize::Fit(Size::new(8, 0)))
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Scene size is not valid"));

    let err = App::scene_app(Data)
        .scene(Screens::Main, Page)
        .scene(Screens::Other, Page)
        .start_scene(Screens::Main)
        .scene_size(SceneSize::AspectRatio(0, 9))
        .run()
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidParameter);
    assert!(err.to_string().contains("Aspect ratio is not valid"));
}

#[test]
fn check_frame_app_timer_tick() {
    // Timer.Tick(n) drives on_update: every tick is delivered (with its value) and followed by a frame
    struct Demo {
        frames: u64,
        running: bool,
        log: Arc<Mutex<Vec<String>>>,
    }
    impl FrameApp for Demo {
        fn on_start(&mut self) {
            record(&self.log, "start");
        }
        fn on_update(&mut self, ticks: u64) {
            record(&self.log, format!("update {ticks}"));
            if self.running {
                self.frames += 1;
            }
        }
        fn on_key_event(&mut self, key: Key, _ch: char) {
            if key.value() == key!("Space") {
                self.running = !self.running;
            }
        }
        fn on_paint(&self, surface: &mut Surface) {
            let text = format!("Frames: {} ({})", self.frames, if self.running { "running" } else { "stopped" });
            surface.write_string(1, 1, &text, charattr!("white,black"), false);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. No ticks yet: Frames: 0 (running)')
        Screen.Assert(0x83626CE73EF2D27)
        Timer.Assert(running, all)
        Timer.Tick(2)
        Screen.Paint('2. After 2 ticks: Frames: 2 (running)')
        Screen.Assert(0x96EC53DBCDE64B25)
        Keyboard.Press(Space)
        Timer.Tick(3)
        Screen.Paint('3. Stopped, 3 more ticks: Frames: 2 (stopped)')
        Screen.Assert(0x88050078B107D50B)
        Keyboard.Press(Space)
        Timer.Tick(1)
        Screen.Paint('4. Running again, 1 tick: Frames: 3 (running)')
        Screen.Assert(0x4999696844A6FC24)
    ";
    let log = Arc::new(Mutex::new(Vec::new()));
    App::frame_app(Demo {
        frames: 0,
        running: true,
        log: log.clone(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .run()
    .unwrap();
    assert_eq!(
        log.lock().unwrap().as_slice(),
        ["start", "update 1", "update 2", "update 3", "update 4", "update 5", "update 6"]
    );
}

#[test]
fn check_timer_tick_without_timers() {
    // an InputApp has no timer: Timer.Tick(n) has nothing to deliver to
    struct Demo;
    impl InputApp for Demo {
        fn on_paint(&self, surface: &mut Surface) {
            surface.write_string(1, 1, "No timer", charattr!("white,black"), false);
        }
    }
    let script = "
        { screen.visible = false }
        Timer.Tick(10)
        Screen.Paint('1. Nothing changed')
        Screen.Assert(0x431C26F93B722683)
    ";
    App::input_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .run()
        .unwrap();
}

#[test]
#[should_panic(expected = "Timer.Assert(paused, 0) failed: slot 0 is running. Timers: slot 0 = running, tick 3, control")]
fn check_timer_assert_failure_lists_the_timers() {
    // a failed Timer.Assert names the problem and lists every timer, so the slot numbers can be found
    struct Demo;
    impl FrameApp for Demo {
        fn on_paint(&self, _surface: &mut Surface) {}
    }
    let script = "
        Timer.Tick(3)
        Timer.Assert(paused, 0)
    ";
    App::frame_app(Demo)
        .size(Size::new(20, 10))
        .debug_script(script)
        .run()
        .unwrap();
}

#[test]
#[should_panic(expected = "Timer.Assert(running, all) failed: there is no timer. Timers: none")]
fn check_timer_assert_all_needs_a_timer() {
    // an InputApp has no timer: 'running, all' fails instead of passing on an empty list
    struct Demo;
    impl InputApp for Demo {
        fn on_paint(&self, _surface: &mut Surface) {}
    }
    App::input_app(Demo)
        .size(Size::new(20, 10))
        .debug_script("Timer.Assert(running, all)")
        .run()
        .unwrap();
}
