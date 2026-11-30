use crate::prelude::*;

#[test]
fn check_on_paint() {
    let script = "
        { screen.visible = false }
        Screen.Paint('tests')   
        Screen.Assert(0x7309311AC45F730F)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:10");
        w.add(KeySelector::new(
            Key::new(KeyCode::F1, KeyModifier::Ctrl),
            layout!("x:1,y:1,w:35,h:1"),
            keyselector::Flags::None,
        ));
        w.add(KeySelector::new(
            Key::new(KeyCode::Insert, KeyModifier::Ctrl | KeyModifier::Alt),
            layout!("x:1,y:3,w:35,h:1"),
            keyselector::Flags::None,
        ));
        let mut ks = KeySelector::new(
            Key::new(KeyCode::Escape, KeyModifier::Ctrl | KeyModifier::Shift),
            layout!("x:1,y:5,w:35,h:1"),
            keyselector::Flags::AcceptEscape,
        );
        ks.set_enabled(false);
        w.add(ks);
        w
    }).run().unwrap();
}

#[test]
fn check_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('macro tests')   
        Screen.Assert(0x598A2D33EC5D8CF0)
    ";
    App::new().size(Size::new(60, 14)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:14");
        w.add(keyselector!("F1,x:1,y:1,w:35,h:1"));
        w.add(keyselector!("x:1,y:3,w:35,h:1,key:'Ctrl+Alt+Insert'"));
        w.add(keyselector!("Ctrl+Shift+Escape,x:1,y:5,w:35,h:1,enable:false,flags:AcceptEscape"));
        w.add(keyselector!("Ctrl+Alt+K,x:1,y:7,w:35,h:1,flags:AcceptTab+ReadOnly"));
        w.add(keyselector!("x:1,y:9,w:35,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_tab_key() {
    let script = "
        { screen.visible = false }
        Mouse.Click(20,2,left)
        Mouse.Move(0,0)
        Screen.Paint('initial state (focus on first)')   
        Screen.Assert(0x1C6AC89BA2743EFE)
        Keyboard.Press(Tab)
        // focus should be changed because the first keyselector is readonly
        Screen.Paint('Focus on second keyselector') 
        Screen.Assert(0x3111DF60C332BBAE)
        Keyboard.Press(F1)  
        Screen.Paint('Second key selector now has F1') 
        Screen.Assert(0x38469025C1B0B847)
        Keyboard.Press(Tab)
        Screen.Paint('Focus on 3rd keyselector') 
        Screen.Assert(0x8A84DADCB73BA9D7)
        Keyboard.Press(Space)
        Screen.Paint('3rd key selector now has Space') 
        Screen.Assert(0x82CD8C72C8299691)
        Keyboard.Press(Tab)
        // since 3rd keyselector accepts TAB - it should intercept it
        Screen.Paint('3rd key selector now has Tab') 
        Screen.Assert(0x1563BCFE7E234062)
        Mouse.Click(20,2,left)
        Mouse.Move(0,0)
        Screen.Paint('Back to first')  
        Screen.Assert(0x3F7B3D010FD1DF02)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:10");
        w.add(keyselector!("F1,x:1,y:1,w:35,h:1,flags:AcceptTab+ReadOnly"));
        w.add(keyselector!("x:1,y:3,w:35,h:1"));
        w.add(keyselector!("x:1,y:5,w:35,h:1,flags:AcceptTab"));
        w
    }).run().unwrap();
}

#[test]
fn check_enter_key() {
    let script = "
        { screen.visible = false }
        Mouse.Click(20,2,left)
        Mouse.Move(0,0)
        Screen.Paint('initial state (focus on first)')   
        Screen.Assert(0xD32B06D73947F7A0)
        Keyboard.Press(F5)
        Screen.Paint('Now the key is F5')   
        Screen.Assert(0x3FDB25EF5AE3C344)
        Keyboard.Press(Enter)
        Screen.Paint('Now the key is Enter')   
        Screen.Assert(0x9E7ABA2EFC88CBF)
        Keyboard.Press(Tab)
        Screen.Paint('Focus on the second keyselector')   
        Screen.Assert(0x18530A81C49D2DAF)
        Keyboard.Press(Enter)
        Screen.Paint('Nothing changes - Enter is not captured')   
        Screen.Assert(0x18530A81C49D2DAF)
        Keyboard.Press(Insert)
        Screen.Paint('Insert is the second keyselector')   
        Screen.Assert(0x5657C532B015EC26)
        Keyboard.Press(Tab)
        Screen.Paint('Focus on the 3rd keyselector')   
        Screen.Assert(0xE96A44D9FC272DB6)
        Keyboard.Press(Enter)
        Screen.Paint('Nothing changes - 3rd report is readonly')   
        Screen.Assert(0xE96A44D9FC272DB6)
        Keyboard.Press(F3)
        Screen.Paint('Nothing changes - 3rd report is readonly (2)')   
        Screen.Assert(0xE96A44D9FC272DB6)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:10");
        w.add(keyselector!("F1,x:1,y:1,w:35,h:1,flags:AcceptEnter"));
        w.add(keyselector!("x:1,y:3,w:35,h:1"));
        w.add(keyselector!("F2,x:1,y:5,w:35,h:1,flags:[AcceptEnter,ReadOnly]"));
        w
    }).run().unwrap();
}

#[test]
fn check_esc_key() {
    let script = "
        { screen.visible = false }
        Mouse.Click(20,2,left)
        Mouse.Move(0,0)
        Screen.Paint('initial state (focus on first)')   
        Screen.Assert(0xD32B06D73947F7A0)
        Keyboard.Press(F5)
        Screen.Paint('Now the key is F5')   
        Screen.Assert(0x3FDB25EF5AE3C344)
        Keyboard.Press(Escape)
        Screen.Paint('Now the key is Escape')   
        Screen.Assert(0x4A4FCD3F96196F36)
        Keyboard.Press(Tab,2)
        Screen.Paint('Focus on the 3rd keyselector')   
        Screen.Assert(0x5DB16390FC968356)
        Keyboard.Press(Escape)
        Screen.Paint('Window is closed (escape is captured)')   
        Screen.Assert(0x734FECAF52FDE955)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:10");
        w.add(keyselector!("F1,x:1,y:1,w:35,h:1,flags:AcceptEscape"));
        w.add(keyselector!("x:1,y:3,w:35,h:1"));
        w.add(keyselector!("F2,x:1,y:5,w:35,h:1,flags:[AcceptEscape,ReadOnly]"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events = KeySelectorEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        ks: Handle<KeySelector>,
    } 
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:57,h:7"), window::Flags::None),
                info: Handle::None,
                ks: Handle::None,
            };
            me.info = me.add(Label::new("<none>", layout!("x:1,y:1,w:55,h:2")));
            me.ks = me.add(keyselector!("F1,x:1,y:3,w:35"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl KeySelectorEvents for MyWin {
        fn on_key_changed(&mut self, _handle: Handle<KeySelector>, new_key: Key, old_key: Key) -> EventProcessStatus {
            let s = format!(
                "Old: {}{}\nNew: {}{}",
                old_key.modifier.name(),
                old_key.code.name(),
                new_key.modifier.name(),
                new_key.code.name()
            );
            self.set_info(&s);
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xF7B889598DA3905D)
        Keyboard.Press(Ctrl+Alt+Shift+F5)
        Screen.Paint('Now the key is F5')   
        Screen.Assert(0x8EDEC6861A791691)
   ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('tests')   
        Screen.Assert(0xDD6F824143FF6353)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("test,a:c,w:40,h:10");
        let mut ks = KeySelector::new(
            Key::new(KeyCode::F1, KeyModifier::Ctrl),
            layout!("x:1,y:1,w:35,h:1"),
            keyselector::Flags::None,
        );
        assert_eq!(ks.key(),Key::new(KeyCode::F1, KeyModifier::Ctrl));
        ks.set_key(Key::new(KeyCode::F2, KeyModifier::Alt));
        assert_eq!(ks.key(),Key::new(KeyCode::F2, KeyModifier::Alt));
        w.add(ks);
        w
    }).run().unwrap();
}