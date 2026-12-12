use std::sync::{Arc, Mutex};

use crate::imui::painters::TextButtonPainter;
use crate::imui::{Button, StateAttr};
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

    // Button occupies columns 5..=24 and rows 2..=4 (20x3), so (10,3) is inside and (30,7) is outside.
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
