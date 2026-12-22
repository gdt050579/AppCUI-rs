use crate::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn check_behavior() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x7E4294B3BDFB617F)
        Cursor.Assert(13,3)
        Keyboard.TypeText(mypass)
        Screen.Paint('mypass password typed')
        Screen.Assert(0x1D678EBEA102AF7F)
        Cursor.Assert(19,3)
        Mouse.Move(20,3)
        Screen.Paint('mouse hover - tooltip visible')
        Screen.Assert(0xB170FB8F3BA64841)
        Mouse.Press(20,3,left)
        Screen.Paint('Show password, no tooltip')
        Screen.Assert(0x7FBDE9790EAFF51C)
        Mouse.Release(20,3,left)
        Screen.Paint('Pass is hidden again, no tooltip')
        Screen.Assert(0x1D678EBEA102AF7F)
        Keyboard.Press(Backspace,3)
        Screen.Paint('delete last 3 chars')
        Screen.Assert(0x4DDE3EBA59D1D595)
        Mouse.Press(20,3,left)
        Screen.Paint('Show password (myp), no tooltip')
        Screen.Assert(0x2205012F056CA905)
        Mouse.Release(20,3,left)
        Screen.Paint('Hide password')
        Screen.Assert(0x4DDE3EBA59D1D595)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(Password::new(layout!("x:1,y:1,w:30")));
        w
    }).run().unwrap();
}

#[test]
fn check_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xA761B1792C262886)
        Cursor.Assert(16,5)
        Mouse.Move(20,5)
        Mouse.Press(20,5,left)
        Screen.Paint('Pass: abc visible')
        Screen.Assert(0xBA3DB90189C89092)
        Mouse.Release(20,5,left)
        Screen.Paint('pass hidden')
        Screen.Assert(0xA761B1792C262886)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(password!("x:1,y:1,w:30"));
        w.add(password!("x:1,y:3,w:30,pass:123"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events = PasswordEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        pass: Handle<Password>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("a:c,w:47,h:7"), window::Flags::None),
                info: Handle::None,
                pass: Handle::None,
            };
            me.info = me.add(Label::new("<none>", layout!("x:0,y:0,w:35")));
            me.pass = me.add(password!("x:1,y:2,w:30"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl PasswordEvents for MyWin {
        fn on_accept(&mut self, handle: Handle<Password>) -> EventProcessStatus {
            if handle == self.pass {
                if let Some(p) = self.control(handle) {
                    self.set_info(format!("Acepted: {}",p.password()).as_str());
                    return EventProcessStatus::Processed;
                }
            }
            EventProcessStatus::Ignored
        }
    
        fn on_cancel(&mut self, handle: Handle<Password>) -> EventProcessStatus {
            if handle == self.pass {
                if let Some(p) = self.control(handle) {
                    self.set_info(format!("Canceled: {}",p.password()).as_str());                    
                }
                if let Some(p) = self.control_mut(handle) {
                    p.set_password("");
                    return EventProcessStatus::Processed;
                }
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xEAA261A438D9EC3D)
        Keyboard.TypeText(admin1234)
        Screen.Paint('password written')
        Screen.Assert(0x2DCA169E5EAD70E7)
        Cursor.Assert(19,5)
        Keyboard.Press(Enter)
        Screen.Paint('Accepted')
        Screen.Assert(0xD99A474066933448)
        Keyboard.Press(Escape)
        Screen.Paint('Cancel and empty password')
        Screen.Assert(0x205EBB9FC7AB10A0)
        Cursor.Assert(10,5)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_enter_leave_control() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. initial state')   
        Screen.Assert(0xE7D1F03B892A5765)
        Mouse.Move(27,5)
        Screen.Paint('2. Mouse over - tooltip visible')   
        Screen.Assert(0x68C60E61C9E69834)
        Mouse.Move(27,3)
        Screen.Paint('3. Mouse left - tooltip in-visible')   
        Screen.Assert(0xE7D1F03B892A5765)
        Mouse.Scroll(27,5,left,1)
        Screen.Paint('4. Mouse wheel - nothing happen (same hash as step 2)')   
        Screen.Assert(0x68C60E61C9E69834)
        Mouse.DoubleClick(27,5,left)
        Screen.Paint('5. Mouse double-click - tooltip in-visible')   
        Screen.Assert(0xE7D1F03B892A5765)        
        Mouse.Drag(27,5,30,5)
        Screen.Paint('6. Mouse drag - nothing happen (same hash as step 5)')   
        Screen.Assert(0xE7D1F03B892A5765)        
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(password!("x:1,y:3,w:30,pass:123"));
        w
    }).run().unwrap();
}

#[test]
fn check_invalid_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. initial state')   
        Screen.Assert(0x4EEF18715284B1DF)  
        Keyboard.Press(F10)
        Screen.Paint('2. F10 pressed - nothing happen')   
        Screen.Assert(0x4EEF18715284B1DF)  
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        // width is 5 so that the control will be resized
        // the password is 1234567890, so the control will recompute the visible with on paint
        w.add(password!("x:1,y:3,w:5,pass:1234567890"));
        w
    }).run().unwrap();
}

#[test]
fn check_unicode_char_count() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. initial state with café via set_password')
        Cursor.Assert(17,3)
        Keyboard.TypeText('é')
        Screen.Paint('2. typed extra multi-byte char')
        Cursor.Assert(18,3)
        Keyboard.Press(Backspace)
        Screen.Paint('3. deleted last char (back to café)')
        Cursor.Assert(17,3)
        Keyboard.Press(Backspace,4)
        Screen.Paint('4. empty after deleting café')
        Cursor.Assert(13,3)
        Keyboard.TypeText('café')
        Screen.Paint('5. typed café')
        Cursor.Assert(17,3)
        Mouse.Press(20,3,left)
        Screen.Paint('6. show password café')
        Cursor.Assert(17,3)
        Mouse.Release(20,3,left)
        Screen.Paint('7. hide password')
        Cursor.Assert(17,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(password!("x:1,y:1,w:30,pass:café"));
        w
    }).run().unwrap();
}

#[test]
fn check_no_events_implementation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. initial state')   
        Screen.Assert(0xE7D1F03B892A5765)
        Keyboard.Press(Enter)
        Screen.Paint('2. Enter pressed - nothing happen (the on_enter event is not implemented)')    
        Screen.Assert(0xE7D1F03B892A5765)
        Keyboard.Press(Escape)
        Screen.Paint('3. Escape pressed - nothing happen (the on_cancel event is not implemented)')    
        Screen.Assert(0xE7D1F03B892A5765)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(password!("x:1,y:3,w:30,pass:123"));
        w
    }).run().unwrap();
}

// Runs the script over a window with one password control and returns the password from every Enter press
fn accepted_passwords(script: &str) -> Vec<String> {
    #[Window(events = PasswordEvents, internal=true)]
    struct MyWin {
        accepted: Rc<RefCell<Vec<String>>>,
    }
    impl PasswordEvents for MyWin {
        fn on_accept(&mut self, handle: Handle<Password>) -> EventProcessStatus {
            if let Some(p) = self.control(handle) {
                self.accepted.borrow_mut().push(p.password().to_string());
            }
            EventProcessStatus::Processed
        }
    }

    let accepted = Rc::new(RefCell::new(Vec::new()));
    let win_accepted = accepted.clone();
    App::new().size(Size::new(60, 11)).debug_script(script).window(move || {
        let mut w = MyWin {
            base: Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None),
            accepted: win_accepted,
        };
        w.add(password!("x:1,y:1,w:30"));
        w
    }).run().unwrap();
    let result = accepted.borrow().clone();
    result
}

#[test]
fn check_paste() {
    let script = "
        { screen.visible = false }
        Keyboard.TypeText(abc)
        Screen.Paint('1. typed abc')
        Screen.Assert(0x4DDE3EBA59D1D595)
        Cursor.Assert(16,3)
        Keyboard.Press(Backspace,3)
        Clipboard.SetText('abc')
        Keyboard.Press(Ctrl+V)
        Screen.Paint('2. Ctrl+V - masked (same hash as step 1)')
        Screen.Assert(0x4DDE3EBA59D1D595)
        Cursor.Assert(16,3)
        Keyboard.Press(Enter)
        Keyboard.Press(Backspace,3)
        Keyboard.Press(Shift+Insert)
        Screen.Paint('3. Shift+Insert - masked (same hash as step 1)')
        Screen.Assert(0x4DDE3EBA59D1D595)
        Cursor.Assert(16,3)
        Keyboard.Press(Enter)
    ";
    assert_eq!(accepted_passwords(script), ["abc", "abc"]);
}

#[test]
fn check_paste_removes_control_chars() {
    let script = "
        { screen.visible = false }
        Clipboard.SetText(' my\\tpass\r\\nword \\n')
        Keyboard.Press(Ctrl+V)
        Screen.Paint('1. line breaks and tab removed, spaces kept')
        Cursor.Assert(25,3)
        Keyboard.Press(Enter)
        Clipboard.SetText('\r\\n')
        Keyboard.Press(Shift+Insert)
        Screen.Paint('2. only a line break - nothing happens')
        Cursor.Assert(25,3)
        Keyboard.Press(Enter)
    ";
    assert_eq!(accepted_passwords(script), [" mypassword ", " mypassword "]);
}

#[test]
fn check_paste_empty_clipboard() {
    let script = "
        { screen.visible = false }
        Clipboard.Clear()
        Keyboard.TypeText(abc)
        Keyboard.Press(Ctrl+V)
        Keyboard.Press(Shift+Insert)
        Screen.Paint('1. nothing pasted')
        Cursor.Assert(16,3)
        Keyboard.Press(Enter)
    ";
    assert_eq!(accepted_passwords(script), ["abc"]);
}

#[test]
fn check_paste_after_typed_chars() {
    let script = "
        { screen.visible = false }
        Keyboard.TypeText(abc)
        Clipboard.SetText('café')
        Keyboard.Press(Ctrl+V)
        Screen.Paint('1. abc + café')
        Cursor.Assert(20,3)
        Keyboard.Press(Enter)
        Keyboard.Press(Backspace)
        Keyboard.TypeText(e)
        Screen.Paint('2. last char replaced')
        Cursor.Assert(20,3)
        Keyboard.Press(Enter)
    ";
    assert_eq!(accepted_passwords(script), ["abccafé", "abccafe"]);
}

#[test]
fn check_copy_and_cut_not_supported() {
    let script = "
        { screen.visible = false }
        Clipboard.SetText('other')
        Keyboard.TypeText(abc)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(Ctrl+Insert)
        Keyboard.Press(Ctrl+X)
        Keyboard.Press(Shift+Delete)
        Clipboard.Assert('other')
        Keyboard.Press(Enter)
    ";
    assert_eq!(accepted_passwords(script), ["abc"]);
}
