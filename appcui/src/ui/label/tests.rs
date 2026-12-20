use crate::prelude::*;

#[test]
fn check_label_position() {
    let script = "
        { screen.visible = false }
        Screen.Paint('nine labels across al corners and center')   
        Screen.Assert(0xF7D704CAB062ED5C)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(Label::new("TopLeft", layout!("a:tl,w:7,h:1")));
        w.add(Label::new("Top", layout!("a:t,w:3,h:1")));
        w.add(Label::new("TopRight", layout!("a:tr,w:8,h:1")));
        w.add(Label::new("Right", layout!("a:r,w:5,h:1")));
        w.add(Label::new("BottomRight", layout!("a:br,w:11,h:1")));
        w.add(Label::new("Bottom", layout!("a:b,w:6,h:1")));
        w.add(Label::new("BottomLeft", layout!("a:bl,w:10,h:1")));
        w.add(Label::new("Left", layout!("a:l,w:4,h:1")));
        w.add(Label::new("Center", layout!("a:c,w:6,h:1")));
        w
    }).run().unwrap();
}
#[test]
fn check_label_multiline() {
    let script = "
        { screen.visible = false }
        Screen.Paint('a multi-line label')   
        Screen.Assert(0xD4FE75C904BD13F9)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(Label::new("This is a multi-line label", layout!("a:tl,w:10,h:3")));
        w
    }).run().unwrap();
}
#[test]
fn check_label_with_hotkey() {
    let script = "
        { screen.visible = false }
        Screen.Paint('label with a hot key')   
        Screen.Assert(0xEC4CCF3D77022900)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(Label::new("A &hot key label", layout!("a:tl,w:30,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_label_with_nacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('label with a macro')   
        Screen.Assert(0x9AC98702D1913E96)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        w.add(label!("Caption='A label build with label! moacro',a:tl,w:30,h:100%"));
        w.add(label!("my_label,x:0,y:1,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_label_caption() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xC4C7983EC13953E2)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let l = Label::new("Some &Text", layout!("a:tl,w:10,h:3"));
        assert_eq!(l.caption(), "Some Text");
        w.add(l);
        w
    }).run().unwrap();
}