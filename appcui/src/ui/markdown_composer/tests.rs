use crate::prelude::*;
use crate::ui::markdown_composer::{Flags, ListFlags, MarkdownComposer};

#[test]
fn check_creation() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('empty composer, plain text, text with markdown')
        Screen.Assert(0x7EA296B6B9140808)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:0,y:0,w:58,h:13");
            w.add(MarkdownComposer::new(layout!("x:1,y:0,w:54,h:3"), Flags::None));
            w.add(MarkdownComposer::from("plain text", layout!("x:1,y:3,w:54,h:3"), Flags::None));
            w.add(MarkdownComposer::from(
                "**bold** _italic_ `code`\n- item\n> quote",
                layout!("x:1,y:6,w:54,h:4"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_creation_procmacro() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('controls built through the markdown_composer! macro')
        Screen.Assert(0x9ED51285EAB3B66)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:0,y:0,w:58,h:13");
            w.add(markdown_composer!("x:1,y:0,w:54,h:2"));
            w.add(markdown_composer!("'**first**',x:1,y:2,w:54,h:2"));
            w.add(markdown_composer!("text:'**second**',x:1,y:4,w:54,h:2,flags:ShowMarkers"));
            w.add(markdown_composer!("content:'third',x:1,y:6,w:54,h:2,flags:ReadOnly|Emoticons"));
            w.add(markdown_composer!(
                "'with lists',x:1,y:8,w:54,h:2,emoji:':',
             lists:[{'@',items:['Ana','Bob'],flags:RemoveTrigger},{trigger:'#',values:[{bug,'🐛'},{todo,'📝'}]}]"
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_setters_and_getters() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('after the setters ran')
        Screen.Assert(0x8BE2225B43F34BF2)
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:0,y:0,w:58,h:11");

            let mut mc = MarkdownComposer::new(layout!("x:1,y:0,w:54,h:3"), Flags::None);
            assert_eq!(mc.text(), "");
            assert!(mc.flags() == Flags::None);
            assert!(!mc.show_markers());
            assert!(!mc.is_read_only());
            assert!(!mc.emoticons_enabled());
            assert_eq!(mc.cursor_offset(), 0);
            assert_eq!(mc.selected_text(), None);

            mc.set_text("**Hi** there\r\nsecond\rthird");
            assert_eq!(mc.text(), "**Hi** there\nsecond\nthird");
            assert_eq!(mc.cursor_offset(), 0);

            mc.set_show_markers(true);
            assert!(mc.show_markers());
            mc.set_show_markers(true);
            assert!(mc.show_markers());
            mc.set_read_only(true);
            assert!(mc.is_read_only());
            mc.set_emoticons_enabled(true);
            assert!(mc.emoticons_enabled());
            assert!(mc.flags() == Flags::ShowMarkers | Flags::ReadOnly | Flags::Emoticons);

            mc.set_show_markers(false);
            mc.set_read_only(false);
            mc.set_emoticons_enabled(false);
            assert!(mc.flags() == Flags::None);
            w.add(mc);

            let mut mc = MarkdownComposer::from("ab ăî 😀", layout!("x:1,y:3,w:54,h:2"), Flags::ShowMarkers | Flags::ReadOnly);
            assert!(mc.flags() == Flags::ShowMarkers | Flags::ReadOnly);
            mc.set_cursor_offset(1000);
            assert_eq!(mc.cursor_offset(), 12);
            mc.set_cursor_offset(4);
            assert_eq!(mc.cursor_offset(), 3);
            mc.set_cursor_offset(6);
            assert_eq!(mc.cursor_offset(), 5);
            mc.set_cursor_offset(9);
            assert_eq!(mc.cursor_offset(), 8);

            mc.select_all();
            assert_eq!(mc.selected_text(), Some("ab ăî 😀"));
            assert_eq!(mc.cursor_offset(), 12);
            mc.clear_selection();
            assert_eq!(mc.selected_text(), None);
            assert_eq!(mc.cursor_offset(), 12);
            w.add(mc);

            let mut mc = MarkdownComposer::new(layout!("x:1,y:5,w:54,h:2"), Flags::None);
            mc.select_all();
            assert_eq!(mc.selected_text(), None);
            assert!(mc.list('@').is_none());
            mc.add_list('@', &["Ana", "Bob"], ListFlags::None);
            assert_eq!(mc.list('@').unwrap().items(), ["Ana".to_string(), "Bob".to_string()]);
            mc.add_list('@', &["Carl"], ListFlags::RemoveTrigger);
            assert_eq!(mc.list('@').unwrap().items(), ["Carl".to_string()]);
            mc.add_list_with_values('#', &[("bug", "🐛")], ListFlags::None);
            assert_eq!(mc.list('#').unwrap().items(), ["bug".to_string()]);
            mc.add_emoji_list(':');
            assert!(mc.list(':').map(|list| list.len()).unwrap_or(0) > 100);
            assert!(mc.remove_list('#'));
            assert!(!mc.remove_list('#'));
            assert!(mc.list('#').is_none());
            w.add(mc);

            let mc = MarkdownComposer::new(layout!("x:1,y:7,w:54,h:2"), Flags::None)
                .with_list('@', &["Ana"], ListFlags::None)
                .with_list_values('#', &[("todo", "📝")], ListFlags::RemoveTrigger)
                .with_emoji_list(':');
            assert_eq!(mc.list('@').unwrap().items(), ["Ana".to_string()]);
            assert_eq!(mc.list('#').unwrap().items(), ["todo".to_string()]);
            assert!(mc.list(':').is_some());
            w.add(mc);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_write_text() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('empty composer, cursor on the first cell')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
        Keyboard.TypeText('Hello world')
        Paint('Hello world')
        Screen.Assert(0x319FCD6A037F39D0)
        Cursor.Assert(13,2)
        Keyboard.Press(Enter)
        Keyboard.TypeText('second')
        Paint('second line')
        Screen.Assert(0x9A5CD32DFED9620)
        Cursor.Assert(8,3)
        Keyboard.TypeText('ăî 😀')
        Paint('unicode text, the emoji takes two columns')
        Screen.Assert(0xF5023CD7ED43E365)
        Cursor.Assert(13,3)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_write_markdown() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('**bold** and _italic_')
        Paint('markers are hidden while typing')
        Screen.Assert(0x1FD3B6D8FE065F74)
        Cursor.Assert(17,2)
        Keyboard.Press(Enter)
        Keyboard.TypeText('- item')
        Paint('bullet on the second line')
        Screen.Assert(0xEF65AD253966A7BD)
        Cursor.Assert(8,3)
        Keyboard.Press(Enter)
        Keyboard.TypeText('> quote')
        Paint('quote on the third line')
        Screen.Assert(0xA38BB7106AE370AD)
        Cursor.Assert(9,4)
        Keyboard.Press(Enter)
        Keyboard.TypeText('`code` https://a.ro')
        Paint('inline code and a link')
        Screen.Assert(0xDA051C0F15DA1B0F)
        Cursor.Assert(19,5)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_backspace_and_delete() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('Hello big world, cursor at the start')
        Screen.Assert(0x2AB3839C07A3B9DC)
        Cursor.Assert(2,2)
        Keyboard.Press(Delete)
        Paint('ello big world')
        Screen.Assert(0xD3C96691683C0664)
        Cursor.Assert(2,2)
        Keyboard.Press(Backspace)
        Paint('backspace at the start, nothing changes')
        Screen.Assert(0xD3C96691683C0664)
        Cursor.Assert(2,2)
        Keyboard.Press(End)
        Keyboard.Press(Backspace)
        Paint('ello big worl')
        Screen.Assert(0x5AAD8CE5969C7D70)
        Cursor.Assert(15,2)
        Keyboard.Press(Delete)
        Paint('delete at the end, nothing changes')
        Screen.Assert(0x5AAD8CE5969C7D70)
        Cursor.Assert(15,2)
        Keyboard.Press(Home)
        Keyboard.Press(Shift+Right,4)
        Keyboard.Press(Delete)
        Paint('ello selected and deleted, the space stays: _big worl')
        Screen.Assert(0xDA9AD7D9BC6DE136)
        Cursor.Assert(2,2)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Backspace)
        Paint('everything deleted')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from("Hello big world", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_delete_words() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('unu doi trei patru')
        Screen.Assert(0xC4858DF21FA02624)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Delete)
        Paint('first word deleted: doi trei patru')
        Screen.Assert(0x5777FEA525C5EF36)
        Cursor.Assert(2,2)
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+Backspace)
        Paint('last word deleted: doi trei')
        Screen.Assert(0x70C7C3832ABC4488)
        Cursor.Assert(11,2)
        Keyboard.Press(Ctrl+Backspace)
        Paint('trei deleted: doi')
        Screen.Assert(0xA298BD983E24589E)
        Cursor.Assert(6,2)
        Keyboard.TypeText('abc def')
        Keyboard.Press(Shift+Left,3)
        Keyboard.Press(Ctrl+Backspace)
        Paint('selection deleted instead of the word: doi abc')
        Screen.Assert(0xBA188AAC7BB3525E)
        Cursor.Assert(10,2)
        Keyboard.Press(Home)
        Keyboard.Press(Ctrl+Delete,5)
        Paint('everything deleted, extra presses do nothing')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Backspace)
        Paint('still empty')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from(
                "unu doi trei patru",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_move_left_right_home_end() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('cursor at the start')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(2,2)
        Keyboard.Press(Right)
        Paint('after a, the hidden markers are skipped')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(3,2)
        Keyboard.Press(Right,2)
        Paint('after the space')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(5,2)
        Keyboard.Press(End)
        Paint('end of the first line')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(7,2)
        Keyboard.Press(Right)
        Paint('start of the second line')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(2,3)
        Keyboard.Press(Right,2)
        Paint('after the emoji')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(5,3)
        Keyboard.Press(Left)
        Paint('before the emoji')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(3,3)
        Keyboard.Press(Home)
        Keyboard.Press(Left)
        Paint('back at the end of the first line')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(7,2)
        Keyboard.Press(Home)
        Keyboard.Press(Left)
        Paint('left at the start, nothing changes')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+End)
        Paint('end of the text')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(6,3)
        Keyboard.Press(Right)
        Paint('right at the end, nothing changes')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(6,3)
        Keyboard.Press(Ctrl+Home)
        Paint('start of the text')
        Screen.Assert(0xAEEE82EA505AF9EA)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from("**ab** cd\nx😀y", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_move_up_down() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.Press(End)
        Paint('end of the long first line')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(15,2)
        Keyboard.Press(Down)
        Paint('the short second line, cursor at its end')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(4,3)
        Keyboard.Press(Down)
        Paint('third line, back on the remembered column')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(15,4)
        Keyboard.Press(Down)
        Paint('down on the last line')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(16,4)
        Keyboard.Press(Up,2)
        Paint('back on the first line, on the remembered column')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(15,2)
        Keyboard.Press(Up)
        Paint('up on the first line, nothing changes')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(15,2)
        Keyboard.Press(Left,4)
        Keyboard.Press(Down,2)
        Paint('moving left forgets the old column, the new one is used')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(11,4)
        Keyboard.Press(Ctrl+Home)
        Keyboard.Press(Shift+Down,2)
        Paint('shift down selects two lines')
        Screen.Assert(0xDA92FB54BCF3712A)
        Cursor.Assert(2,4)
        Keyboard.Press(Shift+Up)
        Paint('shift up shrinks the selection back to one line')
        Screen.Assert(0x35C813E33104D586)
        Cursor.Assert(2,3)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Shift+Home)
        Paint('shift home brings the selection back to the start of the line')
        Screen.Assert(0x35C813E33104D586)
        Cursor.Assert(2,3)
        Keyboard.Press(Shift+PageDown)
        Paint('shift page down selects until the last line')
        Screen.Assert(0xDA92FB54BCF3712A)
        Cursor.Assert(2,4)
        Keyboard.Press(Shift+PageUp)
        Paint('shift page up comes back over the anchor, the selection is empty again')
        Screen.Assert(0x3747D5EE36A2FD11)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Ctrl+Shift+Home)
        Paint('ctrl shift home selects the whole text backwards')
        Screen.Assert(0x1C9358996610DDFA)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Home)
        Keyboard.Press(Ctrl+Shift+End)
        Paint('ctrl shift end selects the whole text forwards')
        Screen.Assert(0x1C9358996610DDFA)
        Cursor.Assert(16,4)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from(
                "long line one\nab\nlast line here",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_move_words() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.Press(Ctrl+Right)
        Paint('before doi')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(6,2)
        Keyboard.Press(Ctrl+Right)
        Paint('before trei, both spaces skipped')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(11,2)
        Keyboard.Press(Ctrl+Right)
        Paint('end of the first line, stops before the new line')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(15,2)
        Keyboard.Press(Ctrl+Right)
        Paint('start of the second line')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(2,3)
        Keyboard.Press(Ctrl+Right,2)
        Paint('end of the text, extra press does nothing')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(7,3)
        Keyboard.Press(Ctrl+Left)
        Paint('before patru')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(2,3)
        Keyboard.Press(Ctrl+Left)
        Paint('before trei')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(11,2)
        Keyboard.Press(Ctrl+Left,3)
        Paint('start of the text, extra press does nothing')
        Screen.Assert(0x2AE1FA805DA4B8DC)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from(
                "unu doi  trei\npatru",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_select_and_copy() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.Press(Shift+Right,5)
        Keyboard.Press(Ctrl+C)
        Paint('Hello selected')
        Screen.Assert(0x403049493280A08B)
        Cursor.Assert(7,2)
        Clipboard.Assert('Hello')
        Keyboard.Press(Ctrl+Shift+Right,2)
        Keyboard.Press(Ctrl+Insert)
        Paint('selection extended by two words')
        Screen.Assert(0xD8236D55ECA0CAAC)
        Cursor.Assert(12,2)
        Clipboard.Assert('Hello big ')
        Keyboard.Press(Shift+End)
        Keyboard.Press(Ctrl+C)
        Paint('whole line selected')
        Screen.Assert(0x65D1DBA45DA36B5B)
        Cursor.Assert(17,2)
        Clipboard.Assert('Hello big world')
        Keyboard.Press(Ctrl+Shift+Left)
        Keyboard.Press(Ctrl+C)
        Paint('selection shrunk back before world')
        Screen.Assert(0xD8236D55ECA0CAAC)
        Cursor.Assert(12,2)
        Clipboard.Assert('Hello big ')
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+Shift+Left)
        Keyboard.Press(Ctrl+C)
        Paint('only world selected')
        Screen.Assert(0x157DA7E4532C6E0B)
        Cursor.Assert(12,2)
        Clipboard.Assert('world')
        Keyboard.Press(Right)
        Keyboard.Press(Ctrl+C)
        Paint('right with a selection goes to its end, the clipboard keeps the old text')
        Screen.Assert(0x2AB3839C07A3B9DC)
        Cursor.Assert(17,2)
        Clipboard.Assert('world')
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Paint('everything selected')
        Screen.Assert(0x65D1DBA45DA36B5B)
        Cursor.Assert(17,2)
        Clipboard.Assert('Hello big world')
        Keyboard.Press(Left)
        Paint('left with a selection goes to its start')
        Screen.Assert(0x2AB3839C07A3B9DC)
        Cursor.Assert(2,2)
        Keyboard.Press(Shift+Right,5)
        Keyboard.Press(Shift+Left)
        Keyboard.Press(Ctrl+C)
        Paint('shift keeps selecting, Hell selected')
        Screen.Assert(0xB049F13739DA74F8)
        Cursor.Assert(6,2)
        Clipboard.Assert('Hell')
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from("Hello big world", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_cut_and_paste() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.Press(Shift+Right,6)
        Keyboard.Press(Ctrl+X)
        Paint('Hello cut: big world')
        Screen.Assert(0xC79CFDEDD311EDA)
        Cursor.Assert(2,2)
        Clipboard.Assert('Hello ')
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+V)
        Paint('pasted at the end: big worldHello')
        Screen.Assert(0x32B633C5C4D3DDDC)
        Cursor.Assert(17,2)
        Clipboard.SetText('X')
        Keyboard.Press(Shift+Insert)
        Paint('pasted again: big worldHello X')
        Screen.Assert(0x3347C2A509A0E74)
        Cursor.Assert(18,2)
        Keyboard.Press(Home)
        Keyboard.Press(Shift+Right,3)
        Keyboard.Press(Ctrl+V)
        Paint('paste replaces the selection: X worldHello X')
        Screen.Assert(0xCA110D0684019230)
        Cursor.Assert(3,2)
        Keyboard.Press(Ctrl+X)
        Paint('cut without selection does nothing')
        Screen.Assert(0xCA110D0684019230)
        Cursor.Assert(3,2)
        Clipboard.Assert('X')
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Shift+Delete)
        Paint('everything cut')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
        Clipboard.Assert('X worldHello X')
        Clipboard.Clear()
        Keyboard.Press(Ctrl+V)
        Paint('empty clipboard, nothing pasted')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(MarkdownComposer::from("Hello big world", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_scroll_page_and_wrap() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('the first line wraps on two rows, rows 1 to 7 visible')
        Screen.Assert(0x7FB3869A519C63FB)
        Cursor.Assert(1,1)
        Keyboard.Press(PageDown)
        Paint('cursor moved one page down, the view follows it')
        Screen.Assert(0x28F6D13A7B084A0)
        Cursor.Assert(1,8)
        Keyboard.Press(PageDown)
        Paint('second page down')
        Screen.Assert(0x72C28475C2FB90F3)
        Cursor.Assert(1,8)
        Keyboard.Press(PageUp)
        Paint('one page up')
        Screen.Assert(0xD42ADA9DFB4E01C4)
        Cursor.Assert(1,1)
        Keyboard.Press(Ctrl+Down,2)
        Paint('view scrolled two rows, the cursor stays on its line')
        Screen.Assert(0x29837D56D3B5841C)
        Cursor.Assert(hidden)
        Keyboard.Press(Ctrl+Up)
        Paint('view scrolled back one row')
        Screen.Assert(0x72C28475C2FB90F3)
        Cursor.Assert(hidden)
        Keyboard.Press(Ctrl+PageDown)
        Paint('view scrolled one page down')
        Screen.Assert(0xDC9EE3814C90CFDD)
        Cursor.Assert(hidden)
        Keyboard.Press(Ctrl+PageUp)
        Paint('view scrolled one page up')
        Screen.Assert(0x72C28475C2FB90F3)
        Cursor.Assert(hidden)
        Mouse.Scroll(10,4,down,1)
        Paint('wheel down scrolls three rows')
        Screen.Assert(0xFE22B3923D1003EC)
        Cursor.Assert(hidden)
        Mouse.Scroll(10,4,up,1)
        Paint('wheel up scrolls back')
        Screen.Assert(0x72C28475C2FB90F3)
        Cursor.Assert(hidden)
        Keyboard.Press(Ctrl+End)
        Paint('end of the text, last rows visible')
        Screen.Assert(0x859FDD8AE2866487)
        Cursor.Assert(8,8)
        Mouse.Scroll(10,4,down,5)
        Paint('wheel past the end, nothing more to scroll')
        Screen.Assert(0x859FDD8AE2866487)
        Cursor.Assert(8,8)
        Keyboard.Press(Ctrl+Home)
        Paint('back at the start')
        Screen.Assert(0x7FB3869A519C63FB)
        Cursor.Assert(1,1)
        Mouse.Scroll(10,4,up,5)
        Paint('wheel past the start, nothing more to scroll')
        Screen.Assert(0x7FB3869A519C63FB)
        Cursor.Assert(1,1)
        Terminal.Resize(24,10)
        Paint('narrower terminal, the text wraps on more rows')
        Screen.Assert(0xC1F90A8018AC7712)
        Cursor.Assert(1,1)
        Terminal.Resize(60,10)
        Paint('wider terminal, the first line fits on one row')
        Screen.Assert(0xAC89505108110035)
        Cursor.Assert(1,1)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:100%,h:100%");
        w.add(MarkdownComposer::from(
            "one two three four five six seven eight nine\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\nline 11\nline 12\nline 13\nline 14\nline 15\nline 16\nline 17\nline 18\nline 19\nline 20\nline 21\nline 22\nline 23\nline 24\nline 25\nline 26\nline 27\nline 28\nline 29\nline 30",
            layout!("x:0,y:0,w:100%,h:100%"),
            Flags::None,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Mouse.Click(4,1,left)
        Paint('click inside the bold word, cursor between the two l letters')
        Screen.Assert(0x8DBD670253641493)
        Cursor.Assert(4,1)
        Mouse.Click(30,2,left)
        Paint('click after the end of the second line, cursor at its end')
        Screen.Assert(0x8DBD670253641493)
        Cursor.Assert(17,2)
        Mouse.DoubleClick(8,1,left)
        Keyboard.Press(Ctrl+C)
        Paint('double click selects the word big')
        Screen.Assert(0x808897BB11B32738)
        Clipboard.Assert('big')
        Mouse.Drag(1,1,6,1)
        Keyboard.Press(Ctrl+C)
        Paint('drag selects Hello, the copy gets both bold markers')
        Screen.Assert(0x38E1A15E24DF487C)
        Clipboard.Assert('**Hello**')
        Mouse.Drag(2,1,4,1)
        Keyboard.Press(Ctrl+C)
        Paint('part of the bold word selected, the copy is still valid markdown')
        Screen.Assert(0x79B5D845D0A5DB43)
        Clipboard.Assert('**el**')
        Mouse.Drag(1,2,1,9)
        Paint('drag below the control scrolls the text')
        Screen.Assert(0xD081B9D01D790D1C)
        Keyboard.Press(Ctrl+C)
        Mouse.Click(2,1,left)
        Paint('a click clears the selection')
        Screen.Assert(0x64DF1C8D0ACD44F4)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:0,y:0,w:100%,h:100%");
            w.add(MarkdownComposer::from(
                "**Hello** big world\nsecond line here\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\nline 11\nline 12",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_selection_with_hidden_markers() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Mouse.Drag(1,1,6,1)
        Keyboard.Press(Ctrl+X)
        Paint('Hello cut, no bold marker is left behind')
        Screen.Assert(0xE67596E0BFD04112)
        Cursor.Assert(1,1)
        Clipboard.Assert('**Hello**')
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert(' big **world**')
        Keyboard.Press(End)
        Keyboard.Press(Shift+Left,2)
        Keyboard.Press(Backspace)
        Paint('ld deleted from the bold word, the word stays bold')
        Screen.Assert(0xEA9DB96236E8B82A)
        Cursor.Assert(9,1)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert(' big **wor**')
        Keyboard.Press(End)
        Keyboard.Press(Shift+Left,2)
        Keyboard.TypeText('X')
        Paint('typing over or keeps the new letter bold')
        Screen.Assert(0xA311CB9B3C9E6867)
        Cursor.Assert(8,1)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert(' big **wX**')
        Keyboard.Press(Home)
        Keyboard.Press(Right)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Delete)
        Paint('selection from normal text into the bold word deleted')
        Screen.Assert(0xE9F1EE53356CB4CC)
        Cursor.Assert(2,1)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert(' ')
    ";
    App::new()
        .size(Size::new(40, 6))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:0,y:0,w:100%,h:100%");
            w.add(MarkdownComposer::from(
                "**Hello** big **world**",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_code_blocks() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('code block framed on the left, raw markers on the right')
        Screen.Assert(0x279BA1291D8550A8)
        Cursor.Assert(2,2)
        Keyboard.Press(Down,2)
        Paint('cursor inside the code block')
        Screen.Assert(0x279BA1291D8550A8)
        Cursor.Assert(3,4)
        Keyboard.Press(End)
        Keyboard.TypeText(' // ok')
        Paint('typing inside the code block, the frame grows')
        Screen.Assert(0x4BFBEF3737A07B64)
        Cursor.Assert(19,4)
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:58,h:10");
            w.add(MarkdownComposer::from(
                "text `inline` end\n```\nlet x = 1;\nlet y;\n```\nafter",
                layout!("x:29,y:0,w:27,h:8"),
                Flags::ShowMarkers | Flags::ReadOnly,
            ));
            w.add(MarkdownComposer::from(
                "text `inline` end\n```\nlet x = 1;\nlet y;\n```\nafter",
                layout!("x:0,y:0,w:28,h:8"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_emoticons() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('a :B): b ::D: c :(: d')
        Paint('emoticons replaced while typing, the emoji list closed each time')
        Screen.Assert(0xC0A2530EDC58C984)
        Cursor.Assert(18,2)
        Keyboard.TypeText(' x:P: :nothing: `:P:`')
        Paint('glued to a letter, unknown code and inside code stay as text')
        Screen.Assert(0xE1B57E9ABEAB053D)
        Keyboard.TypeText(' :rocket: :SMILE:')
        Paint('emoji names between colons are replaced too, whatever the case')
        Screen.Assert(0xBE2FE09C571AD4D)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('a 😎 b 😀 c 🙁 d x:P: :nothing: `:P:` 🚀 😀')
        Keyboard.Press(Tab)
        Keyboard.TypeText(':B):')
        Paint('the second composer has no Emoticons flag, nothing is replaced')
        Screen.Assert(0xEAACC768B9238252)
        Cursor.Assert(6,5)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:58,h:8");
            w.add(MarkdownComposer::new(layout!("x:0,y:3,w:56,h:2"), Flags::None));
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:56,h:3"), Flags::Emoticons).with_emoji_list(':'));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_read_only() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('read only text')
        Screen.Assert(0xE2AC0047CBFD3D13)
        Cursor.Assert(2,2)
        Keyboard.TypeText('xyz @')
        Keyboard.Press(Enter)
        Keyboard.Press(Delete)
        Keyboard.Press(Ctrl+Delete)
        Clipboard.SetText('pasted')
        Keyboard.Press(Ctrl+V)
        Keyboard.Press(End)
        Keyboard.Press(Backspace)
        Keyboard.Press(Ctrl+Backspace)
        Paint('nothing was written, deleted or pasted, no list opened')
        Screen.Assert(0xE2AC0047CBFD3D13)
        Cursor.Assert(16,2)
        Keyboard.Press(Home)
        Keyboard.Press(Ctrl+Right)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Ctrl+X)
        Keyboard.Press(Ctrl+C)
        Paint('moving, selecting and copying still work, cut does not delete')
        Screen.Assert(0x10A3DB08305E39EC)
        Cursor.Assert(16,2)
        Clipboard.Assert('**only** text')
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('read **only** text')
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(
                MarkdownComposer::from("read **only** text", layout!("x:0,y:0,w:100%,h:100%"), Flags::ReadOnly).with_list(
                    '@',
                    &["Ana"],
                    ListFlags::None,
                ),
            );
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_events() {
    #[Window(events = MarkdownComposerEvents, internal = true)]
    struct MyWin {
        changes: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,x:1,y:1,w:38,h:6"),
                changes: 0,
            };
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::Emoticons));
            w
        }
    }
    impl MarkdownComposerEvents for MyWin {
        fn on_text_changed(&mut self, handle: Handle<MarkdownComposer>) -> EventProcessStatus {
            self.changes += 1;
            let len = self.control(handle).map(|mc| mc.text().len()).unwrap_or(0);
            let title = format!("changes={} len={}", self.changes, len);
            self.base.set_title(&title);
            EventProcessStatus::Processed
        }
        fn on_validate(&mut self, _handle: Handle<MarkdownComposer>, text: &str) -> EventProcessStatus {
            let title = format!("valid:{}", text.replace('\n', "|"));
            self.base.set_title(&title);
            EventProcessStatus::Processed
        }
    }
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('no event yet')
        Screen.Assert(0xDCC73EE08F41D1F8)
        Keyboard.TypeText('ab')
        Paint('title reads changes=2 len=2')
        Screen.Assert(0x817959E49C1ECBE1)
        Keyboard.Press(Left)
        Keyboard.Press(Right)
        Keyboard.Press(Home)
        Paint('moving the cursor raises no event, title unchanged')
        Screen.Assert(0x817959E49C1ECBE1)
        Keyboard.Press(Delete)
        Keyboard.Press(Enter)
        Paint('title reads changes=4 len=2')
        Screen.Assert(0xF36D7741ED582232)
        Cursor.Assert(2,3)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Delete)
        Keyboard.Press(Ctrl+Home)
        Keyboard.Press(Backspace)
        Paint('delete at the end and backspace at the start raise nothing')
        Screen.Assert(0xF36D7741ED582232)
        Cursor.Assert(2,2)
        Clipboard.SetText('xy')
        Keyboard.Press(Ctrl+V)
        Paint('paste raises one event, title reads changes=5 len=4')
        Screen.Assert(0x623D7E0F82607B50)
        Cursor.Assert(4,2)
        Keyboard.Press(Ctrl+Enter)
        Paint('title reads valid:xy|b')
        Screen.Assert(0xF6D2A75B3D2E52F7)
        Keyboard.Press(Ctrl+End)
        Keyboard.TypeText(' :B):')
        Paint('five keys and the emoticon replacement, title reads changes=11 len=9')
        Screen.Assert(0x55781D5504CEE58E)
        Cursor.Assert(6,3)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_list_popup_keyboard() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('hi @')
        Paint('list opened under the trigger, first item selected')
        Screen.Assert(0x97579348C1560750)
        Cursor.Assert(6,2)
        Keyboard.Press(Down)
        Paint('Bogdan selected')
        Screen.Assert(0x12FB9F24F6AFBA00)
        Keyboard.Press(Down,5)
        Paint('last item selected, the list scrolled')
        Screen.Assert(0xEB0485BA132F1E37)
        Keyboard.Press(PageUp,2)
        Paint('first item selected again')
        Screen.Assert(0x97579348C1560750)
        Keyboard.Press(PageDown)
        Paint('one page down, Elena selected')
        Screen.Assert(0x2397595B42C307A9)
        Keyboard.Press(PageUp)
        Keyboard.Press(Up)
        Paint('back on Ana, up on the first item does nothing')
        Screen.Assert(0x97579348C1560750)
        Keyboard.TypeText('ri')
        Paint('filtered by ri, only Cristina, Florin and Gabriel left')
        Screen.Assert(0xBA5840F04565F41)
        Cursor.Assert(8,2)
        Keyboard.Press(Backspace,2)
        Keyboard.TypeText('aN')
        Paint('filter ignores the case, Ana, Bogdan and Dan left')
        Screen.Assert(0x85C4A3AD8355F89E)
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Paint('Enter inserted @Bogdan, the list is closed')
        Screen.Assert(0x5557EFF21F25C78)
        Cursor.Assert(12,2)
        Keyboard.TypeText(' @b')
        Keyboard.Press(Tab)
        Paint('Tab inserts as well')
        Screen.Assert(0xAA7D899FB2DAE555)
        Cursor.Assert(20,2)
        Keyboard.TypeText(' @c')
        Keyboard.Press(Home)
        Paint('Home closes the list and moves the cursor, the typed text stays')
        Screen.Assert(0x26D9C492F1A09B36)
        Cursor.Assert(2,2)
        Keyboard.Press(End)
        Cursor.Assert(23,2)
        Keyboard.TypeText(' @d')
        Keyboard.Press(Right)
        Paint('Right closes the list without inserting anything')
        Screen.Assert(0x3E9D6A881C067E7A)
        Cursor.Assert(26,2)
        Keyboard.TypeText(' @e')
        Keyboard.Press(Escape)
        Paint('Escape closes the list and keeps the typed text')
        Screen.Assert(0x523B171681F590A3)
        Keyboard.TypeText(' @zz')
        Paint('no match, the list closes by itself')
        Screen.Assert(0x952411808273E9A3)
        Keyboard.TypeText(' @d')
        Keyboard.Press(Backspace)
        Paint('the filter is empty again, the whole list is back')
        Screen.Assert(0xD538C6BAF0B18DE6)
        Keyboard.Press(Backspace)
        Paint('the trigger was deleted, the list is closed')
        Screen.Assert(0x952411808273E9A3)
        Keyboard.TypeText('a@')
        Paint('a trigger glued to a letter does not open the list')
        Screen.Assert(0xFDF20C4445C9DF56)
        Keyboard.TypeText(' #r')
        Keyboard.Press(Enter)
        Paint('the # list removes its trigger, only red is inserted')
        Screen.Assert(0x1655148424E69105)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('hi @Bogdan @Bogdan @c @d @e @zz a@ red')
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:58,h:10");
            w.add(
                MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None)
                    .with_list('@', &["Ana", "Bogdan", "Cristina", "Dan", "Elena", "Florin", "Gabriel"], ListFlags::None)
                    .with_list('#', &["red", "green", "blue"], ListFlags::RemoveTrigger),
            );
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_list_popup_values_emoji_and_procmacro() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('#')
        Paint('values list, each value shown before its name')
        Screen.Assert(0x97F590CAF1597FB9)
        Keyboard.TypeText('t')
        Keyboard.Press(Enter)
        Paint('the value of todo was inserted, the trigger is kept')
        Screen.Assert(0x5D383BD6FEF7E3EB)
        Cursor.Assert(5,2)
        Keyboard.TypeText(' :pizz')
        Paint('emoji list filtered by pizz')
        Screen.Assert(0x7DDF83320CC1671D)
        Keyboard.Press(Enter)
        Keyboard.TypeText(' @b')
        Keyboard.Press(Enter)
        Paint('pizza emoji and Bob inserted, both triggers removed')
        Screen.Assert(0x3189E2F6FD959939)
        Cursor.Assert(12,2)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('#📝 🍕 Bob')
    ";
    App::new()
        .size(Size::new(40, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:10");
            w.add(markdown_composer!(
                "x:0,y:0,w:100%,h:100%,emoji:':',
             lists:[{'@',items:['Ana','Bob'],flags:RemoveTrigger},{trigger:'#',values:[{bug,'🐛'},{todo,'📝'},{done,'✅'}]}]"
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_list_popup_mouse() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('@')
        Paint('list opened, Ana selected')
        Screen.Assert(0xDAB133B7F100944D)
        Mouse.Move(5,6)
        Paint('hovering Cristina selects it')
        Screen.Assert(0x6F2C2F989D24129D)
        Mouse.Scroll(5,6,down,1)
        Paint('wheel down selects Dan')
        Screen.Assert(0x1CED26CEA2A684CD)
        Mouse.Scroll(5,6,up,2)
        Paint('wheel up twice selects Bogdan')
        Screen.Assert(0xE89B884FCF409A2D)
        Keyboard.Press(Enter)
        Paint('Enter inserts the item chosen with the mouse, Bogdan')
        Screen.Assert(0x5400D7C553020D55)
        Cursor.Assert(9,2)
        Keyboard.TypeText(' @')
        Mouse.Click(12,4,left)
        Paint('clicking Ana inserts it')
        Screen.Assert(0x6BD7F55B5FF71BEF)
        Cursor.Assert(14,2)
        Keyboard.TypeText(' @')
        Mouse.Click(40,3,left)
        Paint('a click in the text outside the list closes it and moves the cursor')
        Screen.Assert(0x46F8F4A53D43A28F)
        Cursor.Assert(16,2)
        Keyboard.TypeText(' @')
        Mouse.Click(5,9,left)
        Paint('focus moved to the second composer, the list is closed')
        Screen.Assert(0x95B5C0908F1AA7AF)
        Cursor.Assert(2,9)
        Mouse.Click(5,2,left)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('@Bogdan @Ana @ @')
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:58,h:10");
            w.add(MarkdownComposer::new(layout!("x:0,y:7,w:56,h:1"), Flags::None));
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:56,h:7"), Flags::None).with_list(
                '@',
                &["Ana", "Bogdan", "Cristina", "Dan", "Elena"],
                ListFlags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_list_popup_outside_the_window_below() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('one')
        Keyboard.Press(Enter)
        Keyboard.TypeText('two @')
        Paint('the composer is taller than the window, the list opens below the window')
        Screen.Assert(0x42D160E3AAD38289)
        Cursor.Assert(7,3)
        Keyboard.TypeText('a')
        Paint('still outside the window while filtering')
        Screen.Assert(0x4AD5F9F96DF44C94)
        Keyboard.Press(Enter)
        Paint('Ana inserted, the list is gone and nothing is left drawn under the window')
        Screen.Assert(0x95308DF8D60CE4BA)
        Cursor.Assert(10,3)
    ";
    App::new()
        .size(Size::new(40, 14))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:30,h:4");
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:10"), Flags::None).with_list(
                '@',
                &["Ana", "Bogdan", "Cristina", "Dan", "Elena"],
                ListFlags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_list_popup_outside_the_window_above() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('one')
        Keyboard.Press(Enter)
        Keyboard.TypeText('two')
        Keyboard.Press(Enter)
        Keyboard.TypeText('x @')
        Paint('no room below the window, the list opens above it and the text stays visible')
        Screen.Assert(0xE31635D78D6FFB15)
        Cursor.Assert(5,8)
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Paint('Bogdan inserted, the window looks as before')
        Screen.Assert(0xB4D1411C3FF0C851)
        Cursor.Assert(11,8)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:5,w:30,h:5");
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None).with_list(
                '@',
                &["Ana", "Bogdan", "Cristina", "Dan", "Elena"],
                ListFlags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_list_editing() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('@')
        Paint('the list was edited, Ana is gone and eu was added')
        Screen.Assert(0x665766097969D2A4)
        Keyboard.Press(Down,2)
        Keyboard.Press(Enter)
        Paint('the value of eu was inserted and the trigger removed by the new flags')
        Screen.Assert(0x5527B2EA5838B500)
        Cursor.Assert(5,2)
        Keyboard.TypeText(' #')
        Paint('the emptied list does not open')
        Screen.Assert(0x377922A0EA3B130B)
        Cursor.Assert(7,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            let mut mc = MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None);
            mc.add_list('@', &["Ana", "Bogdan"], ListFlags::None);
            mc.add_list_with_values('#', &[("bug", "🐛"), ("todo", "📝")], ListFlags::None);
            assert!(mc.list_mut('x').is_none());

            let list = mc.list_mut('@').unwrap();
            assert_eq!(list.trigger(), '@');
            assert!(list.flags() == ListFlags::None);
            assert_eq!(list.len(), 2);
            assert!(!list.is_empty());
            list.add("Cristina");
            list.add_value("eu", "@EU");
            list.remove(0);
            list.remove(100);
            list.set_flags(ListFlags::RemoveTrigger);
            assert_eq!(list.len(), 3);
            assert_eq!(list.items(), ["Bogdan".to_string(), "Cristina".to_string(), "eu".to_string()]);
            assert_eq!(list.item(0), Some("Bogdan"));
            assert_eq!(list.item(2), Some("eu"));
            assert_eq!(list.item(3), None);
            assert_eq!(list.value(0), Some("Bogdan"));
            assert_eq!(list.value(2), Some("@EU"));
            assert_eq!(list.value(3), None);
            assert!(list.flags() == ListFlags::RemoveTrigger);

            let list = mc.list_mut('#').unwrap();
            assert_eq!(list.trigger(), '#');
            assert_eq!(list.value(1), Some("📝"));
            list.clear();
            assert!(list.is_empty());
            assert_eq!(list.len(), 0);
            assert_eq!(list.item(0), None);
            assert_eq!(list.value(0), None);

            assert!(mc.list('#').unwrap().is_empty());
            assert_eq!(mc.list('@').unwrap().len(), 3);
            w.add(mc);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_validate_event() {
    #[Window(events = MarkdownComposerEvents, internal = true)]
    struct MyWin {
        editable: Handle<MarkdownComposer>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,x:1,y:1,w:38,h:8"),
                editable: Handle::None,
            };
            w.add(MarkdownComposer::from("read only", layout!("x:0,y:4,w:100%,h:2"), Flags::ReadOnly));
            w.editable = w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:4"), Flags::None).with_list('@', &["Ana", "Bogdan"], ListFlags::None));
            w
        }
    }
    impl MarkdownComposerEvents for MyWin {
        fn on_validate(&mut self, handle: Handle<MarkdownComposer>, text: &str) -> EventProcessStatus {
            let title = format!("valid:{}", text.replace('\n', "|"));
            self.base.set_title(&title);
            if handle == self.editable {
                let handle = self.editable;
                if let Some(mc) = self.control_mut(handle) {
                    mc.set_text("");
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('hi')
        Keyboard.Press(Ctrl+Enter)
        Paint('title reads valid:hi and the handler emptied the composer')
        Screen.Assert(0xED22832F965DFCC8)
        Cursor.Assert(2,2)
        Keyboard.TypeText('a @')
        Keyboard.Press(Ctrl+Enter)
        Paint('the list is closed by the validation, nothing is left drawn')
        Screen.Assert(0xE0D0AF19F1E39A27)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Enter)
        Paint('an empty text is validated as well, title reads valid:')
        Screen.Assert(0x68F2464C26D3F989)
        Keyboard.Press(Tab)
        Keyboard.Press(Ctrl+Enter)
        Paint('a read only composer validates its own text')
        Screen.Assert(0xD03199055ABB88E4)
        Cursor.Assert(2,6)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_events_default_handlers() {
    #[Window(events = MarkdownComposerEvents, internal = true)]
    struct MyWin {
        changes: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,x:1,y:1,w:38,h:6"),
                changes: 0,
            };
            w.add(MarkdownComposer::new(layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        }
    }
    impl MarkdownComposerEvents for MyWin {
        fn on_text_changed(&mut self, _handle: Handle<MarkdownComposer>) -> EventProcessStatus {
            self.changes += 1;
            let title = format!("changes={}", self.changes);
            self.base.set_title(&title);
            EventProcessStatus::Processed
        }
    }
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Keyboard.TypeText('ab')
        Keyboard.Press(Ctrl+Enter)
        Paint('the window does not handle the validation, the title still reads changes=2')
        Screen.Assert(0xC92CF0BE6D632FB1)
        Cursor.Assert(4,2)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_code_block_edge_cases() {
    let script = "
        Paint.Enable(false)
        //Error.Disable(true)
        Paint('fences on the same line are inline code, glued blocks get one frame each')
        Screen.Assert(0x140629E714C6AF94)
        Cursor.Assert(2,10)
        Keyboard.Press(Tab)
        Keyboard.Press(Ctrl+A)
        Keyboard.TypeText('z')
        Paint('the whole text is gone, no markers and no fences are left behind')
        Screen.Assert(0x6949F3228AABD77A)
        Cursor.Assert(3,2)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('z')
        Keyboard.Press(Tab)
        Keyboard.Press(End)
        Cursor.Assert(7,7)
    ";
    App::new()
        .size(Size::new(40, 18))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:16");
            w.add(MarkdownComposer::from(
                "a **b** `c`\n```\nx\n```\nd",
                layout!("x:0,y:0,w:36,h:5"),
                Flags::None,
            ));
            w.add(MarkdownComposer::from(
                "``` one ```\n``` two ```\nend",
                layout!("x:0,y:5,w:36,h:3"),
                Flags::None,
            ));
            w.add(MarkdownComposer::from(
                "```\na\n```\n```\nb\n```",
                layout!("x:0,y:8,w:36,h:6"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}
