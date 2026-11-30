use crate::prelude::*;

#[test]
fn check_checkbox_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('some checkboxes')   
        Screen.Assert(0x9F68D7DDA0CF6014)  
        Cursor.Assert(13,5) 
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(CheckBox::new("Single line", layout!("x:1,y:1,w:20"), false));
        w.add(CheckBox::new("Single line (checked initially)", layout!("x:1,y:2,w:40"), true));
        w.add(CheckBox::new(
            "A &multi line checkbox that can be checked or not",
            layout!("x:1,y:3,w:20,h:3"),
            true,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_events() {
    #[Window(events = CheckBoxEvents, internal = true)]
    struct MyWin {
        c1: Handle<CheckBox>,
        c2: Handle<CheckBox>,
        c3: Handle<CheckBox>,
        lb: Handle<Label>,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Checkboxes,a:c,w:40,h:10"),
                c1: Handle::None,
                c2: Handle::None,
                c3: Handle::None,
                lb: Handle::None,
            };
            win.c1 = win.add(checkbox!("'A &Single line checkbox',x:2,y:2,w:40"));
            win.c2 = win.add(checkbox!("Caption='&Inactive checkbox',x:2,y:3,w:15,enabled:false"));
            win.c3 = win.add(checkbox!("Text='A &multi line checkbox that is enabled',x:2,y:4,w:20,h:3,checked:true"));
            win.lb = win.add(Label::new("", layout!("x:2,y:0,w:35")));
            win
        }
        fn set_label_text(&mut self, txt: &str) {
            let h = self.lb;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(txt);
            }
        }
    }

    impl CheckBoxEvents for MyWin {
        fn on_status_changed(&mut self, handle: Handle<CheckBox>, checked: bool) -> EventProcessStatus {
            let id = match () {
                _ if handle == self.c1 => 1,
                _ if handle == self.c2 => 2,
                _ if handle == self.c3 => 3,
                _ => 0,
            };
            self.set_label_text(format!("Checkbox {id} check status: {checked}").as_str());
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xC20CC4F5C86E807C)  
        Cursor.Assert(14,6) 
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        // the label should say: Checkbox 1 check status: true
        Screen.Paint('1st checkbox checked')
        Screen.Assert(0x4C5E4A9F456071D)  
        Cursor.Assert(14,4) 
        Keyboard.Press(Alt+M)
        // the label should say:  Checkbox 3 check status: false
        Screen.Paint('3st checkbox un-checked')
        Screen.Assert(0x627909865CF67619)  
        Cursor.Assert(14,6) 
        Keyboard.Press(Tab,2)
        Keyboard.Press(Enter)
        // the label should say: Checkbox 3 check status: true
        Screen.Paint('3st checkbox checked')
        Screen.Assert(0x85943026144CC0B3)  
        Cursor.Assert(14,6) 
        Keyboard.Press(Alt+S)
        Mouse.Move(20,6)
        Screen.Paint('Hover on 3rd checkbox')
        Screen.Assert(0x9C2A13455CBA7587)  
        Mouse.Click(20,6,left)
        Screen.Paint('3rd checkbox clicked')
        Screen.Assert(0x55B82C4FACD71F83)  
        Cursor.Assert(14,6) 
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}


#[test]
fn check_checkbox_set_checked() {
    #[Window(events = ButtonEvents, internal=true)]
    struct MyWin {
        b: Handle<Button>,
        c: Handle<CheckBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Win-1,a:c,w:40,h:8"), 
                b: Handle::None,
                c: Handle::None,
            };
            me.b = me.add(button!("'Enable/Disable',l:1,r:1,b:1"));
            me.c = me.add(checkbox!("'Inactive checkbox',l:1,r:1,t:1,enabled:false"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let handle = self.c;
            let c = self.control_mut(handle).unwrap();
            c.set_checked(!c.is_checked());
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x4AAF8B869A8E1A2A)
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('now checked')  
        Screen.Assert(0x1450786DA8CA5E16) 
        Mouse.Move(30,5)
        Mouse.Click(30,5,left)
        Screen.Paint('now un-checked')  
        Screen.Assert(0x4AAF8B869A8E1A2A) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap(); 
}

#[test]
fn check_checkbox_mouse_click() {
    let script = "
        { screen.visible = false }
        Screen.Paint('some checkboxes')   
        Screen.Assert(0x2B9842F2F866679D)  
        Cursor.Assert(13,3) 
        Mouse.Click(20,3,left)
        Screen.Paint('checkbox-1 checked')  
        Screen.Assert(0x361D0DE3AC431283)   
        Mouse.Click(20,3,left)
        Screen.Paint('checkbox-1 un-checked')  
        Screen.Assert(0x2B9842F2F866679D) 
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(CheckBox::new("Single line", layout!("x:1,y:1,w:20"), false));
        w
    }).run().unwrap();
}


#[test]
fn check_checkbox_key_pressed() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x26DF8C4F9A5A4F70)  
        Keyboard.Press(Space)
        Screen.Paint('checkbox-1 un-checked')  
        Screen.Assert(0x46C11E31F0B114B6)  
        Keyboard.Press(Space)
        Screen.Paint('checkbox-1 checked') 
        Screen.Assert(0x26DF8C4F9A5A4F70)  
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:11");
        w.add(checkbox!("'option outside panel',x:1,y:8,w:35,checked:true"));
        w
    }).run().unwrap();
}


#[test]
fn check_checkbox_ascii_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode checkbox')   
        Screen.Assert(0x3CF0289824E21CFA)  
        Cursor.Assert(8,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Ascii,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=Ascii,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Ascii,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Ascii,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_checkmark_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode CheckMark')   
        Screen.Assert(0xE6E31959367231E6)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Checkmark,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=Checkmark,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Checkmark,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Checkmark,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_checkbox_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode CheckBox')   
        Screen.Assert(0x408A0B79E00F07F0)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Checkbox,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=Checkbox,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Checkbox,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Checkbox,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_fillbox_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode FilledBox')   
        Screen.Assert(0xA693D954DF65A44C)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=FilledBox,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=FilledBox,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=FilledBox,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=FilledBox,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_yesno_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode YesNo')   
        Screen.Assert(0xE46BB51248D63FCA)  
        Cursor.Assert(8,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=YesNo,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=YesNo,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=YesNo,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=YesNo,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_plusminux_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ascii mode PlusMinus')   
        Screen.Assert(0xFA6744A14E4DCA0C)  
        Cursor.Assert(7,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        w.add(checkbox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=PlusMinus,checked:false"));
        w.add(checkbox!("'Option 2 (checked)',x:1,y:2,w:40,type=PlusMinus,checked:true"));
        w.add(checkbox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=PlusMinus,checked:false, enabled:false"));
        w.add(checkbox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=PlusMinus,checked:true, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_checkbox_caption() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Caption test')   
        Screen.Assert(0x4BA9B547CD3BD93F)  
        Cursor.Assert(8,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:9"), window::Flags::None);
        let mut cb = CheckBox::new("Caption test", layout!("x:1,y:1,w:40"), false);
        assert_eq!(cb.caption(), "Caption test");
        cb.set_caption("&New caption");
        assert_eq!(cb.caption(), "New caption");
        w.add(cb);
        w
    }).run().unwrap();
}