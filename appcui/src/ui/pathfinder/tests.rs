use crate::{prelude::*, utils::fs::NavSimulator};
use pathfinder::pathfinder::GenericPathFinder;

const CSV_DATA: &str = "
    r,C:\\,10000,100000,SYSTEM,fixed
    r,D:\\,123,123456,USB Drive,removable
    d,C:\\Program Files,0,2024-01-10 12:00:00,
    f,C:\\Program Files\\runme.exe,123,2024-01-10 12:31:55,
    f,C:\\Program Files\\readme.txt,123456,2023-02-05 09:12:25,
    d,C:\\Program Files\\Windows,0,2024-01-10 12:31:55,
    f,C:\\Program Files\\Windows\\picture.png,123456,2020-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\melody.mp3,0,2019-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\1script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\2script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\3script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\4script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\5script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\6script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\7script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\8script.bat,10000,2023-08-11 11:11:11,
    f,C:\\Program Files\\Windows\\9script.bat,10000,2023-08-11 11:11:11,
    d,C:\\Program Files\\Windows\\System32,0,2020-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\System32\\cmd.exe,123456,2020-03-12 22:15:45,
    f,C:\\Program Files\\Windows\\System32\\notepad.exe,123456,2020-05-14 12:18:55,
    f,C:\\Program Files\\Windows\\System32\\calc.exe,123456,2022-05-14 12:19:35,
    f:D:\\runme.exe,123,2024-01-10 12:31:55,
    f:D:\\readme.txt,123456,2023-02-05 09:12:25,
    d:D:\\Windows,0,2024-01-10 12:31:55,
    f:D:\\Windows\\picture.png,123456,2020-03-12 12:31:55,
    f:D:\\Windows\\melody.mp3,0,2019-03-12 12:31:55,
    ";

const CSV_DATA_UNICODE: &str = "
    r,C:\\,10000,100000,SYSTEM,fixed
    r,D:\\,123,123456,USB Drive,removable
    d,C:\\Program Files,0,2024-01-10 12:00:00,
    f,C:\\Program Files\\cașchetă.exe,123,2024-01-10 12:31:55,
    f,C:\\Program Files\\Țambal.exe,123,2024-01-10 12:31:55,
    f,C:\\Program Files\\Într-un.exe,123,2024-01-10 12:31:55,
    ";

// #[test]
// fn test_while_developing() {
//     let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
//     App::new()
//         .log_file("debug.log", false)
//         .window(|| {
//             let mut w = window!("Test,a:c,w:60,h:15");
//             let p = GenericPathFinder::with_navigator(
//                 r#"C:\Program Files\"#,
//                 layout!("x:1,y:1,w:40"),
//                 pathfinder::Flags::None,
//                 fs::Navigator::new(),
//             );
//             //p.set_enabled(false);
//             w.add(p);
//             w.add(button!("test,x:1,y:3,w:6"));
//             w
//         })
//         .run()
//         .unwrap();
// }

#[cfg(target_os = "windows")]
#[test]
fn check_display_out_of_focus() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0x30CF64266AE3901)
        Keyboard.Press(Tab)
        Screen.Paint('After Focus on control')
        Screen.Assert(0x4DE8E80C248B41E0)
        Keyboard.TypeText('W')
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('Selected Windows folder')
        Screen.Assert(0x19156F9829B5EE07)
        Keyboard.Press(Tab)
        Screen.Paint('Windows folder out of focus')
        Screen.Assert(0xAD1DF8ADAB3DA0B2)
        Keyboard.Press(Tab)
        Keyboard.TypeText('\\S')
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('Selected System32 folder')
        Screen.Assert(0xEC4AB50225FA43DF)
        Keyboard.Press(Tab)
        Screen.Paint('Out of focus System32')
        Screen.Assert(0xEC9D919B63523643)
        Keyboard.Press(Tab)
        Keyboard.TypeText('\\')
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('After Selecting cmd.exe')
        Screen.Assert(0x8BAD279C7FDC5DBA)
        Keyboard.Press(Tab)
        Screen.Paint('Out of focus cmd.exe')
        Screen.Assert(0x44EF2500D0F0F67B)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w.add(button!("test,x:1,y:3,w:6"));
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_suggestion_box_navigation() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Keyboard.TypeText('W')
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('Selected Windows folder')
        Screen.Assert(0x32A633F34E3C3E6)
        Keyboard.TypeText('\\')
        Keyboard.Press(Down)
        Screen.Paint('After scrolling down 1 position in Windows folder')
        Screen.Assert(0x8DB1A80682BC6DDA)
        Keyboard.Press(Down, 6)
        Screen.Paint('After scrolling down 6 positions in Windows folder')
        Screen.Assert(0x8C830A815CAADE05)
        Keyboard.Press(Down, 10)
        Screen.Paint('After scrolling down to last posistion in Windows folder(tried some extra scrolling)')
        Screen.Assert(0x55010DC8BEFC2295)
        Keyboard.Press(Enter)
        Screen.Paint('Selected System32 folder')
        Screen.Assert(0x73883FF79A85162E)
        Keyboard.TypeText('\\')
        Keyboard.Press(Down, 6)
        Screen.Paint('After scrolling down 6 positions in system32 folder')
        Screen.Assert(0xEEB27ECF560D30DA)
        Keyboard.Press(Enter)
        Screen.Paint('Selected calc.exe')
        Screen.Assert(0xE63D49EF994D5EE8)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_suggestion_box_top_navigation() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0x19EF566F050504B1)
        Keyboard.TypeText('W')
        Keyboard.Press(Up)
        Keyboard.Press(Enter)
        Screen.Paint('Selected Windows folder')
        Screen.Assert(0x627F3F320AF29A46)
        Keyboard.TypeText('\\')
        Keyboard.Press(Up)
        Screen.Paint('After scrolling up 1 position in Windows folder')
        Screen.Assert(0x1AF2DB0C4EEA0AD0)
        Keyboard.Press(Up, 6)
        Screen.Paint('After scrolling up 6 positions in Windows folder')
        Screen.Assert(0xED6AC6635BF5A82F)
        Keyboard.Press(Up, 10)
        Screen.Paint('After scrolling up to last posistion in Windows folder(tried some extra scrolling)')
        Screen.Assert(0xB222EDCA2054BE9F)
        Keyboard.Press(Enter)
        Screen.Paint('Selected System32 folder')
        Screen.Assert(0xCA1419927C8D3C0E)
        Keyboard.TypeText('\\')
        Keyboard.Press(Up, 6)
        Screen.Paint('After scrolling up 6 positions in system32 folder')
        Screen.Assert(0x56EB8ED8FE370968)
        Keyboard.Press(Enter)
        Screen.Paint('Selected calc.exe')
        Screen.Assert(0xB1EB01FFE3998E28)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:10");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:5,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_case_sensitive() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Keyboard.TypeText('w')
        Screen.Paint('No suggestion should appear because Windows starts with capital letter')
        Screen.Assert(0xD608AC36C2B2E322)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_case_insensitive() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Keyboard.TypeText('w')
        Screen.Paint('Suggestion Windows should appear even though w was inserted')
        Screen.Assert(0x6D0B14A9ADEA92B5)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::None, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_readonly_flag() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Keyboard.TypeText('w')
        Screen.Paint('After trying to write text')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Keyboard.Press(Backspace)
        Screen.Paint('After trying to delete text with backspace')
        Screen.Assert(0xF4B84D62A7A75EB9)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::ReadOnly, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_select_all() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('After Ctrl+A')
        Screen.Assert(0x78BD3BFA11A509BE)
        Keyboard.Press(Left)
        Screen.Paint('Pressed left arrow to deselect all')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Mouse.DoubleClick(30,5,left)
        Screen.Paint('Double clicked for selecting all')
        Screen.Assert(0x78BD3BFA11A509BE)
        Mouse.Click(30,5,left)
        Screen.Paint('Clicked for deselecting all')
        Screen.Assert(0xF4B84D62A7A75EB9)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_click_move_cursor() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
        Mouse.Click(20,5,left)
        Screen.Paint('Clicked inside text')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(20,5)
        Mouse.Click(13,5,left)
        Screen.Paint('Clicked at start of text')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(13,5)
        Mouse.Click(30,5,left)
        Screen.Paint('Clicked at end of text')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
        Mouse.Click(11,5,left)
        Screen.Paint('Clicked outside of text to the left')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
        Mouse.Click(35,5,left)
        Screen.Paint('Clicked outside of text to the right')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
        Mouse.Click(15,4,left)
        Screen.Paint('Clicked outside of text to the top')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
        Mouse.Click(15,6,left)
        Screen.Paint('Clicked outside of text to the bottom')
        Screen.Assert(0xF4B84D62A7A75EB9)
        Cursor.Assert(30,5)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files\"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_mouse_hover() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0xEC9D919B63523643)
        Mouse.Move(20,5)
        Screen.Paint('Mouse hover when out of focus')
        Screen.Assert(0xB2898339EE3B49F3)
        Keyboard.Press(Tab)
        Screen.Paint('Mouse hover when in focus')
        Screen.Assert(0xEC4AB50225FA43DF)
        Mouse.Move(20,7)
        Screen.Paint('Mouse not over when in focus')
        Screen.Assert(0xEC4AB50225FA43DF)
        Mouse.Move(20,5)
        Keyboard.Press(Tab)
        Screen.Paint('Mouse hover when out of focus')
        Screen.Assert(0xB2898339EE3B49F3)
        Mouse.Move(20,7)
        Screen.Paint('Mouse not over when out of focus')
        Screen.Assert(0xEC9D919B63523643)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(
            r#"C:\Program Files\Windows\System32"#,
            layout!("x:1,y:1,w:40"),
            pathfinder::Flags::CaseSensitive,
            nav,
        );
        w.add(p);
        w.add(button!("test,x:1,y:3,w:6"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_select_and_clipboard() {
    let nav = NavSimulator::with_csv(CSV_DATA, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0x73883FF79A85162E)
        Mouse.Drag(15,5,29,5)
        Screen.Paint('After Mouse select Program Files')
        Screen.Assert(0x996E1BBDDE69F18A)
        Keyboard.Press(Ctrl+X)
        Screen.Paint('After Ctrl+X (Cut)')
        Screen.Assert(0x84BD994B0080D697)
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+V)
        Screen.Paint('After Paste Program Files at end')
        Screen.Assert(0x4D712C6B5A0B8DCE)
        Mouse.Drag(15,5,23,5)
        Screen.Paint('After Mouse select Windows')
        Screen.Assert(0xAD80728B963D302)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+V)
        Screen.Paint('After Paste Windows at end')
        Screen.Assert(0x8702BC116CD2B48B)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(
            r#"C:\Program Files\Windows\System32"#,
            layout!("x:1,y:1,w:40"),
            pathfinder::Flags::CaseSensitive,
            nav,
        );
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_pathfinder_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0x4AF15626C9A556A5)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let _ = pathfinder!(" x: 1, y:1, path: 'C:\\Program Files', w:40");
        w.add(button!("test,x:1,y:3,w:6"));
        w
    }).run().unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn check_pathfinder_unicode() {
    let nav = NavSimulator::with_csv(CSV_DATA_UNICODE, true, "C:\\");
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial')
        Screen.Assert(0x64293773A3AA0A2D)
        Keyboard.TypeText('\\')
        Screen.Paint('List Unicode containing files')
        Screen.Assert(0xD4D18B655E2A98C7)
    ";
    App::new().size(Size::new(80, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:60,h:15");
        let p = GenericPathFinder::with_navigator(r#"C:\Program Files"#, layout!("x:1,y:1,w:40"), pathfinder::Flags::CaseSensitive, nav);
        w.add(p);
        w
    }).run().unwrap();
}