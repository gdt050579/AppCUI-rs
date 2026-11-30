use crate::prelude::*;

#[test]
fn check_radiobox_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('some radioboxes')   
        Screen.Assert(0xADBC43945D44CAEE)  
        Cursor.Assert(13,5) 
        Keyboard.Press(Space)
        Screen.Paint('third radiobox checked')  
        Screen.Assert(0x349455E173D3F586) 
        Cursor.Assert(13,5) 
        Keyboard.Press(Tab,2)
        Screen.Paint('second radiobox selected')  
        Screen.Assert(0xAA97B2213D654C16) 
        Cursor.Assert(13,4) 
        Keyboard.Press(Space)
        Screen.Paint('second radiobox checked')  
        Screen.Assert(0x3BA39654D6BE3162)
        Cursor.Assert(13,4) 
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(RadioBox::new("Selection &One", layout!("x:1,y:1,w:20"), true));
        w.add(RadioBox::new("Selection &Two", layout!("x:1,y:2,w:40"), false));
        w.add(RadioBox::new("Selection T&hree", layout!("x:1,y:3,w:40"), false));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_macro_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('some radioboxes')   
        Screen.Assert(0xADBC43945D44CAEE)  
        Cursor.Assert(13,5) 
        Keyboard.Press(Space)
        Screen.Paint('third radiobox checked')  
        Screen.Assert(0x349455E173D3F586) 
        Cursor.Assert(13,5) 
        Keyboard.Press(Tab,2)
        Screen.Paint('second radiobox selected')  
        Screen.Assert(0xAA97B2213D654C16) 
        Cursor.Assert(13,4) 
        Keyboard.Press(Space)
        Screen.Paint('second radiobox checked')  
        Screen.Assert(0x3BA39654D6BE3162)
        Cursor.Assert(13,4) 
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(radiobox!("'Selection &One',x:1,y:1,w:20,select: true"));
        w.add(radiobox!("'Selection &Two',x:1,y:2,w:40"));
        w.add(radiobox!("caption:'Selection T&hree',x:1,y:3,w:40,selected: false"));
        w
    }).run().unwrap();
}

#[test]
fn check_shortkeys() {
    #[Window(events = RadioBoxEvents, internal: true)]
    struct MyWin {
        g1_r1: Handle<RadioBox>,
        g1_r2: Handle<RadioBox>,
        g1_r3: Handle<RadioBox>,
        g2_r1: Handle<RadioBox>,
        g2_r2: Handle<RadioBox>,
        g2_r3: Handle<RadioBox>,
        l: Handle<Label>,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("'My Win',a:c,w:60,h:14"),
                g1_r1: Handle::None,
                g1_r2: Handle::None,
                g1_r3: Handle::None,
                g2_r1: Handle::None,
                g2_r2: Handle::None,
                g2_r3: Handle::None,
                l: Handle::None,
            };
            win.l = win.add(label!("'<no status>',l:1,r:1,t:1"));
            let mut group_1 = panel!("'Group 1',x:1,y:3,w:26,h:7");
            win.g1_r1 = group_1.add(radiobox!("&Meters,x:1,y:1,w:20,select:true"));
            win.g1_r2 = group_1.add(radiobox!("&Centimeters,x:1,y:2,w:20"));
            win.g1_r3 = group_1.add(radiobox!("&Kilometers,x:1,y:3,w:20"));

            let mut group_2 = panel!("'Group 2',x:30,y:3,w:26,h:7");
            win.g2_r1 = group_2.add(radiobox!("&Red,x:1,y:1,w:20,select:true"));
            win.g2_r2 = group_2.add(radiobox!("&Green,x:1,y:2,w:20"));
            win.g2_r3 = group_2.add(radiobox!("&Blue,x:1,y:3,w:20"));

            win.add(group_1);
            win.add(group_2);
            win
        }
    }

    impl RadioBoxEvents for MyWin {
        fn on_selected(&mut self, handle: Handle<RadioBox>) -> EventProcessStatus {
            let mut s = String::new();
            if let Some(r) = self.control(handle) {
                s += r.caption();
            }
            if !s.is_empty() {
                let h = self.l;
                if let Some(l) = self.control_mut(h) {
                    l.set_caption(&s);
                }
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xD7E773EB5F49A999)
        Screen.Paint('State_3')
        Screen.Assert(0xD7E773EB5F49A999)
        Mouse.Move(33,10)
        Screen.Paint('State_4')
        Screen.Assert(0x63BBFD755F4EFB45)
        Mouse.Move(26,10)
        Mouse.Press(26,10,left)
        Screen.Paint('State_5')
        Screen.Assert(0x1F77A9D73501BD29)
        Mouse.Release(26,10,left)
        Screen.Paint('State_6')
        Screen.Assert(0x7315C053C705A14F)
        Mouse.Move(26,11)
        Screen.Paint('State_7')
        Screen.Assert(0x16E0BC6567A865A)
        Mouse.Move(25,11)
        Mouse.Press(25,11,left)
        Screen.Paint('State_8')
        Screen.Assert(0xC7A8325AE08BA837)
        Mouse.Release(25,11,left)
        Screen.Paint('State_9')
        Screen.Assert(0xC7C6E08882B89070)
        Mouse.Move(27,10)
        Screen.Paint('State_10')
        Screen.Assert(0xB5C00D0B9C294FCC)
        Mouse.Move(34,10)
        Screen.Paint('State_11')
        Screen.Assert(0xC7C6E08882B89070)
        Mouse.Move(43,9)
        Screen.Paint('State_12')
        Screen.Assert(0x168B19668C630410)
        Mouse.Move(46,10)
        Screen.Paint('State_13')
        Screen.Assert(0x7E76ECACD7F93820)
        Mouse.Press(46,10,left)
        Screen.Paint('State_14')
        Screen.Assert(0x5A3ECDF8F7E83148)
        Mouse.Release(46,10,left)
        Screen.Paint('State_15')
        Screen.Assert(0xF80CD34AE9A21C41)
        Mouse.Move(47,11)
        Screen.Paint('State_16')
        Screen.Assert(0x36FFC2CCA07864D4)
        Mouse.Move(48,11)
        Mouse.Press(48,11,left)
        Screen.Paint('State_17')
        Screen.Assert(0x4184A9B25FF37279)
        Mouse.Release(48,11,left)
        Screen.Paint('State_18')
        Screen.Assert(0x744900DB66314C6F)
        Mouse.Move(72,11)
        Keyboard.Press(Alt+M)
        Screen.Paint('State_19')
        Screen.Assert(0xA71DF7DA996F045D)
        Keyboard.Press(Alt+R)
        Screen.Paint('State_20')
        Screen.Assert(0xC356E7EC1CB4240D)
        Keyboard.Press(Alt+C)
        Screen.Paint('State_21')
        Screen.Assert(0x7315C053C705A14F)
        Keyboard.Press(Alt+K)
        Screen.Paint('State_22')
        Screen.Assert(0xC7C6E08882B89070)
        Keyboard.Press(Tab)
        Screen.Paint('State_23')
        Screen.Assert(0xA3EC30DFD690BEC8)
        Keyboard.Press(Tab)
        Screen.Paint('State_24')
        Screen.Assert(0x5A3ECDF8F7E83148)
        Keyboard.Press(Tab)
        Screen.Paint('State_25')
        Screen.Assert(0x90583D032CABF10)
        Keyboard.Press(Tab)
        Screen.Paint('State_26')
        Screen.Assert(0xEFC782640FAFE5F0)
        Keyboard.Press(Space)
        Screen.Paint('State_27')
        Screen.Assert(0xDB266D68A8C6C0FD)
        Keyboard.Press(Tab)
        Screen.Paint('State_28')
        Screen.Assert(0x3927C193E03BD6A5)
        Keyboard.Press(Tab)
        Screen.Paint('State_29')
        Screen.Assert(0x929B52F2AD98C46D)
        Keyboard.Press(Space)
        Screen.Paint('State_30')
        Screen.Assert(0xC7C6E08882B89070)
        Keyboard.Press(Tab)
        Screen.Paint('State_31')
        Screen.Assert(0xA3EC30DFD690BEC8)
        Keyboard.Press(Tab)
        Screen.Paint('State_32')
        Screen.Assert(0x5A3ECDF8F7E83148)
        Keyboard.Press(Space)
        Screen.Paint('State_33')
        Screen.Assert(0xF80CD34AE9A21C41)
        Keyboard.Press(Tab)
        Screen.Paint('State_34')
        Screen.Assert(0x4184A9B25FF37279)
        Keyboard.Press(Enter)
        Screen.Paint('State_35')
        Screen.Assert(0x744900DB66314C6F)
        Keyboard.Press(Escape)
        Screen.Paint('State_36')
        Screen.Assert(0x483ede4555d977a5)    
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}
#[test]
fn check_radiobox_ascii_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode')   
        Screen.Assert(0x7ECA8EE81C4146D5)  
        Cursor.Assert(8,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Ascii,select:false"));
        w.add(radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Ascii,select:true"));
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Ascii,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_circle_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Circle mode')   
        Screen.Assert(0x176C684A28254301)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Circle,select:false"));
        w.add(radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Circle,select:true"));
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Circle,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_diamond_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Diamond mode')   
        Screen.Assert(0xAA65B0D6A6E73527)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Diamond,select:false"));
        w.add(radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Diamond,select:true"));
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Diamond,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_bullet_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Bullet mode')   
        Screen.Assert(0x45256EA616AA01D2)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Bullet,select:false"));
        w.add(radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Bullet,select:true"));
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Bullet,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_target_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Target mode')   
        Screen.Assert(0xB5D3F04A3579075F)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Target,select:false"));
        w.add(radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Target,select:true"));
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Target,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_is_selected() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xAA65B0D6A6E73527)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        let r1 = radiobox!("'Option 1 (not-selected)',x:1,y:1,w:40,type=Diamond,select:false");
        let r2 = radiobox!("'Option 2 (selected)',x:1,y:2,w:40,type=Diamond,select:true");
        assert!(!r1.is_selected());
        assert!(r2.is_selected());
        w.add(r1);
        w.add(r2);
        w.add(radiobox!("'Option 3 (disabled and not-selected)',x:1,y:3,w:40,type=Diamond,select:false, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_radiobox_set_caption() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xF4D4B61AB48E7B81)  
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        let mut rb = radiobox!("'x',x:1,y:1,w:40,type=Ascii,select:false");
        rb.set_caption("Test &caption");
        assert_eq!(rb.caption(), "Test caption");
        w.add(rb);
        w
    }).run().unwrap();
}


#[test]
fn check_radiobox_show_tooltip() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state => ( ) A real')   
        Screen.Assert(0xB4EB92A5F09397A6)  
        Mouse.Move(15,3)
        Screen.Paint('Tool tip shown');
        Screen.Assert(0xE5A899040E15763F)  
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(radiobox!("'A really large text',x:1,y:1,w:10,type=Ascii,select:false"));
        w
    }).run().unwrap();
}