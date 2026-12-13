use std::sync::{Arc, Mutex};

use crate::immediate::painters::{
    CheckBoxPainter, FrameButtonPainter, OnOffPainter, RadioBoxPainter, TextButtonPainter, TextEditPainter, TextPainter,
};
use crate::immediate::{Button, Display, Edit, Painter, Radio, State, StateAttr, Toggle};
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

#[test]
fn check_disabled_widgets() {
    #[derive(SharedData)]
    struct Data {
        clicks: Arc<Mutex<u32>>,
        changes: Arc<Mutex<Vec<bool>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        play: Button<TextButtonPainter>,
        sound: Toggle<CheckBoxPainter>,
        count: u32,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.play.process(*ev).clicked() {
                self.count += 1;
                *ctx.data().clicks.lock().unwrap() = self.count;
                let text = format!("Play ({})", self.count);
                self.play.set_text(&text);
            }
            let r = self.sound.process(*ev);
            if r.changed() {
                ctx.data().changes.lock().unwrap().push(r.checked());
            }
        }
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, _: char) {
            if key.value() == key!("D") {
                let enabled = self.play.is_enabled();
                self.play.set_enabled(!enabled);
                self.sound.set_enabled(!enabled);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.play.paint(surface);
            self.sound.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: Play and Sound enabled')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Move(5,2)
        Screen.Paint('2. Play hovered')
        Screen.Assert(0x60894EC3167C3F54)
        Keyboard.Press(D)
        Screen.Paint('3. Both disabled -> inactive colors')
        Screen.Assert(0x11E4989FFDAFF4E4)
        Mouse.Move(6,2)
        Screen.Paint('4. Mouse over disabled Play -> no hover')
        Screen.Assert(0x11E4989FFDAFF4E4)
        Mouse.Click(6,2,left)
        Screen.Paint('5. Click on disabled Play -> no click')
        Screen.Assert(0x11E4989FFDAFF4E4)
        Mouse.Click(4,4,left)
        Screen.Paint('6. Click on disabled Sound -> stays unchecked')
        Screen.Assert(0x11E4989FFDAFF4E4)
        Keyboard.Press(D)
        Screen.Paint('7. Both enabled again -> normal colors, no hover left over')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Press(6,2,left)
        Screen.Paint('8. Play pressed')
        Screen.Assert(0x190CE2B4FBB09938)
        Keyboard.Press(D)
        Keyboard.Press(D)
        Screen.Paint('9. Disabled and enabled while pressed -> normal, press dropped')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Release(6,2,left)
        Screen.Paint('10. Release on Play -> no click (press was dropped), hovered')
        Screen.Assert(0x60894EC3167C3F54)
        Mouse.Click(6,2,left)
        Screen.Paint('11. Click on Play -> Play (1)')
        Screen.Assert(0xF182241DEAFACAA8)
        Mouse.Click(4,4,left)
        Screen.Paint('12. Click on Sound -> checked')
        Screen.Assert(0xEF98534CF2BE548F)
    ";
    let button_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("yellow,black"))
        .with_inactive(charattr!("gray,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_pressed(charattr!("black,white"))
        .with_inactive(charattr!("gray,black"));
    let clicks = Arc::new(Mutex::new(0));
    let changes = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data {
        clicks: clicks.clone(),
        changes: changes.clone(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .clear_char(Some(char!("' ',white,black")))
    .scene(
        Screens::Main,
        Main {
            play: Button::new(Rect::with_size(2, 2, 12, 1), TextButtonPainter::new("Play", button_attr)),
            sound: Toggle::new(Rect::with_size(2, 4, 20, 1), CheckBoxPainter::new("Sound", text_attr, mark_attr), false),
            count: 0,
        },
    )
    .start_scene(Screens::Main)
    .run()
    .unwrap();
    assert_eq!(*clicks.lock().unwrap(), 1);
    assert_eq!(changes.lock().unwrap().as_slice(), [true]);
}

#[test]
fn check_hidden_widgets() {
    #[derive(SharedData)]
    struct Data {
        clicks: Arc<Mutex<u32>>,
        changes: Arc<Mutex<Vec<bool>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        play: Button<TextButtonPainter>,
        sound: Toggle<CheckBoxPainter>,
        count: u32,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.play.process(*ev).clicked() {
                self.count += 1;
                *ctx.data().clicks.lock().unwrap() = self.count;
                let text = format!("Play ({})", self.count);
                self.play.set_text(&text);
            }
            let r = self.sound.process(*ev);
            if r.changed() {
                ctx.data().changes.lock().unwrap().push(r.checked());
            }
        }
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, _: char) {
            if key.value() == key!("H") {
                let visible = self.play.is_visible();
                self.play.set_visible(!visible);
                self.sound.set_visible(!visible);
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.play.paint(surface);
            self.sound.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: Play and Sound visible')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Move(5,2)
        Screen.Paint('2. Play hovered')
        Screen.Assert(0x60894EC3167C3F54)
        Keyboard.Press(H)
        Screen.Paint('3. Both hidden -> nothing painted')
        Screen.Assert(0xCAFF123DF0C7DA25)
        Mouse.Click(6,2,left)
        Screen.Paint('4. Click where Play was -> no click')
        Screen.Assert(0xCAFF123DF0C7DA25)
        Mouse.Click(4,4,left)
        Screen.Paint('5. Click where Sound was -> stays unchecked')
        Screen.Assert(0xCAFF123DF0C7DA25)
        Keyboard.Press(H)
        Screen.Paint('6. Both visible again -> normal colors, no hover left over')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Press(6,2,left)
        Screen.Paint('7. Play pressed')
        Screen.Assert(0x190CE2B4FBB09938)
        Keyboard.Press(H)
        Keyboard.Press(H)
        Screen.Paint('8. Hidden and shown while pressed -> normal, press dropped')
        Screen.Assert(0xA7D318BBCB0EF9EC)
        Mouse.Release(6,2,left)
        Screen.Paint('9. Release on Play -> no click (press was dropped), hovered')
        Screen.Assert(0x60894EC3167C3F54)
        Mouse.Click(6,2,left)
        Screen.Paint('10. Click on Play -> Play (1)')
        Screen.Assert(0xF182241DEAFACAA8)
    ";
    let button_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("yellow,black"))
        .with_inactive(charattr!("gray,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_pressed(charattr!("black,white"))
        .with_inactive(charattr!("gray,black"));
    let clicks = Arc::new(Mutex::new(0));
    let changes = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data {
        clicks: clicks.clone(),
        changes: changes.clone(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .clear_char(Some(char!("' ',white,black")))
    .scene(
        Screens::Main,
        Main {
            play: Button::new(Rect::with_size(2, 2, 12, 1), TextButtonPainter::new("Play", button_attr)),
            sound: Toggle::new(Rect::with_size(2, 4, 20, 1), CheckBoxPainter::new("Sound", text_attr, mark_attr), false),
            count: 0,
        },
    )
    .start_scene(Screens::Main)
    .run()
    .unwrap();
    assert_eq!(*clicks.lock().unwrap(), 1);
    assert_eq!(changes.lock().unwrap().as_slice(), [] as [bool; 0]);
}

fn mouse_data(x: i32, y: i32) -> crate::input::MouseEventData {
    crate::input::MouseEventData {
        x,
        y,
        button: crate::input::MouseButton::Left,
        modifier: crate::input::KeyModifier::None,
    }
}
fn over(x: i32, y: i32) -> MouseEvent {
    MouseEvent::Over(Point::new(x, y))
}
fn pressed(x: i32, y: i32) -> MouseEvent {
    MouseEvent::Pressed(mouse_data(x, y))
}
fn released(x: i32, y: i32) -> MouseEvent {
    MouseEvent::Released(mouse_data(x, y))
}
fn drag(x: i32, y: i32) -> MouseEvent {
    MouseEvent::Drag(mouse_data(x, y))
}

#[test]
fn check_button_should_repaint_and_hovered() {
    // Button occupies columns 5..=14 on row 2. Each step: (name, event, clicked, hovered, should_repaint).
    let mut b = Button::new(Rect::with_size(5, 2, 10, 1), TextButtonPainter::new("Play", StateAttr::new(charattr!("white,blue"))));
    let steps = [
        ("enter the button", over(6, 2), false, true, true),
        ("move inside the button", over(7, 2), false, true, false),
        ("leave the button", over(30, 7), false, false, true),
        ("move outside", over(31, 7), false, false, false),
        ("press inside", pressed(6, 2), false, true, true),
        ("drag outside while pressed", drag(30, 7), false, false, true),
        ("drag back inside", drag(6, 2), false, true, true),
        ("release inside -> click", released(6, 2), true, true, true),
        ("press outside -> loses hover", pressed(30, 7), false, false, true),
        ("release outside", released(30, 7), false, false, false),
        ("enter again", over(6, 2), false, true, true),
        ("pointer leaves (e.g. a dialog opens on top)", MouseEvent::Leave, false, false, true),
        ("leave again -> nothing to repaint", MouseEvent::Leave, false, false, false),
        ("press inside", pressed(6, 2), false, true, true),
        ("pointer leaves while pressed -> press is dropped", MouseEvent::Leave, false, false, true),
        ("release inside -> no click", released(6, 2), false, true, true),
        ("move outside", over(30, 7), false, false, true),
    ];
    for (step, ev, clicked, hovered, repaint) in steps {
        let r = b.process(ev);
        assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (clicked, hovered, repaint), "button: {step}");
    }
    let r = b.process(Key::new(KeyCode::Enter, KeyModifier::None));
    assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (false, false, false), "button: key press is ignored");

    // Disabled: input is ignored and reports nothing; enabling again starts without hover.
    b.process(over(6, 2));
    b.set_enabled(false);
    let r = b.process(over(7, 2));
    assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (false, false, false), "button: disabled ignores the mouse");
    b.set_enabled(true);
    let r = b.process(over(7, 2));
    assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (false, true, true), "button: enabled again -> hover comes back");

    // Hidden: same as disabled.
    b.set_visible(false);
    let r = b.process(pressed(7, 2));
    assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (false, false, false), "button: hidden ignores the mouse");
    b.set_visible(true);
    let r = b.process(over(7, 2));
    assert_eq!((r.clicked(), r.hovered(), r.should_repaint()), (false, true, true), "button: visible again -> hover comes back");
}

#[test]
fn check_toggle_should_repaint_and_hovered() {
    // Toggle occupies columns 5..=14 on row 4. Each step: (name, event, changed, checked, hovered, should_repaint).
    let attr = StateAttr::new(charattr!("white,black"));
    let mut t = Toggle::new(Rect::with_size(5, 4, 10, 1), CheckBoxPainter::new("Sound", attr, attr), false);
    let steps = [
        ("enter the toggle", over(6, 4), false, false, true, true),
        ("press inside", pressed(6, 4), false, false, true, true),
        ("release inside -> checked", released(6, 4), true, true, true, true),
        ("move inside the toggle", over(7, 4), false, true, true, false),
        ("press inside again", pressed(7, 4), false, true, true, true),
        ("release inside -> unchecked", released(7, 4), true, false, true, true),
        ("leave the toggle", over(30, 7), false, false, false, true),
        ("move outside", over(31, 7), false, false, false, false),
        ("enter again", over(6, 4), false, false, true, true),
        ("pointer leaves", MouseEvent::Leave, false, false, false, true),
    ];
    for (step, ev, changed, checked, hovered, repaint) in steps {
        let r = t.process(ev);
        assert_eq!(
            (r.changed(), r.checked(), r.hovered(), r.should_repaint()),
            (changed, checked, hovered, repaint),
            "toggle: {step}"
        );
    }
}

#[test]
fn check_radio_should_repaint_and_hovered() {
    // Radio occupies columns 5..=14 on row 6. Each step: (name, event, selected, hovered, should_repaint).
    let attr = StateAttr::new(charattr!("white,black"));
    let mut rd = Radio::new(Rect::with_size(5, 6, 10, 1), RadioBoxPainter::new("Easy", attr, attr), false);
    let steps = [
        ("enter the radio", over(6, 6), false, true, true),
        ("press inside", pressed(6, 6), false, true, true),
        ("release inside -> selected", released(6, 6), true, true, true),
        ("move inside the radio", over(7, 6), false, true, false),
        ("press on the selected radio", pressed(7, 6), false, true, true),
        ("release on the selected radio -> stays selected", released(7, 6), false, true, true),
        ("leave the radio", over(30, 7), false, false, true),
        ("enter again", over(6, 6), false, true, true),
        ("pointer leaves", MouseEvent::Leave, false, false, true),
    ];
    for (step, ev, selected, hovered, repaint) in steps {
        let r = rd.process(ev);
        assert_eq!((r.selected(), r.hovered(), r.should_repaint()), (selected, hovered, repaint), "radio: {step}");
    }
    assert!(rd.is_selected(), "radio: still selected at the end");
}

fn type_char(edit: &mut Edit<TextPainter>, ch: char) -> bool {
    edit.process((Key::from(ch), ch)).changed()
}
fn press_key(edit: &mut Edit<TextPainter>, code: KeyCode) -> KeyResult {
    let r = edit.process(Key::new(code, KeyModifier::None));
    KeyResult {
        changed: r.changed(),
        submitted: r.submitted(),
        repaint: r.should_repaint(),
    }
}
#[derive(Debug, PartialEq)]
struct KeyResult {
    changed: bool,
    submitted: bool,
    repaint: bool,
}
fn new_edit(text: &str) -> Edit<TextPainter> {
    Edit::new(Rect::with_size(5, 2, 20, 1), TextPainter::new("", charattr!("white,black")), text)
}

#[test]
fn check_edit_typing() {
    let mut e = new_edit("");
    assert!(!type_char(&mut e, 'a'), "not focused: typing is ignored");
    assert_eq!(e.text(), "");

    e.set_focused(true);
    for ch in "Ab 1".chars() {
        assert!(type_char(&mut e, ch), "typing {ch:?}");
    }
    assert_eq!(e.text(), "Ab 1");

    assert_eq!(
        press_key(&mut e, KeyCode::Backspace),
        KeyResult { changed: true, submitted: false, repaint: true },
        "backspace removes the last character"
    );
    assert_eq!(e.text(), "Ab ");

    assert_eq!(
        press_key(&mut e, KeyCode::Enter),
        KeyResult { changed: false, submitted: true, repaint: false },
        "enter submits and keeps the text"
    );
    assert_eq!(e.text(), "Ab ");

    // Multi-byte characters are removed whole.
    assert!(type_char(&mut e, 'ă'));
    assert_eq!(e.text(), "Ab ă");
    press_key(&mut e, KeyCode::Backspace);
    assert_eq!(e.text(), "Ab ");

    // Ctrl and Alt combinations and control characters are ignored.
    let r = e.process((Key::new(KeyCode::A, KeyModifier::Ctrl), 'a'));
    assert!(!r.changed(), "ctrl+a is ignored");
    assert!(!type_char(&mut e, '\t'), "tab character is ignored");
    assert_eq!(e.text(), "Ab ");

    // Backspace on an empty text changes nothing.
    e.clear();
    assert_eq!(
        press_key(&mut e, KeyCode::Backspace),
        KeyResult { changed: false, submitted: false, repaint: false },
        "backspace on empty text"
    );

    // Losing focus stops typing again.
    e.set_focused(false);
    assert!(!type_char(&mut e, 'x'), "focus removed: typing is ignored");
    assert_eq!(e.text(), "");
}

#[test]
fn check_edit_focus_requested() {
    let mut e = new_edit("");
    e.process(over(6, 2));
    e.process(pressed(6, 2));
    assert!(e.process(released(6, 2)).focus_requested(), "click on a field without focus");

    e.set_focused(true);
    e.process(pressed(6, 2));
    assert!(!e.process(released(6, 2)).focus_requested(), "click on a field that has focus");

    e.set_focused(false);
    e.process(pressed(30, 7));
    assert!(!e.process(released(30, 7)).focus_requested(), "click outside the field");

    e.set_enabled(false);
    e.process(pressed(6, 2));
    assert!(!e.process(released(6, 2)).focus_requested(), "click on a disabled field");
}

#[test]
fn check_edit_filter_and_max_len() {
    let mut e = new_edit("").with_filter(|c| c.is_ascii_digit()).with_max_len(3);
    e.set_focused(true);
    assert!(type_char(&mut e, '1'));
    assert!(type_char(&mut e, '2'));
    assert!(!type_char(&mut e, 'a'), "letter refused by the filter");
    assert!(type_char(&mut e, '3'));
    assert!(!type_char(&mut e, '4'), "refused: already 3 characters");
    assert_eq!(e.text(), "123");

    press_key(&mut e, KeyCode::Backspace);
    assert!(type_char(&mut e, '9'), "room again after backspace");
    assert_eq!(e.text(), "129");

    // Text set by the program is cut to the maximum length (counted in characters), but not filtered.
    e.set_text("ăbcdef");
    assert_eq!(e.text(), "ăbc");
    let e = new_edit("abcdef").with_max_len(2);
    assert_eq!(e.text(), "ab", "initial text is cut too");
}

#[test]
fn check_edit_disabled_and_hidden() {
    let mut e = new_edit("ab");
    e.set_focused(true);
    e.set_enabled(false);
    assert!(!type_char(&mut e, 'c'), "disabled: typing is ignored");
    assert!(!press_key(&mut e, KeyCode::Backspace).changed, "disabled: backspace is ignored");
    e.set_enabled(true);
    e.set_visible(false);
    assert!(!type_char(&mut e, 'c'), "hidden: typing is ignored");
    assert!(!press_key(&mut e, KeyCode::Enter).submitted, "hidden: enter is ignored");
    e.set_visible(true);
    assert!(type_char(&mut e, 'c'), "visible and enabled again");
    assert_eq!(e.text(), "abc");
}

#[test]
fn check_edit_in_scene() {
    #[derive(SharedData)]
    struct Data {
        log: Arc<Mutex<Vec<String>>>,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        name: Edit<TextPainter>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.name.process(*ev).focus_requested() {
                self.name.set_focused(true);
                ctx.data().log.lock().unwrap().push("focused".to_string());
            }
        }
        fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, key: Key, ch: char) {
            let r = self.name.process((key, ch));
            let mut log = ctx.data().log.lock().unwrap();
            if r.changed() {
                log.push(format!("changed: {}", self.name.text()));
            }
            if r.submitted() {
                log.push(format!("submitted: {}", self.name.text()));
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.name.paint(surface);
        }
    }

    // Typing before the field is focused does nothing; a click on the field (columns 5..=24, row 2) focuses it.
    // A second click on the focused field does not request focus again ('!' is refused by the filter).
    let script = "
        { screen.visible = false }
        Keyboard.TypeText('x')
        Mouse.Click(8,2,left)
        Mouse.Click(9,2,left)
        Keyboard.TypeText('Ab1')
        Keyboard.Press(Backspace)
        Keyboard.TypeText('2!')
        Keyboard.Press(Enter)
    ";
    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data { log: log.clone() })
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .scene(
            Screens::Main,
            Main {
                name: new_edit("").with_filter(|c| c.is_alphanumeric()).with_max_len(8),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
    assert_eq!(
        log.lock().unwrap().as_slice(),
        [
            "focused",
            "changed: A",
            "changed: Ab",
            "changed: Ab1",
            "changed: Ab",
            "changed: Ab2",
            "submitted: Ab2"
        ]
    );
}

#[test]
fn check_state_text() {
    // Draws the text it receives through State, or "<none>" when there is no text.
    struct ShowText;
    impl Painter for ShowText {
        fn paint(&self, surface: &mut Surface, _size: Size, state: State) {
            surface.write_string(0, 0, state.text().unwrap_or("<none>"), charattr!("white,black"), false);
        }
    }
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        name: Edit<ShowText>,
        play: Button<ShowText>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, ch: char) {
            self.name.process((key, ch));
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.name.paint(surface);
            self.play.paint(surface);
        }
    }

    // Edit on row 2 (columns 2..=21) shows its text; Button on row 4 gets no text.
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Edit text is empty, Button shows <none>')
        Screen.Assert(0x5B27F61E1457898D)
        Keyboard.TypeText('Hi')
        Screen.Paint('2. Edit shows Hi')
        Screen.Assert(0x4795A7327D764A2C)
        Keyboard.Press(Backspace)
        Screen.Paint('3. Edit shows H')
        Screen.Assert(0xBB671D814980AA65)
    ";
    let mut name = Edit::new(Rect::with_size(2, 2, 20, 1), ShowText, "");
    name.set_focused(true);
    App::scene_app(Data)
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                name,
                play: Button::new(Rect::with_size(2, 4, 20, 1), ShowText),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_text_edit_painter() {
    #[derive(SharedData)]
    struct Data;
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        name: Edit<TextEditPainter>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, _: &mut Context<Data, Screens>, ev: &MouseEvent) {
            if self.name.process(*ev).focus_requested() {
                self.name.set_focused(true);
            }
        }
        fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, ch: char) {
            match key.value() {
                key!("Escape") => self.name.set_focused(false),
                key!("F2") => {
                    let enabled = self.name.is_enabled();
                    self.name.set_enabled(!enabled);
                }
                _ => {
                    self.name.process((key, ch));
                }
            }
        }
        fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
            self.name.paint(surface);
        }
    }

    // The field occupies columns 2..=13 on row 2 (12 wide): text from column 3, at most 10 characters
    // (9 while focused, to leave room for the cursor), column 13 stays empty.
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Empty, no focus -> no cursor')
        Screen.Assert(0x6D234FF04AF7D385)
        Cursor.Assert(hidden)
        Mouse.Click(6,2,left)
        Screen.Paint('2. Clicked -> focused, cursor right after the left space (hovered)')
        Screen.Assert(0x503DED439DEFDCED)
        Cursor.Assert(3,2)
        Keyboard.TypeText('Hello')
        Screen.Paint('3. Hello, cursor after it')
        Screen.Assert(0x85558CE480AE1BFF)
        Cursor.Assert(8,2)
        Keyboard.TypeText('World!!')
        Screen.Paint('4. HelloWorld!! (12 chars) -> shows the last 9: loWorld!!, cursor at the end')
        Screen.Assert(0x20D1FF85A65E57CC)
        Cursor.Assert(12,2)
        Keyboard.Press(Escape)
        Screen.Paint('5. Focus removed -> shows the last 10: lloWorld!!, no cursor')
        Screen.Assert(0xE8A76DC1EACE528C)
        Cursor.Assert(hidden)
        Mouse.Click(6,2,left)
        Keyboard.Press(Backspace)
        Keyboard.Press(Backspace)
        Keyboard.Press(Backspace)
        Screen.Paint('6. Focused again, 3 backspaces -> HelloWorl (9 chars) fits, cursor at the end')
        Screen.Assert(0x254EE91706760409)
        Cursor.Assert(12,2)
        Mouse.Move(30,7)
        Keyboard.Press(F2)
        Screen.Paint('7. Disabled while focused -> inactive colors, no cursor')
        Screen.Assert(0xA3B8E3D9FF395DE1)
        Cursor.Assert(hidden)
    ";
    let attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("yellow,blue"))
        .with_inactive(charattr!("gray,black"));
    App::scene_app(Data)
        .size(Size::new(40, 10))
        .debug_script(script)
        .auto_close(false)
        .clear_char(Some(char!("' ',white,black")))
        .scene(
            Screens::Main,
            Main {
                name: Edit::new(Rect::with_size(2, 2, 12, 1), TextEditPainter::new(attr), ""),
            },
        )
        .start_scene(Screens::Main)
        .run()
        .unwrap();
}

#[test]
fn check_input_app() {
    struct Panel {
        play: Button<TextButtonPainter>,
        sound: Toggle<CheckBoxPainter>,
        name: Edit<TextEditPainter>,
        status: Display<TextPainter>,
        clicks: u32,
        log: Arc<Mutex<Vec<String>>>,
    }
    impl Panel {
        fn result(&self, event: String, repaint: bool) -> EventProcessStatus {
            let status = if repaint { "Processed" } else { "Ignored" };
            self.log.lock().unwrap().push(format!("{event} -> {status}"));
            if repaint {
                EventProcessStatus::Processed
            } else {
                EventProcessStatus::Ignored
            }
        }
    }
    impl InputApp for Panel {
        fn on_mouse_event(&mut self, ev: &MouseEvent) -> EventProcessStatus {
            let mut repaint = false;
            let r = self.play.process(*ev);
            repaint |= r.should_repaint();
            if r.clicked() {
                self.clicks += 1;
                let text = format!("Play ({})", self.clicks);
                self.play.set_text(&text);
                self.status.set_text("Status: Play clicked");
                repaint = true;
            }
            let r = self.sound.process(*ev);
            repaint |= r.should_repaint();
            if r.changed() {
                self.status.set_text(if r.checked() { "Status: sound on" } else { "Status: sound off" });
            }
            repaint |= self.name.process(*ev).should_repaint();
            let event = match ev {
                MouseEvent::Over(p) => format!("over {},{}", p.x, p.y),
                MouseEvent::Pressed(d) => format!("press {},{}", d.x, d.y),
                MouseEvent::Released(d) => format!("release {},{}", d.x, d.y),
                other => format!("{other:?}"),
            };
            self.result(event, repaint)
        }
        fn on_key_event(&mut self, key: Key, ch: char) -> EventProcessStatus {
            let repaint = self.name.process((key, ch)).should_repaint();
            self.result(format!("key {:?}", key.code), repaint)
        }
        fn on_paint(&self, surface: &mut Surface) {
            surface.clear(char!("' ',white,black"));
            self.play.paint(surface);
            self.sound.paint(surface);
            self.name.paint(surface);
            self.status.paint(surface);
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial: Play, Sound unchecked, empty focused Name')
        Screen.Assert(0xC8D282C341D5D69)
        Cursor.Assert(3,5)
        Mouse.Move(5,1)
        Screen.Paint('2. Mouse enters Play -> hover colors')
        Screen.Assert(0xE0453F6ECBE77B11)
        Mouse.Move(9,1)
        Screen.Paint('3. Mouse moves inside Play -> same screen')
        Screen.Assert(0xE0453F6ECBE77B11)
        Mouse.Click(9,1,left)
        Screen.Paint('4. Play clicked -> Play (1), status updated')
        Screen.Assert(0xC4F50C09DEF472ED)
        Mouse.Click(3,3,left)
        Screen.Paint('5. Sound clicked -> checked, status sound on, Play no longer hovered')
        Screen.Assert(0xDAA488DD674A1003)
        Keyboard.TypeText('Ana')
        Screen.Paint('6. Typed Ana in Name, cursor after it')
        Screen.Assert(0x492FC43FD6CE87A5)
        Cursor.Assert(6,5)
        Keyboard.Press(F1)
        Screen.Paint('7. F1 is ignored by every widget -> same screen')
        Screen.Assert(0x492FC43FD6CE87A5)
    ";
    let button_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let text_attr = StateAttr::new(charattr!("white,black")).with_hovered(charattr!("yellow,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black")).with_hovered(charattr!("black,aqua"));
    let edit_attr = StateAttr::new(charattr!("white,darkblue")).with_hovered(charattr!("yellow,darkblue"));
    let mut name = Edit::new(Rect::with_size(2, 5, 20, 1), TextEditPainter::new(edit_attr), "");
    name.set_focused(true);
    let log = Arc::new(Mutex::new(Vec::new()));
    App::input_app(Panel {
        play: Button::new(Rect::with_size(2, 1, 12, 1), TextButtonPainter::new("Play", button_attr)),
        sound: Toggle::new(Rect::with_size(2, 3, 20, 1), CheckBoxPainter::new("Sound", text_attr, mark_attr), false),
        name,
        status: Display::new(Rect::with_size(2, 7, 30, 1), TextPainter::new("Status: ready", charattr!("gray,black"))),
        clicks: 0,
        log: log.clone(),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .run()
    .unwrap();
    // Processed exactly when a widget's look changes; Ignored otherwise.
    assert_eq!(
        log.lock().unwrap().as_slice(),
        [
            "Enter -> Ignored",
            "over 5,1 -> Processed",
            "over 9,1 -> Ignored",
            "press 9,1 -> Processed",
            "release 9,1 -> Processed",
            "over 3,3 -> Processed",
            "press 3,3 -> Processed",
            "release 3,3 -> Processed",
            "key A -> Processed",
            "key N -> Processed",
            "key A -> Processed",
            "key F1 -> Ignored",
        ]
    );
}

#[test]
fn check_frame_app() {
    // A FrameApp repaints every frame, so the widgets only have to react to input; time passes only
    // through Timer.Tick (at 10 fps, 10 ticks = 1 second).
    struct Stopwatch {
        time: Display<TextPainter>,
        start: Button<TextButtonPainter>,
        reset: Button<TextButtonPainter>,
        tenths: Toggle<CheckBoxPainter>,
        running: bool,
        elapsed: u64, // in ticks (tenths of a second)
        updates: Arc<Mutex<u64>>,
    }
    impl Stopwatch {
        fn refresh(&mut self) {
            let text = if self.tenths.is_checked() {
                format!("Time: {}.{} s", self.elapsed / 10, self.elapsed % 10)
            } else {
                format!("Time: {} s", self.elapsed / 10)
            };
            self.time.set_text(&text);
            self.start.set_text(if self.running { "Stop" } else { "Start" });
        }
    }
    impl FrameApp for Stopwatch {
        fn on_update(&mut self, _ticks: u64) {
            *self.updates.lock().unwrap() += 1;
            if self.running {
                self.elapsed += 1;
            }
            self.refresh();
        }
        fn on_mouse_event(&mut self, ev: &MouseEvent) {
            if self.start.process(*ev).clicked() {
                self.running = !self.running;
            }
            if self.reset.process(*ev).clicked() {
                self.elapsed = 0;
            }
            self.tenths.process(*ev);
            self.refresh();
        }
        fn on_paint(&self, surface: &mut Surface) {
            self.time.paint(surface);
            self.start.paint(surface);
            self.reset.paint(surface);
            self.tenths.paint(surface);
        }
    }

    // Time: row 1. Start: columns 2..=11 on row 3. Reset: columns 14..=23 on row 3. Tenths: row 5.
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Stopped at 0.0 s')
        Screen.Assert(0x507F3608A9026273)
        Timer.Tick(5)
        Screen.Paint('2. Stopped: 5 ticks change nothing')
        Screen.Assert(0x507F3608A9026273)
        Mouse.Move(6,3)
        Screen.Paint('3. Start hovered')
        Screen.Assert(0x9D42626FB85657F7)
        Mouse.Click(6,3,left)
        Timer.Tick(15)
        Screen.Paint('4. Running for 15 ticks: 1.5 s, button shows Stop')
        Screen.Assert(0x5E970E28936255C3)
        Mouse.Click(3,5,left)
        Timer.Tick(10)
        Screen.Paint('5. Tenths unchecked, 10 more ticks: 2 s')
        Screen.Assert(0x9285B1E86BB162B8)
        Mouse.Click(6,3,left)
        Timer.Tick(10)
        Screen.Paint('6. Stopped: still 2 s, button shows Start')
        Screen.Assert(0x7120AABD89D40F0B)
        Mouse.Click(18,3,left)
        Screen.Paint('7. Reset hovered and clicked: 0 s')
        Screen.Assert(0x1925027F0AA71F8D)
        Mouse.Click(3,5,left)
        Mouse.Move(30,8)
        Timer.Tick(1)
        Screen.Paint('8. Tenths checked again, nothing hovered: 0.0 s')
        Screen.Assert(0x507F3608A9026273)
    ";
    let button_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"));
    let text_attr = StateAttr::new(charattr!("white,black")).with_hovered(charattr!("yellow,black"));
    let mark_attr = StateAttr::new(charattr!("aqua,black")).with_hovered(charattr!("black,aqua"));
    let updates = Arc::new(Mutex::new(0));
    let mut app = Stopwatch {
        time: Display::new(Rect::with_size(2, 1, 20, 1), TextPainter::new("", charattr!("green,black"))),
        start: Button::new(Rect::with_size(2, 3, 10, 1), TextButtonPainter::new("", button_attr)),
        reset: Button::new(Rect::with_size(14, 3, 10, 1), TextButtonPainter::new("Reset", button_attr)),
        tenths: Toggle::new(Rect::with_size(2, 5, 20, 1), CheckBoxPainter::new("Show tenths", text_attr, mark_attr), true),
        running: false,
        elapsed: 0,
        updates: updates.clone(),
    };
    app.refresh();
    App::frame_app(app).fps(10).size(Size::new(40, 10)).debug_script(script).run().unwrap();
    // every tick reached on_update: 5 + 15 + 10 + 10 + 1
    assert_eq!(*updates.lock().unwrap(), 41);
}

#[test]
fn check_hover_cleared_when_a_dialog_opens() {
    // When a dialog opens over the app and the mouse moves onto it, the app receives MouseEvent::Leave.
    // The widget must stop being hovered, otherwise it is still drawn hovered after the dialog closes.
    struct Demo {
        play: Button<TextButtonPainter>,
    }
    impl FrameApp for Demo {
        fn on_mouse_event(&mut self, ev: &MouseEvent) {
            self.play.process(*ev);
        }
        fn on_key_event(&mut self, key: Key, _ch: char) {
            if key.value() == key!("F2") {
                dialogs::validate("Quit", "Do you want to quit?");
            }
        }
        fn on_paint(&self, surface: &mut Surface) {
            self.play.paint(surface);
        }
    }
    // Play: columns 1..=10 on row 0, outside the dialog.
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Nothing hovered')
        Screen.Assert(0x4DB43A8784CB47BD)
        Mouse.Move(5,0)
        Screen.Paint('2. Play hovered')
        Screen.Assert(0x8F00D745F7FD2D1D)
        Keyboard.Press(F2)
        Mouse.Move(20,5)
        Screen.Paint('3. Dialog open, mouse on it')
        Screen.Assert(0xF67EB37C34F2C5CA)
        Keyboard.Press(Escape)
        Screen.Paint('4. Dialog closed: Play no longer hovered')
        Screen.Assert(0x4DB43A8784CB47BD)
    ";
    let attr = StateAttr::new(charattr!("white,blue")).with_hovered(charattr!("black,yellow"));
    App::frame_app(Demo {
        play: Button::new(Rect::with_size(1, 0, 10, 1), TextButtonPainter::new("Play", attr)),
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .run()
    .unwrap();
}

#[test]
fn check_check_box_painter_text_and_attributes() {
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("white,red"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = CheckBoxPainter::new("Sound", text_attr, mark_attr);

    assert_eq!(painter.text(), "Sound");
    assert_eq!(painter.text_attr(), text_attr);
    assert_eq!(painter.mark_attr(), mark_attr);

    painter.set_text("Show tenths of a second");
    assert_eq!(painter.text(), "Show tenths of a second", "longer text replaces the old one");
    painter.set_text("On");
    assert_eq!(painter.text(), "On", "shorter text does not keep the previous characters");
    painter.set_text("");
    assert_eq!(painter.text(), "", "empty text clears the label");
    painter.set_text("Muzică");
    assert_eq!(painter.text(), "Muzică", "multi-byte characters are stored whole");

    let new_text_attr = StateAttr::new(charattr!("black,white")).with_inactive(charattr!("silver,black"));
    painter.set_text_attr(new_text_attr);
    assert_eq!(painter.text_attr(), new_text_attr);
    assert_eq!(painter.mark_attr(), mark_attr, "changing the text attribute leaves the mark attribute");
    assert_eq!(painter.text(), "Muzică", "changing attributes leaves the text");

    let new_mark_attr = StateAttr::new(charattr!("green,black")).with_pressed(charattr!("black,green"));
    painter.set_mark_attr(new_mark_attr);
    assert_eq!(painter.mark_attr(), new_mark_attr);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the mark attribute leaves the text attribute");
}

#[test]
fn check_on_off_painter_text_and_attributes() {
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("white,red"));
    let selected_attr = StateAttr::new(charattr!("black,green")).with_hovered(charattr!("white,green"));
    let unselected_attr = StateAttr::new(charattr!("silver,gray"))
        .with_hovered(charattr!("white,gray"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = OnOffPainter::new("Sound", text_attr, selected_attr, unselected_attr);

    assert_eq!(painter.text(), "Sound");
    assert_eq!(painter.text_attr(), text_attr);
    assert_eq!(painter.selected_attr(), selected_attr);
    assert_eq!(painter.unselected_attr(), unselected_attr);

    painter.set_text("Show tenths of a second");
    assert_eq!(painter.text(), "Show tenths of a second", "longer text replaces the old one");
    painter.set_text("On");
    assert_eq!(painter.text(), "On", "shorter text does not keep the previous characters");
    painter.set_text("");
    assert_eq!(painter.text(), "", "empty text clears the label");
    painter.set_text("Muzică");
    assert_eq!(painter.text(), "Muzică", "multi-byte characters are stored whole");

    let new_text_attr = StateAttr::new(charattr!("black,white")).with_inactive(charattr!("silver,black"));
    painter.set_text_attr(new_text_attr);
    assert_eq!(painter.text_attr(), new_text_attr);
    assert_eq!(painter.selected_attr(), selected_attr, "changing the text attribute leaves the selected attribute");
    assert_eq!(painter.unselected_attr(), unselected_attr, "changing the text attribute leaves the unselected attribute");
    assert_eq!(painter.text(), "Muzică", "changing attributes leaves the text");

    let new_selected_attr = StateAttr::new(charattr!("white,darkgreen")).with_pressed(charattr!("black,green"));
    painter.set_selected_attr(new_selected_attr);
    assert_eq!(painter.selected_attr(), new_selected_attr);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the selected attribute leaves the text attribute");
    assert_eq!(painter.unselected_attr(), unselected_attr, "changing the selected attribute leaves the unselected attribute");

    let new_unselected_attr = StateAttr::new(charattr!("black,red")).with_inactive(charattr!("gray,black"));
    painter.set_unselected_attr(new_unselected_attr);
    assert_eq!(painter.unselected_attr(), new_unselected_attr);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the unselected attribute leaves the text attribute");
    assert_eq!(painter.selected_attr(), new_selected_attr, "changing the unselected attribute leaves the selected attribute");
}

#[test]
fn check_frame_button_painter_text_and_attributes() {
    let text_attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"));
    let frame_attr = StateAttr::new(charattr!("aqua,blue"))
        .with_hovered(charattr!("red,yellow"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = FrameButtonPainter::new("Press me", text_attr, frame_attr, LineType::Single);

    assert_eq!(painter.text(), "Press me");
    assert_eq!(painter.text_attr(), text_attr);
    assert_eq!(painter.frame_attr(), frame_attr);
    assert_eq!(painter.frame_type(), LineType::Single);

    painter.set_text("Show tenths of a second");
    assert_eq!(painter.text(), "Show tenths of a second", "longer text replaces the old one");
    painter.set_text("On");
    assert_eq!(painter.text(), "On", "shorter text does not keep the previous characters");
    painter.set_text("");
    assert_eq!(painter.text(), "", "empty text clears the label");
    painter.set_text("Muzică");
    assert_eq!(painter.text(), "Muzică", "multi-byte characters are stored whole");

    let new_text_attr = StateAttr::new(charattr!("black,white")).with_inactive(charattr!("silver,black"));
    painter.set_text_attr(new_text_attr);
    assert_eq!(painter.text_attr(), new_text_attr);
    assert_eq!(painter.frame_attr(), frame_attr, "changing the text attribute leaves the frame attribute");
    assert_eq!(painter.frame_type(), LineType::Single, "changing the text attribute leaves the frame type");
    assert_eq!(painter.text(), "Muzică", "changing attributes leaves the text");

    let new_frame_attr = StateAttr::new(charattr!("yellow,red")).with_pressed(charattr!("white,red"));
    painter.set_frame_attr(new_frame_attr);
    assert_eq!(painter.frame_attr(), new_frame_attr);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the frame attribute leaves the text attribute");
    assert_eq!(painter.frame_type(), LineType::Single, "changing the frame attribute leaves the frame type");

    painter.set_frame_type(LineType::Double);
    assert_eq!(painter.frame_type(), LineType::Double);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the frame type leaves the text attribute");
    assert_eq!(painter.frame_attr(), new_frame_attr, "changing the frame type leaves the frame attribute");
    assert_eq!(painter.text(), "Muzică", "changing the frame type leaves the text");
}

#[test]
fn check_radio_box_painter_text_and_attributes() {
    let text_attr = StateAttr::new(charattr!("white,black"))
        .with_hovered(charattr!("yellow,black"))
        .with_pressed(charattr!("white,red"));
    let mark_attr = StateAttr::new(charattr!("aqua,black"))
        .with_hovered(charattr!("black,aqua"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = RadioBoxPainter::new("Easy", text_attr, mark_attr);

    assert_eq!(painter.text(), "Easy");
    assert_eq!(painter.text_attr(), text_attr);
    assert_eq!(painter.mark_attr(), mark_attr);

    painter.set_text("Show tenths of a second");
    assert_eq!(painter.text(), "Show tenths of a second", "longer text replaces the old one");
    painter.set_text("On");
    assert_eq!(painter.text(), "On", "shorter text does not keep the previous characters");
    painter.set_text("");
    assert_eq!(painter.text(), "", "empty text clears the label");
    painter.set_text("Muzică");
    assert_eq!(painter.text(), "Muzică", "multi-byte characters are stored whole");

    let new_text_attr = StateAttr::new(charattr!("black,white")).with_inactive(charattr!("silver,black"));
    painter.set_text_attr(new_text_attr);
    assert_eq!(painter.text_attr(), new_text_attr);
    assert_eq!(painter.mark_attr(), mark_attr, "changing the text attribute leaves the mark attribute");
    assert_eq!(painter.text(), "Muzică", "changing attributes leaves the text");

    let new_mark_attr = StateAttr::new(charattr!("green,black")).with_pressed(charattr!("black,green"));
    painter.set_mark_attr(new_mark_attr);
    assert_eq!(painter.mark_attr(), new_mark_attr);
    assert_eq!(painter.text_attr(), new_text_attr, "changing the mark attribute leaves the text attribute");
}

#[test]
fn check_text_button_painter_text_and_attribute() {
    let attr = StateAttr::new(charattr!("white,blue"))
        .with_hovered(charattr!("black,yellow"))
        .with_pressed(charattr!("white,red"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = TextButtonPainter::new("Press me", attr);

    assert_eq!(painter.text(), "Press me");
    assert_eq!(painter.attr(), attr);

    let new_attr = StateAttr::new(charattr!("black,white")).with_inactive(charattr!("silver,black"));
    painter.set_attr(new_attr);
    assert_eq!(painter.attr(), new_attr);
    assert_eq!(painter.text(), "Press me", "changing the attribute leaves the text");
}

#[test]
fn check_text_edit_painter_attribute() {
    let attr = StateAttr::new(charattr!("white,darkblue"))
        .with_hovered(charattr!("yellow,darkblue"))
        .with_inactive(charattr!("gray,black"));
    let mut painter = TextEditPainter::new(attr);

    assert_eq!(painter.attr(), attr);

    let new_attr = StateAttr::new(charattr!("black,white")).with_pressed(charattr!("white,red"));
    painter.set_attr(new_attr);
    assert_eq!(painter.attr(), new_attr);
}

#[test]
fn check_text_painter_text_and_attribute() {
    let attr = charattr!("green,black");
    let mut painter = TextPainter::new("0.0 s", attr);

    assert_eq!(painter.text(), "0.0 s");
    assert_eq!(painter.attr(), attr);

    let new_attr = charattr!("white,blue");
    painter.set_attr(new_attr);
    assert_eq!(painter.attr(), new_attr);
    assert_eq!(painter.text(), "0.0 s", "changing the attribute leaves the text");
}

#[test]
fn check_display_derefs_to_its_painter() {
    use std::ops::Deref;

    let attr = charattr!("green,black");
    let display = Display::new(Rect::with_size(2, 1, 20, 1), TextPainter::new("0.0 s", attr));
    let painter: &TextPainter = display.deref();

    assert_eq!(painter.text(), "0.0 s");
    assert_eq!(painter.attr(), attr);
    assert_eq!(display.text(), "0.0 s", "painter methods are reachable through the display");
    assert_eq!(display.attr(), attr);
}

// Mouse moves over a Button in a scene: the scene asks for a paint (Context::repaint) only when
// the button says so (should_repaint). Returns the log of mouse events and paints.
fn scene_hover_log(use_repaint: bool) -> Vec<String> {
    #[derive(SharedData)]
    struct Data {
        log: Arc<Mutex<Vec<String>>>,
        use_repaint: bool,
    }
    #[derive(SceneType, Copy, Clone)]
    enum Screens {
        Main,
    }
    struct Main {
        button: Button<TextButtonPainter>,
    }
    impl Scene<Data, Screens> for Main {
        fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
            let repaint = self.button.process(*ev).should_repaint();
            if let MouseEvent::Over(p) = ev {
                ctx.data().log.lock().unwrap().push(format!("over {},{}", p.x, p.y));
            }
            if repaint && ctx.data().use_repaint {
                ctx.repaint();
            }
        }
        fn on_paint(&self, ctx: &Context<Data, Screens>, surface: &mut Surface) {
            ctx.data().log.lock().unwrap().push("paint".to_string());
            self.button.paint(surface);
        }
    }
    // only mouse moves: in a scene, MouseEvent::Over does not paint by itself
    let script = "
        { screen.visible = false }
        Mouse.Move(30,7)
        Mouse.Move(10,3)
        Mouse.Move(12,3)
        Mouse.Move(30,7)
    ";
    let attr = StateAttr::new(charattr!("white,blue")).with_hovered(charattr!("black,yellow"));
    let log = Arc::new(Mutex::new(Vec::new()));
    App::scene_app(Data {
        log: log.clone(),
        use_repaint,
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .scene(
        Screens::Main,
        Main {
            button: Button::new(Rect::with_size(5, 2, 20, 3), TextButtonPainter::new("Play", attr)),
        },
    )
    .start_scene(Screens::Main)
    .run()
    .unwrap();
    let log = log.lock().unwrap();
    // drop the paints made before the first event (start-up)
    let first = log.iter().position(|e| e != "paint").unwrap();
    log[first..].to_vec()
}

#[test]
fn check_scene_hover_without_repaint() {
    // nothing calls Context::repaint: mouse moves never paint (the hover shows at the next frame).
    // The one paint comes from MouseEvent::Enter, sent when the pointer first reaches the app:
    // a scene paints after every mouse event except Over.
    assert_eq!(
        scene_hover_log(false),
        ["over 30,7", "paint", "over 10,3", "over 12,3", "over 30,7"]
    );
}

#[test]
fn check_scene_hover_with_repaint() {
    // Context::repaint when should_repaint() is true: one paint when the mouse enters the button,
    // none while it moves inside, one when it leaves (the first paint comes from MouseEvent::Enter)
    assert_eq!(
        scene_hover_log(true),
        ["over 30,7", "paint", "over 10,3", "paint", "over 12,3", "over 30,7", "paint"]
    );
}

// The same for a FrameApp, with keys as well: FrameAppRepaint::repaint is called only when a widget
// says so. No Timer.Tick, so no frame paints anything.
fn frame_app_input_log(use_repaint: bool) -> Vec<String> {
    struct Demo {
        name: Edit<TextEditPainter>,
        log: Arc<Mutex<Vec<String>>>,
        use_repaint: bool,
    }
    impl FrameApp for Demo {
        fn on_mouse_event(&mut self, ev: &MouseEvent) {
            let repaint = self.name.process(*ev).should_repaint();
            if let MouseEvent::Over(p) = ev {
                self.log.lock().unwrap().push(format!("over {},{}", p.x, p.y));
            }
            if repaint && self.use_repaint {
                self.repaint();
            }
        }
        fn on_key_event(&mut self, key: Key, ch: char) {
            let repaint = self.name.process((key, ch)).should_repaint();
            self.log.lock().unwrap().push(format!("key {ch}"));
            if repaint && self.use_repaint {
                self.repaint();
            }
        }
        fn on_paint(&self, surface: &mut Surface) {
            self.log.lock().unwrap().push(format!("paint '{}'", self.name.text()));
            self.name.paint(surface);
        }
    }
    // F1 is ignored by the Edit (no repaint); typed characters change it
    let script = "
        { screen.visible = false }
        Mouse.Move(30,7)
        Mouse.Move(5,1)
        Keyboard.TypeText('a')
        Keyboard.Press(F1)
        Keyboard.TypeText('b')
    ";
    let attr = StateAttr::new(charattr!("white,darkblue")).with_hovered(charattr!("yellow,darkblue"));
    let mut name = Edit::new(Rect::with_size(2, 1, 20, 1), TextEditPainter::new(attr), "");
    name.set_focused(true);
    let log = Arc::new(Mutex::new(Vec::new()));
    App::frame_app(Demo {
        name,
        log: log.clone(),
        use_repaint,
    })
    .size(Size::new(40, 10))
    .debug_script(script)
    .auto_close(false)
    .run()
    .unwrap();
    let log = log.lock().unwrap();
    let first = log.iter().position(|e| !e.starts_with("paint")).unwrap();
    log[first..].to_vec()
}

#[test]
fn check_frame_app_input_without_repaint() {
    // a FrameApp does not paint on input: without repaint() nothing is painted between frames
    assert_eq!(frame_app_input_log(false), ["over 30,7", "over 5,1", "key a", "key \0", "key b"]);
}

#[test]
fn check_frame_app_input_with_repaint() {
    // repaint() when should_repaint() is true: the hover and each typed character are painted at once,
    // F1 (ignored by the Edit) paints nothing
    assert_eq!(
        frame_app_input_log(true),
        ["over 30,7", "over 5,1", "paint ''", "key a", "paint 'a'", "key \0", "key b", "paint 'ab'"]
    );
}
