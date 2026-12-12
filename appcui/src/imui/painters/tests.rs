use std::sync::{Arc, Mutex};

use crate::imui::painters::{CheckBoxPainter, FrameButtonPainter, OnOffPainter, RadioBoxPainter, TextButtonPainter, TextPainter};
use crate::imui::{Button, Display, Radio, StateAttr, Toggle};
use crate::prelude::*;

#[test]
fn check_text_button_painter() {
    #[derive(SharedData)]
    struct Data {
        clicks: Arc<Mutex<u32>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        button: Button<TextButtonPainter>,
        count: u32,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.button.process(*ev).clicked() {
                self.count += 1;
                *ctx.data().clicks.lock().unwrap() = self.count;
                let text = format!("Clicked {} times", self.count);
                self.button.set_text(&text);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.button.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial (normal: white on blue)')
        Screen.Assert(0x1D60D65D9DD42252)
        Mouse.Move(10,3)
        Screen.Paint('2. Hovered (black on yellow)')
        Screen.Assert(0x5CFC2628D3F064A2)
        Mouse.Press(10,3,left)
        Screen.Paint('3. Pressed (white on red)')
        Screen.Assert(0x2847F883BB1F9BD2)
        Mouse.Release(10,3,left)
        Screen.Paint('4. Released inside -> clicked once, still hovered')
        Screen.Assert(0x6B7E5E9B5CF34955)
        Mouse.Move(30,7)
        Screen.Paint('5. Mouse left the button -> normal')
        Screen.Assert(0x31DD78EC5AA6FA71)
        Mouse.Click(12,4,left)
        Screen.Paint('6. Second click -> clicked twice')
        Screen.Assert(0xC9196DACC0B98C8A)
        Mouse.Drag(10,3,30,7)
        Screen.Paint('7. Pressed inside, released outside -> no click')
        Screen.Assert(0xAD818F4A21C202BA)
        Mouse.Press(30,7,left)
        Mouse.Release(10,3,left)
        Screen.Paint('8. Pressed outside, released inside -> no click, hovered')
        Screen.Assert(0xC9196DACC0B98C8A)
    ";
    let attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let clicks = Arc::new(Mutex::new(0));
    App::scene_app(Data { clicks: clicks.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                button: Button::new(Rect::with_size(5, 2, 20, 3), TextButtonPainter::new("Press me", attr)),
                count: 0,
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(*clicks.lock().unwrap(), 2);
}

#[test]
fn check_frame_button_painter() {
    #[derive(SharedData)]
    struct Data {
        clicks: Arc<Mutex<u32>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        button: Button<FrameButtonPainter>,
        count: u32,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.button.process(*ev).clicked() {
                self.count += 1;
                *ctx.data().clicks.lock().unwrap() = self.count;
                let text = format!("Clicked {} times", self.count);
                self.button.set_text(&text);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.button.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial (frame: aqua on blue, text: white on blue)')
        Screen.Assert(0x5F109FF3AC8FE47A)
        Mouse.Move(10,3)
        Screen.Paint('2. Hovered (frame: red on yellow, text: black on yellow)')
        Screen.Assert(0x61D261EDD818252E)
        Mouse.Press(10,3,left)
        Screen.Paint('3. Pressed (frame: yellow on red, text: white on red)')
        Screen.Assert(0x20CC46BD3CABA3CA)
        Mouse.Release(10,3,left)
        Screen.Paint('4. Released inside -> clicked once, still hovered')
        Screen.Assert(0x4CF7E85A003CFCFD)
        Mouse.Move(30,7)
        Screen.Paint('5. Mouse left the button -> normal')
        Screen.Assert(0x7C3427CC0B0ADB3D)
        Mouse.Click(12,4,left)
        Screen.Paint('6. Second click -> clicked twice')
        Screen.Assert(0xB1E257F349E46D72)
        Mouse.Drag(10,3,30,7)
        Screen.Paint('7. Pressed inside, released outside -> no click')
        Screen.Assert(0x8FCF7F25DAFFC386)
        Mouse.Press(30,7,left)
        Mouse.Release(10,3,left)
        Screen.Paint('8. Pressed outside, released inside -> no click, hovered')
        Screen.Assert(0xB1E257F349E46D72)
    ";
    let frame_attr = StateAttr::new(charattr!("aqua,blue"))
        .with_hovered(charattr!("red,yellow"))
        .with_pressed(charattr!("yellow,red"))
        .with_inactive(charattr!("gray,black"));
    let text_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let clicks = Arc::new(Mutex::new(0));
    App::scene_app(Data { clicks: clicks.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                button: Button::new(
                    Rect::with_size(5, 2, 20, 3),
                    FrameButtonPainter::new("Press me", text_attr, frame_attr, LineType::Single),
                ),
                count: 0,
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(*clicks.lock().unwrap(), 2);
}

#[test]
fn check_on_off_painter() {
    #[derive(SharedData)]
    struct Data {
        changes: Arc<Mutex<Vec<bool>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        sound: Toggle<OnOffPainter>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            let r = self.sound.process(*ev);
            if r.changed() {
                ctx.data().changes.lock().unwrap().push(r.checked());
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.sound.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: OFF selected (black on green), ON unselected (silver on gray)')
        Screen.Assert(0x237D915E374B3D54)
        Mouse.Move(5,2)
        Screen.Paint('2. Hovered: OFF selected (black on aqua), text yellow')
        Screen.Assert(0xE9A8D91200E953E7)
        Mouse.Press(5,2,left)
        Screen.Paint('3. Pressed: OFF selected (white on dark green)')
        Screen.Assert(0xBCF645C21921D63)
        Mouse.Release(5,2,left)
        Screen.Paint('4. Released inside -> ON selected, still hovered')
        Screen.Assert(0x8F6701568E4213F1)
        Mouse.Move(30,7)
        Screen.Paint('5. Mouse left the toggle -> ON selected, normal')
        Screen.Assert(0x17C1D0F5E16EF6C9)
        Mouse.Click(15,2,left)
        Screen.Paint('6. Click on the text -> OFF selected, hovered')
        Screen.Assert(0xE9A8D91200E953E7)
        Mouse.Drag(5,2,30,7)
        Screen.Paint('7. Pressed inside, released outside -> still OFF')
        Screen.Assert(0x237D915E374B3D54)
        Mouse.Press(30,7,left)
        Mouse.Release(5,2,left)
        Screen.Paint('8. Pressed outside, released inside -> still OFF, hovered')
        Screen.Assert(0xE9A8D91200E953E7)
    ";
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("yellow,black"))
        .with_inactive(charattr!("gray,black"));
    let selected_attr = StateAttr::new(charattr!("black,green"))
        .with_hovered(charattr!("black,aqua"))
        .with_pressed(charattr!("white,darkgreen"))
        .with_inactive(charattr!("black,gray"));
    let unselected_attr = StateAttr::new(charattr!("silver,gray"))
        .with_hovered(charattr!("white,gray"))
        .with_pressed(charattr!("white,gray"))
        .with_inactive(charattr!("black,gray"));
    let changes = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { changes: changes.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                sound: Toggle::new(
                    Rect::with_size(2, 2, 20, 1),
                    OnOffPainter::new("Sound", text_attr, selected_attr, unselected_attr),
                    false,
                ),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(changes.lock().unwrap().as_slice(), [true, false]);
}

#[test]
fn check_text_painter() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        add: Button<TextButtonPainter>,
        label: Display<TextPainter>,
        count: u32,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, _: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.add.process(*ev).clicked() {
                self.count += 1;
                let text = format!("Clicks: {}", self.count);
                self.label.set_text(&text);
            }
        }
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, _: char) {
            if key.value() == key!("Space") {
                let visible = self.label.is_visible();
                self.label.set_visible(!visible);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.add.paint(surface);
            self.label.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: label Clicks: 0 (yellow on dark blue, filled on 20 columns)')
        Screen.Assert(0xDE596FED0CBE6F83)
        Mouse.Move(5,5)
        Screen.Paint('2. Mouse over the label -> no change (label has no state)')
        Screen.Assert(0xDE596FED0CBE6F83)
        Mouse.Click(5,2,left)
        Screen.Paint('3. Add clicked -> Clicks: 1')
        Screen.Assert(0x6A15C586C7E8B58A)
        Mouse.Click(5,2,left)
        Screen.Paint('4. Add clicked again -> Clicks: 2')
        Screen.Assert(0x5117F7EC89EF9899)
        Keyboard.Press(Space)
        Screen.Paint('5. Label hidden')
        Screen.Assert(0x8866C29B77993FCC)
        Keyboard.Press(Space)
        Screen.Paint('6. Label visible again, still Clicks: 2')
        Screen.Assert(0x5117F7EC89EF9899)
    ";
    let button_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    App::scene_app(Data)
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                add: Button::new(Rect::with_size(2, 2, 10, 1), TextButtonPainter::new("Add", button_attr)),
                label: Display::new(Rect::with_size(2, 5, 20, 1), TextPainter::new("Clicks: 0", charattr!("yellow,darkblue"))),
                count: 0,
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_check_box_painter() {
    #[derive(SharedData)]
    struct Data {
        changes: Arc<Mutex<Vec<bool>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        sound: Toggle<CheckBoxPainter>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            let r = self.sound.process(*ev);
            if r.changed() {
                ctx.data().changes.lock().unwrap().push(r.checked());
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.sound.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: [ ] unchecked (aqua on black), text white on black')
        Screen.Assert(0x515974128C68FB04)
        Mouse.Move(3,2)
        Screen.Paint('2. Hovered: [ ] black on aqua, text yellow')
        Screen.Assert(0x78CD42230CE8C95B)
        Mouse.Press(3,2,left)
        Screen.Paint('3. Pressed: [ ] black on white')
        Screen.Assert(0xE8088CB0F14A8ECF)
        Mouse.Release(3,2,left)
        Screen.Paint('4. Released inside -> [X] checked, still hovered')
        Screen.Assert(0x85161F245BDD65A3)
        Mouse.Move(30,7)
        Screen.Paint('5. Mouse left the checkbox -> [X] checked, normal')
        Screen.Assert(0x106074585AC0D7DC)
        Mouse.Click(10,2,left)
        Screen.Paint('6. Click on the text -> [ ] unchecked, hovered')
        Screen.Assert(0x78CD42230CE8C95B)
        Mouse.Drag(3,2,30,7)
        Screen.Paint('7. Pressed inside, released outside -> still unchecked')
        Screen.Assert(0x515974128C68FB04)
        Mouse.Press(30,7,left)
        Mouse.Release(3,2,left)
        Screen.Paint('8. Pressed outside, released inside -> still unchecked, hovered')
        Screen.Assert(0x78CD42230CE8C95B)
    ";
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("yellow,black"))
        .with_inactive(charattr!("gray,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_pressed(charattr!("black,white"))
        .with_inactive(charattr!("gray,black"));
    let changes = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { changes: changes.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                sound: Toggle::new(
                    Rect::with_size(2, 2, 20, 1),
                    CheckBoxPainter::new("Sound", text_attr, mark_attr),
                    false,
                ),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(changes.lock().unwrap().as_slice(), [true, false]);
}

#[test]
fn check_radio_box_painter() {
    #[derive(SharedData)]
    struct Data {
        selections: Arc<Mutex<Vec<usize>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        levels: [Radio<RadioBoxPainter>; 3],
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            let mut selected = None;
            for (index, radio) in self.levels.iter_mut().enumerate() {
                if radio.process(*ev).selected() {
                    selected = Some(index);
                }
            }
            if let Some(index) = selected {
                for (other, radio) in self.levels.iter_mut().enumerate() {
                    if other != index {
                        radio.set_selected(false);
                    }
                }
                ctx.data().selections.lock().unwrap().push(index);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            for radio in &self.levels {
                radio.paint(surface);
            }
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: Normal selected')
        Screen.Assert(0x869DE9E160776940)
        Mouse.Move(3,2)
        Screen.Paint('2. Easy hovered: ( ) black on aqua, text yellow')
        Screen.Assert(0x50DAB3A651816723)
        Mouse.Press(3,2,left)
        Screen.Paint('3. Easy pressed: ( ) black on white')
        Screen.Assert(0x1EE478A3BEAC388F)
        Mouse.Release(3,2,left)
        Screen.Paint('4. Released on Easy -> Easy selected, Normal cleared')
        Screen.Assert(0x1D3607CA46CCCC5B)
        Mouse.Click(3,2,left)
        Screen.Paint('5. Easy clicked again -> stays selected')
        Screen.Assert(0x1D3607CA46CCCC5B)
        Mouse.Click(10,4,left)
        Screen.Paint('6. Click on the Hard text -> Hard selected, Easy cleared')
        Screen.Assert(0x37DDAB492D399FFB)
        Mouse.Drag(3,3,30,7)
        Screen.Paint('7. Pressed on Normal, released outside -> Hard still selected')
        Screen.Assert(0x50BE87E5200F1A40)
        Mouse.Press(30,7,left)
        Mouse.Release(3,3,left)
        Screen.Paint('8. Pressed outside, released on Normal -> Hard still selected, Normal hovered')
        Screen.Assert(0x15A337F4BA8C6887)
    ";
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("yellow,black"))
        .with_inactive(charattr!("gray,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_pressed(charattr!("black,white"))
        .with_inactive(charattr!("gray,black"));
    let selections = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data {
        selections: selections.clone(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .clear_char(Some(char!("' ',white,black")))
    .scene(
        Screens::Main,
        Main {
            levels: [
                Radio::new(Rect::with_size(2, 2, 20, 1), RadioBoxPainter::new("Easy", text_attr, mark_attr), false),
                Radio::new(Rect::with_size(2, 3, 20, 1), RadioBoxPainter::new("Normal", text_attr, mark_attr), true),
                Radio::new(Rect::with_size(2, 4, 20, 1), RadioBoxPainter::new("Hard", text_attr, mark_attr), false),
            ],
        },
    )
    .start_scene(Screens::Main)
    .run()
    .unwrap();
    assert_eq!(selections.lock().unwrap().as_slice(), [0, 2]);
}
