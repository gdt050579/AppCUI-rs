use crate::ui::components::CharClass;
use crate::prelude::*;

#[test]
fn check_move_left_right() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('cursor at end')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(24,3)
        Keyboard.Press(Left,4)
        Screen.Paint('cursor at: Hello w|o|rld')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(20,3)
        Keyboard.Press(Home)
        Screen.Paint('cursor at: |H|ello world')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(13,3)
        Keyboard.Press(Right,3)
        Screen.Paint('cursor at: Hel|l|o world')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(16,3)
        Keyboard.Press(End)
        Screen.Paint('cursor at: Hello world||')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(24,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_select_all() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('cursor at end')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(24,3)
        Keyboard.Press(Left,4)
        Screen.Paint('cursor at: Hello w|o|rld')   
        Screen.Assert(0x52EEFBBE06A52F24)
        Cursor.Assert(20,3)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('All selected - cursor at end')   
        Screen.Assert(0x6CF3F30A185BD123)
        Cursor.Assert(24,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_select_left_right() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('cursor at end')   
        Screen.Assert(0x118C7686A80A8D9E)
        Cursor.Assert(24,3)
        Keyboard.Press(Shift+Left,4)
        Screen.Paint('last 4 chars selected:  123❤╬▶-|〓GDT| ')   
        Screen.Assert(0x8AE976432AC0CA2E)
        Cursor.Assert(20,3)
        Keyboard.Press(Home)
        Screen.Paint('No selection, cursor on first character')   
        Screen.Assert(0x118C7686A80A8D9E)
        Cursor.Assert(13,3)
        Keyboard.Press(Shift+Right,5)
        Screen.Paint('First 5 characters selected')   
        Screen.Assert(0xA4D17EB2D03D98B5)
        Cursor.Assert(18,3)
        Keyboard.Press(Right)
        Keyboard.Press(Shift+End)
        Screen.Paint('Last 5 characters selectedL 123❤╬▶|-〓GDT|')   
        Screen.Assert(0xABDC8B8ADDB65A89)
        Cursor.Assert(24,3)
        Keyboard.Press(Left,3)
        Keyboard.Press(Shift+Home)
        Screen.Paint('All but last 3 chars selected |123❤╬▶-〓|GDT')   
        Screen.Assert(0xDCE11FF9FF553196)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'123❤️╬▶-〓GDT',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('Text: [orld ... field], cursor after field')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(22,5)
        Keyboard.Press(Left,4)
        Screen.Paint('Text: [orld ... field], cursor at f|i|eld')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(18,5)
        Keyboard.Press(Up)
        Screen.Paint('Text: [orld ... field], cursor at r|u|st')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(18,4)
        Keyboard.Press(Up)
        Screen.Paint('Text: [orld ... field], cursor at |!|')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(18,3)
        Keyboard.Press(Right,3)
        Screen.Paint('Text: [orld ... field], cursor at f|r|')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(21,3)
        Keyboard.Press(Right,1)
        Screen.Paint('Text: [orld ... field], cursor at |o|m')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(22,3)
        Keyboard.Press(Right,5)
        Screen.Paint('Text: [orld ... field], cursor at |r|ust')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(17,4)
        Keyboard.Press(Down)
        Screen.Paint('Text: [orld ... field], cursor at |f|ield')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(17,5)
        Keyboard.Press(Down)
        Screen.Paint('Text: [orld ... field], cursor after field')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(22,5)
        Keyboard.Press(Up)
        Screen.Paint('Text: [orld ... field], cursor on |t|ext')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(22,4)
        Keyboard.Press(Right,2)
        Keyboard.Press(Up,2)
        Screen.Paint('Text: [orld ... field], cursor on wo|r|ld')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(14,3)
        Keyboard.Press(Left,4)
        Screen.Paint('Text: [o world ... fie], cursor on |o| world')   
        Screen.Assert(0xC5BAFB611B5D4DC0)
        Cursor.Assert(13,3)
        Keyboard.Press(Up)
        Screen.Paint('Text: [Hello world ... text], cursor on |H|ello')   
        Screen.Assert(0xA9FB2699A34265B7)
        Cursor.Assert(13,3)
        Keyboard.Press(Down,2)
        Screen.Paint('Text: [Hello world ... text], cursor on |H|ello')   
        Screen.Assert(0xA9FB2699A34265B7)
        Cursor.Assert(13,5)
        Keyboard.Press(Down)
        Screen.Paint('Text: [ello world ... text], cursor after text')   
        Screen.Assert(0xF085F207FD65B0EF)
        Cursor.Assert(22,5)
        Keyboard.Press(Down)
        Screen.Paint('Text: [orld ... field], cursor after field')   
        Screen.Assert(0x1F3E1601C2AD9D28)
        Cursor.Assert(22,5)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world ! from a rust text field',x:1,y:1,w:12,h:3"));
        w
    }).run().unwrap();
}

#[test]
fn check_scroll_left_right() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('Text: [ext field], cursor after field')   
        Screen.Assert(0x17543EE2D2FC227)
        Cursor.Assert(22,3)
        Keyboard.Press(Left,10)
        Screen.Paint('Show: |t|ext field')   
        Screen.Assert(0xF71A995E91A8C393)
        Cursor.Assert(13,3)
        Keyboard.Press(Left)
        Screen.Paint('Show: ||text fiel')   
        Screen.Assert(0x7E5170FC47AC8297)
        Cursor.Assert(13,3)
        Keyboard.Press(Left)
        Screen.Paint('Show: |t| text fie')   
        Screen.Assert(0x7259CCA61A53D42F)
        Cursor.Assert(13,3)
        Keyboard.Press(Left)
        Screen.Paint('Show: |s|t text fi')   
        Screen.Assert(0x3834B1F4E61ED745)
        Cursor.Assert(13,3)
        Keyboard.Press(Home)
        Screen.Paint('Show: |H|ello worl')   
        Screen.Assert(0xCC5E5369E794A320)
        Cursor.Assert(13,3)
        Keyboard.Press(Right,8)
        Screen.Paint('Show: Hello wo|r|l')   
        Screen.Assert(0xCC5E5369E794A320)
        Cursor.Assert(21,3)
        Keyboard.Press(Right)
        Screen.Paint('Show: Hello wor|l|')   
        Screen.Assert(0xCC5E5369E794A320)
        Cursor.Assert(22,3)
        Keyboard.Press(Right)
        Screen.Paint('Show: ello worl|d|')   
        Screen.Assert(0x98959B2900E8C32C)
        Cursor.Assert(22,3)
        Keyboard.Press(End)
        Screen.Paint('Show: [ext field], cursor after field (2)')   
        Screen.Assert(0x17543EE2D2FC227)
        Cursor.Assert(22,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world ! from a rust text field',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_home_end() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('Text:  ▶-〓 world|| (initial state - cursor is last)')   
        Screen.Assert(0xB5F2856A17C1B50D)
        Cursor.Assert(22,3)
        Keyboard.Press(Home)
        Screen.Paint('Text: |H|ello |❤|╬▶-')   
        Screen.Assert(0x5B8CEEE9E9B5B8F8)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('Text:  ▶-〓 world||')   
        Screen.Assert(0xB5F2856A17C1B50D)
        Cursor.Assert(22,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_delete() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Screen.Paint('Text: [Hello ❤╬▶-]')   
        Screen.Assert(0x5B8CEEE9E9B5B8F8)
        Cursor.Assert(13,3)
        Keyboard.Press(Right,4)
        Screen.Paint('Show: Hell|o| ❤╬▶-')   
        Screen.Assert(0x5B8CEEE9E9B5B8F8)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete)
        Screen.Paint('Show: Hell| |❤╬▶-〓')   
        Screen.Assert(0x9D7057333DEA1294)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete)
        Screen.Paint('Show: Hell|❤|╬▶-〓 ')   
        Screen.Assert(0x21EE5121805EEE60)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete)
        Screen.Paint('Show: Hell|╬|▶-〓 w')   
        Screen.Assert(0xE17209AE4688CF0A)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete)
        Screen.Paint('Show: Hell|▶|-〓 wo')   
        Screen.Assert(0xD496D44D8168F24E)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete,3)
        Screen.Paint('Show: Hell world')   
        Screen.Assert(0x44E4F736AFDEAEC3)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete,5)
        Screen.Paint('Show: Helld')   
        Screen.Assert(0xB916CB18AB8F111)
        Cursor.Assert(17,3)
        Keyboard.Press(Delete)
        Screen.Paint('Show: Hell')   
        Screen.Assert(0xA6A83D08E7B5430D)
        Cursor.Assert(17,3)
        Keyboard.Press(Home)
        Screen.Paint('Show: Hell')   
        Screen.Assert(0xA6A83D08E7B5430D)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('Show: Hell')   
        Screen.Assert(0xA6A83D08E7B5430D)
        Cursor.Assert(17,3)
        Keyboard.Press(Home)
        Keyboard.Press(Delete,2)
        Screen.Paint('Show: ll')   
        Screen.Assert(0xD37A8CFC9107AD14)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('Show: ll')   
        Screen.Assert(0xD37A8CFC9107AD14)
        Cursor.Assert(15,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_delete_from_end() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Left)
        Screen.Paint('Text: ▶-〓 worl|d|')   
        Screen.Assert(0xB5F2856A17C1B50D)
        Cursor.Assert(21,3)
        Keyboard.Press(Delete)
        Screen.Paint('Text: ╬▶-〓 worl, cursor last')   
        Screen.Assert(0x57F85A60FF685391)
        Cursor.Assert(21,3)
        Keyboard.Press(Delete,10)
        Screen.Paint('Text: ╬▶-〓 worl, cursor last, nothing changes')   
        Screen.Assert(0x57F85A60FF685391)
        Cursor.Assert(21,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_delete_after_selection() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,2)
        Keyboard.Press(Shift+Right,4)
        Screen.Paint('Text: Hello |❤|╬▶-')   
        Screen.Assert(0x473ABCF8BA20B908)
        Cursor.Assert(19,3)
        Keyboard.Press(Delete)
        Screen.Paint('Text:  He|❤|╬▶-〓 wo')   
        Screen.Assert(0xE80B6D9DE88C7B68)
        Cursor.Assert(15,3)
        Keyboard.Press(Delete,10)
        Screen.Paint('Text: He|d|')   
        Screen.Assert(0xE76A8A2CB6353D91)
        Cursor.Assert(15,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_backspace() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,3)
        Screen.Paint('Text: Hel|l|o ❤╬▶-')   
        Screen.Assert(0x5B8CEEE9E9B5B8F8)
        Cursor.Assert(16,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text:  He|l|o ❤╬▶-〓')   
        Screen.Assert(0xF711197C690A2243)
        Cursor.Assert(15,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text:  H|l|o ❤╬▶-〓 ')   
        Screen.Assert(0x218C39E1236E15A6)
        Cursor.Assert(14,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text:  |l|o ❤╬▶-〓 w')   
        Screen.Assert(0xDF2768238E2F92D5)
        Cursor.Assert(13,3)
        Keyboard.Press(Backspace,10)
        Screen.Paint('Text:  |l|o ❤╬▶-〓 w => nothing changes')   
        Screen.Assert(0xDF2768238E2F92D5)
        Cursor.Assert(13,3)
        Keyboard.Press(Right,5)
        Screen.Paint('Text: lo ❤╬|▶|-〓 w')   
        Screen.Assert(0xDF2768238E2F92D5)
        Cursor.Assert(18,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text: lo ❤|▶|-〓 wo')   
        Screen.Assert(0x29812F27AF27CF21)
        Cursor.Assert(17,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text: lo |▶|-〓 wor')   
        Screen.Assert(0xF757EDD3740156BE)
        Cursor.Assert(16,3)
        Keyboard.Press(End)
        Screen.Paint('Text: ▶-〓 world||')   
        Screen.Assert(0xB5F2856A17C1B50D)
        Cursor.Assert(22,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_backspace_from_end() {
    let script = "
        { screen.visible = false }
        // pressed Right arrow to remove selection
        Keyboard.Press(Right)
        Screen.Paint('1. Text: ▶-〓 world||')   
        Screen.Assert(0xB5F2856A17C1B50D)
        Cursor.Assert(22,3)
        Keyboard.Press(Backspace)
        Screen.Paint('2.Text: ▶-〓 worl||')   
        Screen.Assert(0x57F85A60FF685391)
        Cursor.Assert(21,3)
        Keyboard.Press(Backspace,5)
        Screen.Paint('3.Text: ▶-〓||')   
        Screen.Assert(0xDCF04CF5A595D7C3)
        Cursor.Assert(16,3)
        Keyboard.Press(Left,7)
        Screen.Paint('4.Text: o ❤╬▶-〓')   
        Screen.Assert(0xEDBA26DAAFF5F06A)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('5.Text: llo ❤╬▶-〓||')   
        Screen.Assert(0x777BAF7290F92F2A)
        Cursor.Assert(22,3)
        Keyboard.Press(Backspace,3)
        Screen.Paint('6.Text: llo ❤╬||')   
        Screen.Assert(0x1CCCA3758557EAD9)
        Cursor.Assert(19,3)
        Keyboard.Press(Backspace,3)
        Screen.Paint('7.Text: llo||')   
        Screen.Assert(0x120F4BA0A2FAD8A3)
        Cursor.Assert(16,3)
        Keyboard.Press(Backspace)
        Screen.Paint('8.Text: ll||')   
        Screen.Assert(0xD37A8CFC9107AD14)
        Cursor.Assert(15,3)
        Keyboard.Press(Backspace)
        Screen.Paint('9.Text: l||')   
        Screen.Assert(0x6F226838BB58E638)
        Cursor.Assert(14,3)
        Keyboard.Press(Home)
        Screen.Paint('10.Text: |H|el')   
        Screen.Assert(0xD8844B5C8926B539)
        Cursor.Assert(13,3)
        Keyboard.Press(Backspace,5)
        Screen.Paint('11.Text: |H|el (nothing changes)')   
        Screen.Assert(0xD8844B5C8926B539)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('12.Text: Hel||')   
        Screen.Assert(0xD8844B5C8926B539)
        Cursor.Assert(16,3)
        Keyboard.Press(Backspace,2)
        Screen.Paint('13.Text: H||')   
        Screen.Assert(0xD2F96D0190922BCC)
        Cursor.Assert(14,3)
        Keyboard.Press(Backspace)
        Screen.Paint('14.Text: || (text completely deleted)')   
        Screen.Assert(0xA4EDA87645FBF114)
        Cursor.Assert(13,3)
        Keyboard.Press(Backspace,10)
        Screen.Paint('15.Text: || (nothing changes)')   
        Screen.Assert(0xA4EDA87645FBF114)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_backspace_after_selection() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,2)
        Keyboard.Press(Shift+Right,4)
        Screen.Paint('Text: Hello |❤|╬▶-')   
        Screen.Assert(0x473ABCF8BA20B908)
        Cursor.Assert(19,3)
        Keyboard.Press(Backspace)
        Screen.Paint('Text:  He|❤|╬▶-〓 wo')   
        Screen.Assert(0xE80B6D9DE88C7B68)
        Cursor.Assert(15,3)
        Keyboard.Press(Backspace,2)
        Screen.Paint('Text: ❤╬▶-〓 worl')   
        Screen.Assert(0xDA69921E3679D663)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello ❤️╬▶-〓 world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_write_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.No text')   
        Screen.Assert(0x45BA2529A16D4D14)
        Cursor.Assert(13,3)
        Keyboard.TypeText('Hello')
        Screen.Paint('2.Text is: Hello')   
        Screen.Assert(0xF2A1C652DC792B72)
        Cursor.Assert(18,3)
        Keyboard.TypeText('_')
        Screen.Paint('3.Text is: ello,')   
        Screen.Assert(0xD94D182D41DB085)
        Cursor.Assert(18,3)
        Keyboard.TypeText('world')
        Screen.Paint('4.Text is: world')   
        Screen.Assert(0x7C2C49BC32FC4A52)
        Cursor.Assert(18,3)
        Keyboard.Press(Home)
        Screen.Paint('5.Text is: Hello_')   
        Screen.Assert(0xD77BA73FFBC7795D)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('6.Text is: world')   
        Screen.Assert(0x7C2C49BC32FC4A52)
        Cursor.Assert(18,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("x:1,y:1,w:8,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_write_unicode_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.No text')   
        Screen.Assert(0x45BA2529A16D4D14)
        Cursor.Assert(13,3)
        Keyboard.TypeText('Hello')
        Screen.Paint('2.Text is: Hello')   
        Screen.Assert(0xF2A1C652DC792B72)
        Cursor.Assert(18,3)
        Keyboard.TypeText('❤️')
        Screen.Paint('3.Text is: ello❤️')   
        Screen.Assert(0xF1B75E37ED9C08B)
        Cursor.Assert(18,3)
        Keyboard.TypeText('〓rl❤️')
        Screen.Paint('4.Text is: ❤️〓rl❤️')   
        Screen.Assert(0x3CCD819EB95146CD)
        Cursor.Assert(18,3)
        Keyboard.Press(Home)
        Screen.Paint('5.Text is: Hello❤️')   
        Screen.Assert(0x8931746B3B63B087)
        Cursor.Assert(13,3)
        Keyboard.Press(End)
        Screen.Paint('6.Text is: ❤️〓rl❤️')   
        Screen.Assert(0x3CCD819EB95146CD)
        Cursor.Assert(18,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("x:1,y:1,w:8,h:1"));
        w
    }).run().unwrap();
}
#[test]
fn check_write_multiline_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.No text')   
        Screen.Assert(0x51B7DD250957FD14)
        Cursor.Assert(13,3)
        Keyboard.TypeText('Hello_world')
        Screen.Paint('2.Text is: Hello_word')   
        Screen.Assert(0xF1C8594065D9D73)
        Cursor.Assert(18,4)
        Keyboard.TypeText('❤️')
        Screen.Paint('3.Text is: Hello_word❤️')   
        Screen.Assert(0x300DCC6FF4C1CB86)
        Cursor.Assert(13,5)
        Keyboard.TypeText('〓rl❤️')
        Screen.Paint('4.Text is: Hello_word❤️❤️〓rl❤️')   
        Screen.Assert(0x770216FAF138E89A)
        Cursor.Assert(17,5)
        Keyboard.TypeText('❤️')
        Screen.Paint('5.Text is: Hello_word❤️❤️〓rl❤️❤️')   
        Screen.Assert(0x2B30AC2B28C6526B)
        Cursor.Assert(18,5)
        Keyboard.TypeText('❤️')
        Screen.Paint('6.Text is: ello_word❤️❤️〓rl❤️❤️❤️')   
        Screen.Assert(0x2476BC2CC3EF5C9E)
        Cursor.Assert(18,5)
        Keyboard.TypeText('12345')
        Screen.Paint('7.Text is: word❤️❤️〓rl❤️❤️❤️12345')   
        Screen.Assert(0x581C58B9161C94E2)
        Cursor.Assert(18,5)
        Keyboard.Press(Home)
        Screen.Paint('8.Text is: Hello_word❤️❤️〓rl❤️❤️❤️')   
        Screen.Assert(0xE60DAD19F94F1D86)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("x:1,y:1,w:8,h:3"));
        w
    }).run().unwrap();
}

#[test]
fn check_insert_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.Initial state (llo world)')   
        Screen.Assert(0x483E309A3C03D9D2)
        Cursor.Assert(22,3)
        Keyboard.Press(Home)
        Keyboard.Press(Right,2)        
        Keyboard.TypeText('123456')
        Screen.Paint('2.Text: He123456|l|l')   
        Screen.Assert(0x616CCD19CA5D1D2A)
        Cursor.Assert(21,3)
        Keyboard.Press(Backspace,6)
        Screen.Paint('3.Text: He|l|lo worl')   
        Screen.Assert(0xCC5E5369E794A320)
        Cursor.Assert(15,3)
        Keyboard.TypeText('〓rl❤️❤️❤️')
        Screen.Paint('4.Text: He〓rl❤❤❤|l|l')   
        Screen.Assert(0x9A47A09DA4CFEA69)
        Cursor.Assert(21,3)
        Keyboard.Press(End)
        Screen.Paint('4.Text: llo world||')   
        Screen.Assert(0x13D74C30632D286D)
        Cursor.Assert(22,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_insert_text_over_selection() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,2) 
        Screen.Paint('1.Initial state (He|l|lo worl)')   
        Screen.Assert(0xCC5E5369E794A320)
        Cursor.Assert(15,3)
        Keyboard.Press(Shift+Right,4)
        Screen.Paint('2.Selected [llo ] (Hello |w|orl)')   
        Screen.Assert(0xA8CA2E147025C590)
        Cursor.Assert(19,3)
        Keyboard.TypeText('〓❤️❤️❤️')
        Screen.Paint('3.Text replaces (He〓❤❤❤|w|orl)')   
        Screen.Assert(0x2D25F2AE8CA02B9D)
        Cursor.Assert(19,3)
        Keyboard.Press(Right)
        Screen.Paint('4.Move cursor to right (He〓❤❤❤w|o|rl)')   
        Screen.Assert(0x2D25F2AE8CA02B9D)
        Cursor.Assert(20,3)
        Keyboard.Press(Right)
        Screen.Paint('5.Move cursor to right (He〓❤❤❤wo|r|l)')   
        Screen.Assert(0x2D25F2AE8CA02B9D)
        Cursor.Assert(21,3)
        Keyboard.Press(Right)
        Screen.Paint('6.Move cursor to right (He〓❤❤❤wor|l|)')   
        Screen.Assert(0x2D25F2AE8CA02B9D)
        Cursor.Assert(22,3)
        Keyboard.Press(Right)
        Screen.Paint('7.Move cursor to right (e〓❤❤❤worl|d|)')   
        Screen.Assert(0x3D405AF32EA72405)
        Cursor.Assert(22,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello world',x:1,y:1,w:12,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_move_to_next_word() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Screen.Paint('1.Visible:  |H|ello   world,〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('2.Visible:  Hello   |w|orld,〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(21,3)
        Keyboard.Press(Left,2)
        Screen.Paint('3.Visible:  Hello | | world,〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(19,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('4.Visible:  Hello   |w|orld,〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(21,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('5.Visible:  Hello   world|,|〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(26,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('6.Visible:  Hello   world,|〓|❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(27,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('7.Visible:  Hello   world,〓❤|,|123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(29,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('8.Visible:  Hello   world,〓❤,|1|23,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(30,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('9.Visible:  Hello   world,〓❤,123|,|  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(33,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('10.Visible:  Hello   world,〓❤,123,  |t|est.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(36,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('11.Visible:  Hello   world,〓❤,123,  test|.|set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(40,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('12.Visible:  Hello   world,〓❤,123,  test.|s|et')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(41,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('13.Visible:  lo   world,〓❤,123,  test.set    |u|')   
        Screen.Assert(0xE5B31249CF6A1A98)
        Cursor.Assert(45,3)
        Keyboard.Press(Right,2)
        Screen.Paint('14.Visible:   world,〓❤,123,  test.set    un|i|')   
        Screen.Assert(0xC78D0EC4D48FBC30)
        Cursor.Assert(45,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('15.Visible:  ,〓❤,123,  test.set    uni〓code  |t|')   
        Screen.Assert(0x1F540C31A3C9129C)
        Cursor.Assert(45,3)
        Keyboard.Press(Ctrl+Right)
        // reach the end of the text
        Screen.Paint('16.Visible:   test.set    uni〓code  twice   ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(45,3)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('17.Visible:   test.set    uni〓code  twice   (nothing happens)')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(45,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello   world,〓❤,123,  test.set    uni〓code  twice   ',x:1,y:1,w:35,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_move_to_previous_word() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(End)
        Screen.Paint('1.Visible:    test.set    uni〓code  twice    ||')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(45,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('2.Visible:   test.set    uni〓code  |t|wice    ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(37,3)
        Keyboard.Press(Left,1)
        Screen.Paint('3.Visible:   test.set    uni〓code  | |twice    ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(36,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('4.Visible:   test.set    |u|ni〓code  twice   ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(27,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('5.Visible:   test.|s|et    uni〓code  twice   ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(20,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('6.Visible:   test|.|set    uni〓code  twice   ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(19,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('7.Visible:  |t|est.set    uni〓code  twice   ')   
        Screen.Assert(0x188AC9EB95C89126)
        Cursor.Assert(15,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('8.Visible:  |,|  test.set    uni〓code  twice   ')   
        Screen.Assert(0x85C9E5D26DF4B442)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('9.Visible:  |1|23,  test.set    uni〓code  twicet')   
        Screen.Assert(0x1F31A3D060CF832)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('10.Visible: |,|123,  test.set    uni〓code  twic')   
        Screen.Assert(0xC9CD5299AA782443)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('11.Visible:  |〓|❤,123,  test.set    uni〓code  tw')   
        Screen.Assert(0xD8427A56B47AB583)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('12.Visible:  |,|〓❤,123,  test.set    uni〓code  t')   
        Screen.Assert(0x1F540C31A3C9129C)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('13.Visible:  |w|orld,〓❤,123,  test.set    uni〓co')   
        Screen.Assert(0x39319158125831AB)
        Cursor.Assert(13,3)
        Keyboard.Press(Left,2)
        Screen.Paint('14.Visible: || world,〓❤,123,  test.set    uni〓')   
        Screen.Assert(0x7B07EF88A003B02F)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('15.Visible:  |H|ello   world,〓❤,123,  test.set')   
        Screen.Assert(0x2D7A431271FF0AE0)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        // now we reach the start of the test
        Screen.Paint('16.Visible: ||   Hello   world,〓❤,123,  test.set')   
        Screen.Assert(0xC7E06F2FFB5E0060)
        Cursor.Assert(13,3)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('17.Visible: ||   Hello   world,〓❤,123,  test.set (nothing happens)')   
        Screen.Assert(0xC7E06F2FFB5E0060)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'  Hello   world,〓❤,123,  test.set    uni〓code  twice   ',x:1,y:1,w:35,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_readonly_flag() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Left,4)
        Screen.Paint('1.Visible: Hello   w|o|rld')   
        Screen.Assert(0x320354CF1FEFAEB4)
        Cursor.Assert(22,3)
        Keyboard.Press(Backspace,10)
        Keyboard.Press(Delete,10)
        Keyboard.TypeText('hello')
        Screen.Paint('2.Visible: Hello   w|o|rld (nothing changes)')   
        Screen.Assert(0x320354CF1FEFAEB4)
        Cursor.Assert(22,3)
        Keyboard.Press(Shift+Right,2)
        Keyboard.Press(Delete,10)
        Keyboard.TypeText('hello')
        Screen.Paint('3.Visible: Hello   wor|l|d (text not modified)')   
        Screen.Assert(0x1CD049E1CD927118)
        Cursor.Assert(24,3)
        Keyboard.Press(Ctrl+Shift+U)
        Screen.Paint('4.Visible: Hello   wor|l|d (text not modified) no UPCASE')   
        Screen.Assert(0x1CD049E1CD927118)
        Cursor.Assert(24,3)
        Keyboard.Press(Ctrl+U)
        Screen.Paint('5.Visible: Hello   wor|l|d (text not modified) no LOWERCASE')   
        Screen.Assert(0x1CD049E1CD927118)
        Cursor.Assert(24,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello   world',x:1,y:1,w:20,h:1,flags: ReadOnly"));
        w
    }).run().unwrap();
}

#[test]
fn check_autoselect_on_focus() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Text-3 focused')   
        Screen.Assert(0xBD293603FEBD93F4)
        Keyboard.Press(Tab)
        Screen.Paint('Text-1 focused (and selected)')   
        Screen.Assert(0x67FEAAC03BEBCF24)
        Keyboard.Press(Tab)
        Screen.Paint('Text-2 focused (and selected)')   
        Screen.Assert(0x318BE55CDA07E3FC)
        Keyboard.Press(Tab)
        Screen.Paint('Text-3 focused (no selection)')   
        Screen.Assert(0xBD293603FEBD93F4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Text-1',x:1,y:1,w:30,h:1,flags: ReadOnly"));
        w.add(textfield!("'Text-2',x:1,y:3,w:30,h:1"));
        w.add(textfield!("'Text-3',x:1,y:5,w:30,h:1,flags: DisableAutoSelectOnFocus"));
        w
    }).run().unwrap();
}

#[test]
fn check_validation_event() {
    #[Window(events = TextFieldEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        txt: Handle<TextField>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:47,h:7"), window::Flags::None),
                info: Handle::None,
                txt: Handle::None,
            };
            me.info = me.add(label!("'',x:1,y:1,w:35"));
            me.txt = me.add(textfield!("x:1,y:3,w:35,flags:ProcessEnter"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl TextFieldEvents for MyWin {
        fn on_validate(&mut self, _handle: Handle<TextField>, text: &str) -> EventProcessStatus {
            self.set_info(text);
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x615B7D42C0680A1E)   
        Keyboard.TypeText('Hello world')
        Screen.Paint('Hello world') 
        Screen.Assert(0x7762DE5EE067C87E) 
        Keyboard.Press(Enter)
        Screen.Paint('Label contains: Hello world')
        Screen.Assert(0x5E0D88141ECF26FD) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_mouse_click() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xCA13991A964D78E7)
        Cursor.Assert(25,3)
        Mouse.Click(17,3,left)
        Screen.Paint('2. Nothing selected, cursor on |o|')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(17,3)
        Mouse.Click(30,3,left)
        Screen.Paint('3. Nothing selected, cursor at the end')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(25,3)
        Keyboard.TypeText('Rust is a great language')
        Screen.Paint('4. Text: a great language')   
        Screen.Assert(0xCA75D9C93B27BEBE)
        Cursor.Assert(30,3)
        Mouse.Click(16,3,left)
        Screen.Paint('5. Text: a |g|reat language')   
        Screen.Assert(0xCA75D9C93B27BEBE)
        Cursor.Assert(16,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello w❤️rl❤️d',x:1,y:1,w:20,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_click_multi_line() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x1D939C7615CD409F)
        Cursor.Assert(17,4)
        Mouse.Click(17,3,left)
        Screen.Paint('2. Nothing selected, cursor on |o|')   
        Screen.Assert(0xF2E5B0D71CC946A3)
        Cursor.Assert(17,3)
        Mouse.Click(20,5,left)
        Screen.Paint('3. Nothing selected, cursor at the end')   
        Screen.Assert(0xF2E5B0D71CC946A3)
        Cursor.Assert(17,4)
        Keyboard.TypeText('Rust is a great language')
        Screen.Paint('4. Text: ust is a great language')   
        Screen.Assert(0x82AAADB5012BC38E)
        Cursor.Assert(20,5)
        Mouse.Click(17,4,left)
        Screen.Paint('5. Text: ust is a gre|a|t language')   
        Screen.Assert(0x82AAADB5012BC38E)
        Cursor.Assert(17,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello w❤️rl❤️d',x:1,y:1,w:10,h:3"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_click_outside_bounds() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xCA13991A964D78E7)
        Cursor.Assert(25,3)
        Mouse.Click(17,3,left)
        Screen.Paint('2. Nothing selected, cursor on |o|')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(17,3)
        Mouse.Click(12,3,left)
        Screen.Paint('3. Nothing happens (click outside bounds) cursor remains the same')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(17,3)
        Mouse.Click(31,3,left)
        Screen.Paint('4. Nothing happens (click outside bounds) cursor remains the same')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(17,3)
        Mouse.Click(30,3,left)
        Screen.Paint('5. Now cursor at end')   
        Screen.Assert(0x9D7022C6AA5D3FFB)
        Cursor.Assert(25,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello w❤️rl❤️d',x:1,y:1,w:20,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_selection() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right)
        Screen.Paint('1. Text: - I ❤️ Rust Language :)')   
        Screen.Assert(0x480A380B10C2094C)
        Cursor.Assert(20,5)
        Mouse.Drag(20,3,17,5)
        Screen.Paint('2. Selected text: Rust Language')   
        Screen.Assert(0xD374BBDDCBFB9EFB)
        Cursor.Assert(17,5)
        Mouse.Drag(18,3,10,2)
        Screen.Paint('3. Selected text: ello w❤️rl❤️d - I ')   
        Screen.Assert(0x57E8868A7830C0DE)
        Cursor.Assert(13,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello w❤️rl❤️d - I ❤️ Rust Language :)',x:1,y:1,w:10,h:3"));
        w
    }).run().unwrap();
}

#[test]
fn check_double_click_selection() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right)
        Screen.Paint('1. Text: - I ❤️ Rust Language :)')   
        Screen.Assert(0xC612D5EC66D395F)
        Cursor.Assert(24,5)
        Mouse.DoubleClick(17,5,left)
        Screen.Paint('2. Selected text: Language')   
        Screen.Assert(0xC500029C8BF4A50B)
        Cursor.Assert(21,5)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello w❤️rl❤️d - I ❤️ Rust Language :)',x:1,y:1,w:14,h:3"));
        w
    }).run().unwrap();
}

#[test]
fn check_select_word_for_upper_and_lowercase() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,8)
        Screen.Paint('1. Hello world, I ❤ Rust Language :)')   
        Screen.Assert(0x933F4645D825CC91 )
        Cursor.Assert(21,3)
        Keyboard.Press(Ctrl+U)
        Screen.Paint('2. Hello world, I ❤ Rust Language :)')   
        Screen.Assert(0xAED543050B90DB6)
        Cursor.Assert(24,3)
        Keyboard.Press(Ctrl+Shift+U)
        Screen.Paint('3. Hello WORLD, I ❤ Rust Language :)')   
        Screen.Assert(0x350A1BC25797ADD6)
        Cursor.Assert(24,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello wOrLd, I ❤️ Rust Language :)',x:1,y:1,w:36,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_hover() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x830F7BB11593414E)
        Mouse.Move(30,3)
        Screen.Paint('Hover over first textfiedl')   
        Screen.Assert(0x3B39C1913BBB1AAE)
        Mouse.Move(30,5)
        Screen.Paint('Hover over second textfiedl')   
        Screen.Assert(0x8DAD48F6A47E900E)
        Mouse.Click(30,5,left)
        Screen.Paint('second textfiedl selected')   
        Screen.Assert(0x152353F68A181C4E)
        Mouse.Move(30,7)
        Screen.Paint('Hover over inactive textfield - nothing changes')   
        Screen.Assert(0x152353F68A181C4E)
        Mouse.Move(30,9)
        Screen.Paint('Hover over last textfield')   
        Screen.Assert(0xAC1C531E6045ADEE)
    ";
    App::new().size(Size::new(60, 13)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:11"), window::Flags::None);
        w.add(textfield!("'Hello world !',x:1,y:1,w:36,h:1"));
        w.add(textfield!("'Read onlye text',x:1,y:3,w:36,h:1, flags: Readonly"));
        w.add(textfield!("Inactive,x:1,y:5,w:36,h:1,enable: false"));
        w.add(textfield!("'No auto selection',x:1,y:7,w:36,h:1, flags: DisableAutoSelectOnFocus"));
        w
    }).run().unwrap();
}

#[test]
fn check_paste() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,6)
        Screen.Paint('1. Hello , I ❤ Rust Language :)')   
        Screen.Assert(0x29421C7A89674F1F )
        Cursor.Assert(19,3)
        Clipboard.SetText('world')
        Keyboard.Press('Ctrl+V')
        Screen.Paint('2. Hello world, I ❤ Rust Language :)')   
        Screen.Assert(0x73D49C462B964C91)
        Cursor.Assert(24,3)
        Keyboard.Press('Shift+Insert',2)
        Screen.Paint('3. Hello worldworldworld, I ❤ Rust La')   
        Screen.Assert(0xDF568934EEA67B95)
        Cursor.Assert(34,3)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello , I ❤️ Rust Language :)',x:1,y:1,w:36,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_copy_cut() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Home)
        Keyboard.Press(Right,8)
        Screen.Paint('1. Hello , I ❤ Rust Language :)')   
        Screen.Assert(0x29421C7A89674F1F )
        Cursor.Assert(21,3)
        Keyboard.Press(Shift+Right,8)
        Keyboard.Press('Ctrl+C')
        Screen.Paint('2. Same text but `I ❤ Rust` is selected')   
        Screen.Assert(0xF417AC2E90B028C3)
        Cursor.Assert(29,3)
        Clipboard.Assert('I ❤️ Rust')
        Keyboard.Press('Home')
        Keyboard.Press(Shift+Right,5)
        Keyboard.Press('Ctrl+X')
        Screen.Paint('3. , I ❤️ Rust Language :)')   
        Screen.Assert(0x6A2C27777CF8CA71)
        Cursor.Assert(13,3)
        Clipboard.Assert('Hello')
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'Hello , I ❤️ Rust Language :)',x:1,y:1,w:36,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_undo_redo_typing_and_coalescing() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial text, cursor at end')
        Screen.Assert(0x8942552BBDA661E3)
        Keyboard.Press(X)
        Keyboard.Press(Y)
        Keyboard.Press(Z)
        Screen.Paint('2. Appended XYZ')
        Screen.Assert(0x996BE6B9E7BED2BF)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('3. Undo typing run -> back to initial')
        Screen.Assert(0x8942552BBDA661E3)
        Keyboard.Press(Ctrl+Y)
        Screen.Paint('4. Redo typing run -> XYZ back')
        Screen.Assert(0x996BE6B9E7BED2BF)
        Keyboard.Press(Ctrl+Shift+Z)
        Screen.Paint('5. Redo alias keeps text unchanged at XYZ state')
        Screen.Assert(0x996BE6B9E7BED2BF)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'abc',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_undo_redo_delete_and_backspace() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial text (cursor at end)')
        Screen.Assert(0xDACACEC1C6216E64)
        Keyboard.Press(Backspace)
        Screen.Paint('2. After Backspace')
        Screen.Assert(0x5D5434B3B979A184)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('3. Undo backspace')
        Screen.Assert(0xDACACEC1C6216E64)
        Keyboard.Press(Ctrl+Y)
        Screen.Paint('4. Redo backspace')
        Screen.Assert(0x5D5434B3B979A184)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'abcd',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_redo_cleared_after_new_edit() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial text')
        Screen.Assert(0x8942552BBDA661E3)
        Keyboard.Press(X)
        Screen.Paint('2. After typing X')
        Screen.Assert(0xED49DB503B10243C)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('3. Undo typing X')
        Screen.Assert(0x8942552BBDA661E3)
        Keyboard.Press(Y)
        Screen.Paint('4. New edit after undo (redo should be cleared)')
        Screen.Assert(0x3E5BEDD98C2453CD)
        Keyboard.Press(Ctrl+Y)
        Screen.Paint('5. Ctrl+Y does nothing because redo was cleared')
        Screen.Assert(0x3E5BEDD98C2453CD)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(textfield!("'abc',x:1,y:1,w:38,h:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_char_class() {
    assert_eq!(CharClass::from('('), CharClass::Bracket);
    assert_eq!(CharClass::from(')'), CharClass::Bracket);
    assert_eq!(CharClass::from('['), CharClass::Bracket);
    assert_eq!(CharClass::from(']'), CharClass::Bracket);
    assert_eq!(CharClass::from('{'), CharClass::Bracket);
    assert_eq!(CharClass::from('}'), CharClass::Bracket);
    assert_eq!(CharClass::from('"'), CharClass::String);
    assert_eq!(CharClass::from('\''), CharClass::String);
    assert_eq!(CharClass::from(1u8 as char), CharClass::Other);
}

#[test]
fn check_text_changed_event() {
    #[Window(events = TextFieldEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        txt: Handle<TextField>,
        count: i32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Win,a:c,w:47,h:7"),
                info: Handle::None,
                txt: Handle::None,
                count: 0,
            };
            me.info = me.add(label!("'',x:1,y:1,w:35"));
            me.txt = me.add(textfield!("x:1,y:3,w:35"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl TextFieldEvents for MyWin {
        fn on_text_changed(&mut self, handle: Handle<TextField>) -> EventProcessStatus {
            self.count += 1;
            let cnt = self.count;
            let str = format!("{cnt}:{}",self.control(handle).unwrap().text());
            self.set_info(&str);
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x615B7D42C0680A1E)   
        Keyboard.TypeText('Hello world')
        Screen.Paint('2. 11:Hello world (hello world was updated 11 times)') 
        Screen.Assert(0xEC65162F99699A74) 
        Keyboard.Press(Backspace)
        Screen.Paint('3. 12:Hello worl') 
        Screen.Assert(0x57B615AC74ED6928) 
        Keyboard.Press(Home)
        Screen.Paint('4. Text is 12:Hello worl, cursor is at the beginning (nothing changes)') 
        Screen.Assert(0x57B615AC74ED6928) 
        Keyboard.Press(Delete)
        Screen.Paint('5. 13:ello worl') 
        Screen.Assert(0x3024CC92A7830B3A) 
        Keyboard.Press(Ctrl+A)
        Screen.Paint('6. 13:ello worl, but all text is selected') 
        Screen.Assert(0xFFFD8D6EAD8415F9) 
        Keyboard.Press(X)
        Screen.Paint('7. 14:X') 
        Screen.Assert(0x4BFAE92C5E194B69) 
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(Right)
        Keyboard.Press(Ctrl+V)
        Screen.Paint('8. 15:XX') 
        Screen.Assert(0x3157F67D23B8B843)         
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+X)
        Screen.Paint('9. Empty text (16:)') 
        Screen.Assert(0x283F94E44E7C1378)  
        Keyboard.Press(Delete)
        Keyboard.Press(Backspace)    
        Screen.Paint('10. Empty text (16:) - nothing changes') 
        Screen.Assert(0x283F94E44E7C1378)             
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_text_changed_event_readonly() {
    #[Window(events = TextFieldEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        txt: Handle<TextField>,
        count: i32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Win,a:c,w:47,h:7"),
                info: Handle::None,
                txt: Handle::None,
                count: 0,
            };
            me.info = me.add(label!("'',x:1,y:1,w:35"));
            me.txt = me.add(textfield!("x:1,y:3,w:35,flags: Readonly"));
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl TextFieldEvents for MyWin {
        fn on_text_changed(&mut self, handle: Handle<TextField>) -> EventProcessStatus {
            self.count += 1;
            let cnt = self.count;
            let str = format!("{cnt}:{}",self.control(handle).unwrap().text());
            self.set_info(&str);
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x615B7D42C0680A1E)   
        Keyboard.TypeText('Hello world')
        Screen.Paint('2. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Backspace)
        Screen.Paint('3. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Home)
        Screen.Paint('4. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Delete)
        Screen.Paint('5. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Ctrl+A)
        Screen.Paint('6. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(X)
        Screen.Paint('7. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(Right)
        Keyboard.Press(Ctrl+V)
        Screen.Paint('8. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+X)
        Screen.Paint('9. Nothing changes, text is read-only') 
        Screen.Assert(0x615B7D42C0680A1E) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}
