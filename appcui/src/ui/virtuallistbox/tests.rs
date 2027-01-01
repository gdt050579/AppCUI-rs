use crate::prelude::*;
use std::ops::Range;

enum Row {
    Text(String),
    Styled(String, Option<CharAttribute>, [char; 2]),
    Error,
    Missing,
}
type Provider = fn(usize, u32) -> Row;

fn simple_rows(index: usize, _version: u32) -> Row {
    Row::Text(format!("Item {index}"))
}

#[Window(events = VirtualListBoxEvents + ButtonEvents, internal = true)]
struct TestWin {
    list: Handle<VirtualListBox>,
    log: Handle<ListBox>,
    provider: Provider,
    version: u32,
    b_grow: Handle<Button>,
    b_shrink: Handle<Button>,
    b_empty: Handle<Button>,
    b_invalidate: Handle<Button>,
    b_check_all: Handle<Button>,
    b_uncheck_all: Handle<Button>,
    b_height: Handle<Button>,
}

impl TestWin {
    fn new(list: VirtualListBox, provider: Provider, with_log: bool, with_buttons: bool) -> Self {
        let mut w = Self {
            base: window!("Test,d:f"),
            list: Handle::None,
            log: Handle::None,
            provider,
            version: 0,
            b_grow: Handle::None,
            b_shrink: Handle::None,
            b_empty: Handle::None,
            b_invalidate: Handle::None,
            b_check_all: Handle::None,
            b_uncheck_all: Handle::None,
            b_height: Handle::None,
        };
        let mut p = match (with_log, with_buttons) {
            (true, true) => panel!("type:Page,l:0,t:0,b:2,w:60%"),
            (true, false) => panel!("type:Page,l:0,t:0,b:0,w:60%"),
            (false, true) => panel!("type:Page,l:0,t:0,r:0,b:2"),
            (false, false) => panel!("type:Page,d:f"),
        };
        w.list = p.add(list);
        w.add(p);
        if with_log {
            w.log = w.add(if with_buttons {
                listbox!("l:60%,t:0,r:0,b:2,flags: AutoScroll")
            } else {
                listbox!("l:60%,t:0,r:0,b:0,flags: AutoScroll")
            });
        }
        if with_buttons {
            w.b_grow = w.add(button!("'&Grow',l:0,b:0,w:7,type:Flat"));
            w.b_shrink = w.add(button!("'&Shrink',l:7,b:0,w:9,type:Flat"));
            w.b_empty = w.add(button!("'&Empty',l:16,b:0,w:8,type:Flat"));
            w.b_invalidate = w.add(button!("'&Inv',l:24,b:0,w:6,type:Flat"));
            w.b_check_all = w.add(button!("'&All',l:30,b:0,w:6,type:Flat"));
            w.b_uncheck_all = w.add(button!("'&None',l:36,b:0,w:7,type:Flat"));
            w.b_height = w.add(button!("'&Height',l:43,b:0,w:9,type:Flat"));
        }
        w
    }

    fn log(&mut self, text: String) {
        let h = self.log;
        if let Some(log) = self.control_mut(h) {
            log.add(&text);
        }
    }
}

impl VirtualListBoxEvents for TestWin {
    fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {
        self.log(format!("req {}..{}", interval.start, interval.end));
        let provider = self.provider;
        let version = self.version;
        if let Some(list) = self.control_mut(handle) {
            for index in interval {
                match provider(index, version) {
                    Row::Text(text) => list.update_item(index, &text),
                    Row::Styled(text, attr, icon) => list.update_item_with(index, &text, attr, icon),
                    Row::Error => list.set_item_error(index),
                    Row::Missing => {}
                }
            }
        }
    }
    fn on_current_item_changed(&mut self, _handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        self.log(format!("cur {index}"));
        EventProcessStatus::Processed
    }
    fn on_item_checked(&mut self, _handle: Handle<VirtualListBox>, index: usize, checked: bool) -> EventProcessStatus {
        self.log(format!("chk {index} {checked}"));
        EventProcessStatus::Processed
    }
    fn on_all_items_checked(&mut self, _handle: Handle<VirtualListBox>, checked: bool) -> EventProcessStatus {
        self.log(format!("all {checked}"));
        EventProcessStatus::Processed
    }
    fn on_item_action(&mut self, _handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        self.log(format!("act {index}"));
        EventProcessStatus::Processed
    }
}

impl ButtonEvents for TestWin {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        let buttons = [self.b_grow, self.b_shrink, self.b_empty, self.b_invalidate, self.b_check_all, self.b_uncheck_all, self.b_height];
        let Some(action) = buttons.iter().position(|b| *b == handle) else {
            return EventProcessStatus::Ignored;
        };
        if action == 3 {
            // the items are requested again after this handler, so the new version must be set first
            self.version += 1;
        }
        let h = self.list;
        let mut msg = String::new();
        if let Some(list) = self.control_mut(h) {
            match action {
                0 => list.set_count(list.count() + 10),
                1 => list.set_count(5),
                2 => list.set_count(0),
                3 => list.invalidate_all(),
                4 => list.check_all(),
                5 => list.uncheck_all(),
                _ => {
                    let height = if list.max_item_height() == 2 { 32 } else { 2 };
                    list.set_max_item_height(height);
                }
            }
            msg = format!("cnt {} chk {}", list.count(), list.count_checked());
        }
        self.log(msg);
        EventProcessStatus::Processed
    }
}

fn run(size: Size, script: &str, list: VirtualListBox, provider: Provider, with_log: bool, with_buttons: bool) {
    let mut list = Some(list);
    App::new()
        .size(size)
        .debug_script(script)
        .window(move || TestWin::new(list.take().unwrap(), provider, with_log, with_buttons))
        .run()
        .unwrap();
}

fn flags_list(count: usize, flags: virtuallistbox::Flags) -> VirtualListBox {
    VirtualListBox::new(count, layout!("l:0,t:0,r:1,b:1"), flags)
}

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state - items are requested and shown')
        Screen.Assert(0x7D36B6C72F44AF6C)
        Mouse.Click(5,3,left)
        Screen.Paint('focused - scroll bars are visible, item 2 is selected')
        Screen.Assert(0x8451DF9277C64E10)
    ";
    run(Size::new(50, 10), script, flags_list(1000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

#[test]
fn check_keyboard_navigation() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Keyboard.Press(Down,3)
        Screen.Paint('item 3 selected')
        Screen.Assert(0x85568A9515660536)
        Keyboard.Press(Down,10)
        Screen.Paint('item 13 selected - the view scrolled')
        Screen.Assert(0x8A4F43090B589DAF)
        Keyboard.Press(Up,2)
        Screen.Paint('item 11 selected')
        Screen.Assert(0xE076A563AAAD5229)
        Keyboard.Press(PageDown)
        Screen.Paint('page down')
        Screen.Assert(0xA005BE4EDFC3E8A9)
        Keyboard.Press(PageUp)
        Screen.Paint('page up')
        Screen.Assert(0xFAA198B4D0859D6E)
        Keyboard.Press(End)
        Screen.Paint('last item (999) selected')
        Screen.Assert(0x6B3588AA14D60A91)
        Keyboard.Press(Home)
        Screen.Paint('first item selected')
        Screen.Assert(0x3E76567C27346301)
        Keyboard.Press(Up)
        Screen.Paint('still first item')
        Screen.Assert(0x3E76567C27346301)
    ";
    run(Size::new(50, 10), script, flags_list(1000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

#[test]
fn check_scroll_without_moving_the_cursor() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Keyboard.Press(Ctrl+Alt+Down,3)
        Screen.Paint('view scrolled 3 rows, current item (0) is not visible')
        Screen.Assert(0xDBA7A2AC97A8E461)
        Mouse.Scroll(5,5,down,4)
        Screen.Paint('view scrolled 4 more rows with the mouse wheel')
        Screen.Assert(0xC645BEC234960C1D)
        Mouse.Scroll(5,5,up,2)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('view scrolled back 3 rows')
        Screen.Assert(0x89107642C2BAA1B)
        Keyboard.Press(Down)
        Screen.Paint('down - the view comes back to the current item (1)')
        Screen.Assert(0x79F4ED9D7BABA08)
    ";
    run(Size::new(50, 10), script, flags_list(1000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

#[test]
fn check_mouse_selection() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,4,left)
        Screen.Paint('item 3 selected with the mouse')
        Screen.Assert(0x6A8D2F820C17AE5D)
        Mouse.Click(5,7,left)
        Screen.Paint('item 6 selected with the mouse')
        Screen.Assert(0x76A1A95C8D068BB8)
        Mouse.DoubleClick(5,2,left)
        Screen.Paint('item 1 selected with a double click')
        Screen.Assert(0x74FA799C633402CE)
    ";
    run(Size::new(50, 10), script, flags_list(1000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

fn long_rows(index: usize, _version: u32) -> Row {
    Row::Text(format!("{index:03}: the quick brown fox jumps over the lazy dog - {}", "x".repeat(index % 20)))
}

#[test]
fn check_horizontal_scroll() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Keyboard.Press(Right,5)
        Screen.Paint('scrolled 5 characters to the right')
        Screen.Assert(0xF0C28F7DD88121FF)
        Keyboard.Press(Ctrl+Alt+Right)
        Screen.Paint('scrolled to the end of the widest item')
        Screen.Assert(0x7F7BF78544DAC7A7)
        Keyboard.Press(Right)
        Screen.Paint('no further scroll')
        Screen.Assert(0x7F7BF78544DAC7A7)
        Keyboard.Press(Left,2)
        Screen.Paint('2 characters back')
        Screen.Assert(0xC36DA8EC76E65C)
        Keyboard.Press(Ctrl+Alt+Left)
        Screen.Paint('back to the start')
        Screen.Assert(0x2B5768589C90A69A)
    ";
    run(Size::new(40, 10), script, flags_list(100, virtuallistbox::Flags::ScrollBars), long_rows, false, false);
}

fn special_rows(index: usize, _version: u32) -> Row {
    match index {
        0 => Row::Text("new\nline and\r\nwindows new line".to_string()),
        1 => Row::Text("tab\there\tand\tthere".to_string()),
        2 => Row::Text("control\u{1}chars\u{7}here".to_string()),
        3 => Row::Text("wide 日本語 characters".to_string()),
        4 => Row::Text(String::new()),
        5 => Row::Text("after an empty item".to_string()),
        _ => Row::Text(format!("Item {index}")),
    }
}

#[test]
fn check_single_line_special_characters() {
    let script = "
        { screen.visible = false }
        Screen.Paint('new lines and control characters are shown as markers, tabs as spaces')
        Screen.Assert(0xB8C68A8B4C126799)
    ";
    run(Size::new(50, 10), script, flags_list(20, virtuallistbox::Flags::None), special_rows, false, false);
}

fn multi_line_rows(index: usize, _version: u32) -> Row {
    match index {
        0 => Row::Text("one line".to_string()),
        1 => Row::Text("two\nlines".to_string()),
        2 => Row::Text("windows\r\nnew\r\nlines".to_string()),
        3 => Row::Text("1\n2\n3\n4\n5\n6\n7\n8\n9\n10".to_string()),
        4 => Row::Text("ends with a new line\n".to_string()),
        _ => Row::Text(format!("Item {index}")),
    }
}

#[test]
fn check_multi_line() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Screen.Paint('items with multiple lines (item 3 is limited to 4 lines)')
        Screen.Assert(0x6F81EDA226D9D5E9)
        Keyboard.Press(Down,3)
        Screen.Paint('item 3 selected - all its 4 lines are visible')
        Screen.Assert(0xD1CF0FA28386F848)
        Keyboard.Press(Down,2)
        Screen.Paint('item 5 selected')
        Screen.Assert(0x3A65DC5D07C8D3EE)
        Keyboard.Press(Up,4)
        Screen.Paint('item 1 selected - the view scrolls up')
        Screen.Assert(0x3087BCFA4048A900)
    ";
    let mut list = flags_list(50, virtuallistbox::Flags::MultiLine | virtuallistbox::Flags::ScrollBars);
    list.set_max_item_height(4);
    run(Size::new(40, 12), script, list, multi_line_rows, false, false);
}

#[test]
fn check_max_item_height() {
    let script = "
        { screen.visible = false }
        Screen.Paint('items have up to 32 lines (item 3 has 10 lines)')
        Screen.Assert(0xF34FB1B21CBBC59)
        Keyboard.Press(Alt+H)
        Screen.Paint('max height is 2 - items are truncated')
        Screen.Assert(0x435264EF60F4ECDB)
        Keyboard.Press(Alt+H)
        Screen.Paint('max height is 32 again')
        Screen.Assert(0x5CA51D678030EE09)
    ";
    let list = flags_list(50, virtuallistbox::Flags::MultiLine);
    run(Size::new(60, 20), script, list, multi_line_rows, true, true);
}

fn tall_rows(index: usize, _version: u32) -> Row {
    if index == 2 {
        Row::Text((1..=12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n"))
    } else {
        Row::Text(format!("Item {index}"))
    }
}

#[test]
fn check_item_taller_than_the_view() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Keyboard.Press(Down,2)
        Screen.Paint('item 2 (12 lines) is selected - its first line is at the top')
        Screen.Assert(0x696060CE46991D3E)
        Keyboard.Press(Ctrl+Alt+Down,3)
        Screen.Paint('scrolled 3 rows inside item 2')
        Screen.Assert(0xC45DDFC580FF946A)
        Keyboard.Press(Down)
        Screen.Paint('item 3 selected - it is drawn at the bottom')
        Screen.Assert(0x17360A3E5C6BA77A)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('scrolled one row up')
        Screen.Assert(0x3C74428E7A587A71)
        Mouse.Scroll(5,5,up,20)
        Screen.Paint('scrolled to the top')
        Screen.Assert(0x306188E65F5CAADF)
    ";
    let list = flags_list(20, virtuallistbox::Flags::MultiLine);
    run(Size::new(40, 10), script, list, tall_rows, false, false);
}

fn wrap_rows(index: usize, _version: u32) -> Row {
    match index {
        0 => Row::Text("short".to_string()),
        1 => Row::Text("a very long line that does not fit in the window so it has to be wrapped on words".to_string()),
        2 => Row::Text("first paragraph\nsecond paragraph with more words than fit on a single line".to_string()),
        3 => Row::Text("averyveryveryverylongwordwithoutanyspacesthatmustbebrokenanywhere".to_string()),
        _ => Row::Text(format!("Item {index}")),
    }
}

#[test]
fn check_word_wrap_and_resize() {
    let script = "
        { screen.visible = false }
        Screen.Paint('word wrap at 40 columns')
        Screen.Assert(0x5055B052B35DAC88)
        Terminal.Resize(25,14)
        Screen.Paint('word wrap at 25 columns (re-wrapped without requesting the items again)')
        Screen.Assert(0x6CCC02AFBE5D6771)
        Terminal.Resize(60,14)
        Screen.Paint('word wrap at 60 columns')
        Screen.Assert(0xF0DEF69CE7DA2F27)
    ";
    let list = flags_list(20, virtuallistbox::Flags::WordWrap | virtuallistbox::Flags::MultiLine);
    run(Size::new(40, 14), script, list, wrap_rows, false, false);
}

#[test]
fn check_word_wrap_single_line() {
    let script = "
        { screen.visible = false }
        Screen.Paint('word wrap without MultiLine - new lines are shown as markers')
        Screen.Assert(0xAECE6B4C167D4B0A)
    ";
    let list = flags_list(20, virtuallistbox::Flags::WordWrap);
    run(Size::new(40, 12), script, list, wrap_rows, false, false);
}

fn partial_rows(index: usize, _version: u32) -> Row {
    match index % 5 {
        1 => Row::Missing,
        3 => Row::Error,
        _ => Row::Text(format!("Item {index}")),
    }
}

#[test]
fn check_loading_and_error_items() {
    let script = "
        { screen.visible = false }
        Screen.Paint('some items are not provided (Loading ...) and some have errors')
        Screen.Assert(0x1A8AD6F1E8725E77)
    ";
    let list = flags_list(100, virtuallistbox::Flags::CheckBoxes | virtuallistbox::Flags::SmallIcons);
    run(Size::new(40, 10), script, list, partial_rows, false, false);
}

#[test]
fn check_custom_placeholders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('custom texts for items that are loading and for items with errors')
        Screen.Assert(0x46FC09633030F487)
    ";
    let mut list = flags_list(100, virtuallistbox::Flags::CheckBoxes);
    list.set_loading_text("please wait\t(日本)");
    list.set_error_text("could not read this item");
    run(Size::new(40, 10), script, list, partial_rows, false, false);
}

#[test]
fn check_empty_placeholders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('empty texts - nothing is shown for items that are loading or have errors')
        Screen.Assert(0xCAFF0107D722AD1A)
    ";
    let mut list = flags_list(100, virtuallistbox::Flags::None);
    list.set_loading_text("");
    list.set_error_text("");
    run(Size::new(40, 10), script, list, partial_rows, false, false);
}

#[test]
fn check_no_data_provider() {
    let script = "
        { screen.visible = false }
        Screen.Paint('no item is provided - every item is loading')
        Screen.Assert(0x87248FA15D5696DF)
    ";
    App::new()
        .size(Size::new(40, 8))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Test,d:f");
            w.add(VirtualListBox::new(100, layout!("d:f"), virtuallistbox::Flags::ScrollBars));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_events() {
    let script = "
        { screen.visible = false }
        Screen.Paint('the first request is logged')
        Screen.Assert(0x469B0FDFAC9C19FC)
        Mouse.Click(5,3,left)
        Keyboard.Press(Down)
        Keyboard.Press(End)
        Screen.Paint('current item changes and a new request for the end of the list')
        Screen.Assert(0x7032774AA29E2884)
        Keyboard.Press(Home)
        Screen.Paint('request for the start of the list')
        Screen.Assert(0xE8E429F5D26EA5D)
    ";
    run(Size::new(60, 10), script, flags_list(100_000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

#[test]
fn check_large_list() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Keyboard.Press(End)
        Screen.Paint('last of 10.000.000 items')
        Screen.Assert(0x11C6403A5C87841)
        Keyboard.Press(PageUp,3)
        Screen.Paint('3 pages up')
        Screen.Assert(0x30E496224C9030F0)
    ";
    run(Size::new(60, 10), script, flags_list(10_000_000, virtuallistbox::Flags::ScrollBars), simple_rows, true, false);
}

#[test]
fn check_set_count() {
    let script = "
        { screen.visible = false }
        Screen.Paint('5 items')
        Screen.Assert(0x50AF98504CEE8187)
        Keyboard.Press(Alt+G)
        Screen.Paint('15 items - the new items are requested')
        Screen.Assert(0xFDB5B0155F5B39E2)
        Mouse.Click(5,11,left)
        Screen.Paint('item 10 selected')
        Screen.Assert(0x29A9DDDDB2D1B756)
        Keyboard.Press(Alt+S)
        Screen.Paint('back to 5 items - the current item moved to the last item (4)')
        Screen.Assert(0xB75AEB2DC207F448)
        Keyboard.Press(Alt+E)
        Screen.Paint('no items')
        Screen.Assert(0xFA944149DD399876)
        Keyboard.Press(Alt+G)
        Screen.Paint('10 items')
        Screen.Assert(0xDDABD6CF5E4831A2)
    ";
    run(Size::new(60, 16), script, flags_list(5, virtuallistbox::Flags::None), simple_rows, true, true);
}

fn versioned_rows(index: usize, version: u32) -> Row {
    Row::Text(format!("Item {index} (version {version})"))
}

#[test]
fn check_invalidate_all() {
    let script = "
        { screen.visible = false }
        Screen.Paint('version 0')
        Screen.Assert(0x99034BB04E4EB4C3)
        Keyboard.Press(Alt+I)
        Screen.Paint('version 1 - all items were requested again')
        Screen.Assert(0x8F0B8F426BD8AFD7)
    ";
    run(Size::new(60, 12), script, flags_list(100, virtuallistbox::Flags::None), versioned_rows, true, true);
}

#[test]
fn check_empty_message() {
    let script = "
        { screen.visible = false }
        Screen.Paint('empty list - the message is centered')
        Screen.Assert(0xEDE979EA1187C3A4)
        Mouse.Click(5,3,left)
        Screen.Paint('the list has the focus - message is highlighted')
        Screen.Assert(0x820DCCD12540CCDE)
        Keyboard.Press(Down)
        Screen.Paint('an empty list does not use the Down key - the focus moves to the next control')
        Screen.Assert(0xA5C91F01464FF8C)
        Keyboard.Press(Alt+G)
        Screen.Paint('10 items - the message is not shown anymore')
        Screen.Assert(0x842F0CEEC75A0D7B)
    ";
    let mut list = flags_list(0, virtuallistbox::Flags::ScrollBars);
    list.set_empty_message("There are no items in this list - press Grow to add some");
    run(Size::new(60, 12), script, list, simple_rows, false, true);
}

#[test]
fn check_checkboxes() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Space)
        Screen.Paint('item 0 is checked with the space key')
        Screen.Assert(0x4D1C63DD11FBDD14)
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Keyboard.Press(Down)
        Keyboard.Press(Space)
        Keyboard.Press(Space)
        Screen.Paint('item 2 checked, item 3 checked and unchecked')
        Screen.Assert(0xDFA600AD734156CB)
        Mouse.Click(1,6,left)
        Screen.Paint('item 5 checked with a click on the check box')
        Screen.Assert(0x48EE1E2D2A217572)
        Mouse.Click(10,7,left)
        Screen.Paint('click on the text of item 6 - it is only selected')
        Screen.Assert(0x815BE8FF7E6B1B21)
        Keyboard.Press(Alt+A)
        Screen.Paint('all items checked')
        Screen.Assert(0xDB790C6427002169)
        Keyboard.Press(Alt+G)
        Screen.Paint('new items are checked as well')
        Screen.Assert(0x17158F10875EC8C0)
        Keyboard.Press(Alt+N)
        Screen.Paint('no item checked')
        Screen.Assert(0x6E32F758D69D88EC)
    ";
    let list = flags_list(20, virtuallistbox::Flags::CheckBoxes | virtuallistbox::Flags::ScrollBars);
    run(Size::new(60, 16), script, list, simple_rows, true, true);
}

#[test]
fn check_item_action() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Enter)
        Screen.Paint('Enter on item 0 - action event')
        Screen.Assert(0x347CEA06ABE3F693)
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('Enter on item 1 - action event')
        Screen.Assert(0x786C7A76C78DC401)
        Mouse.DoubleClick(10,5,left)
        Screen.Paint('double click on the text of item 4 - it is selected and an action event is sent')
        Screen.Assert(0x3C391D27804E8403)
        Mouse.DoubleClick(1,7,left)
        Screen.Paint('double click on the check box of item 6 - no action event')
        Screen.Assert(0xA3148947533A45AE)
    ";
    let list = flags_list(20, virtuallistbox::Flags::CheckBoxes);
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_item_action_on_empty_list() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Keyboard.Press(Enter)
        Screen.Paint('Enter on an empty list - no action event')
        Screen.Assert(0x5B26641473F615C9)
    ";
    let mut list = flags_list(0, virtuallistbox::Flags::None);
    list.set_empty_message("empty");
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_is_item_requested() {
    let mut list = flags_list(1000, virtuallistbox::Flags::None);
    // the first items are requested as soon as the list is created
    assert!(list.is_item_requested(0));
    assert!(list.is_item_requested(100));
    // items that are not in the cache are not requested
    assert!(!list.is_item_requested(900));
    assert!(!list.is_item_requested(1000));
    // provided items and items with errors are not requested anymore
    list.update_item(0, "zero");
    assert!(!list.is_item_requested(0));
    list.set_item_error(1);
    assert!(!list.is_item_requested(1));
    // a jump to the end: the first items are not needed anymore, the last ones are
    list.set_current_item(999);
    assert!(!list.is_item_requested(2));
    assert!(list.is_item_requested(999));
    list.update_item(999, "last");
    assert!(!list.is_item_requested(999));
    // invalidated items are requested again
    list.invalidate_items(990, 1000);
    assert!(list.is_item_requested(999));
    list.invalidate_all();
    assert!(list.is_item_requested(998));
}

#[test]
fn check_checkboxes_with_shift_and_insert() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Insert,3)
        Screen.Paint('Insert 3 times - items 0, 1 and 2 are checked, item 3 is the current item')
        Screen.Assert(0x4CA268561CC4AD96)
        Keyboard.Press(Shift+Down,2)
        Screen.Paint('Shift+Down 2 times - items 3 and 4 are checked, item 5 is the current item')
        Screen.Assert(0x16355185A36BD79F)
        Keyboard.Press(Shift+Up,2)
        Screen.Paint('Shift+Up 2 times - item 5 is checked, item 4 is unchecked, item 3 is the current item')
        Screen.Assert(0x70144CB853660895)
        Keyboard.Press(End)
        Keyboard.Press(Insert)
        Keyboard.Press(Insert)
        Screen.Paint('Insert 2 times on the last item - checked and unchecked, it stays the current item')
        Screen.Assert(0xD0DD246CF9BA87DE)
        Keyboard.Press(Home)
        Keyboard.Press(Shift+Up)
        Screen.Paint('Shift+Up on the first item - item 0 is unchecked and stays the current item')
        Screen.Assert(0x3B2B2A22393B3408)
    ";
    let list = flags_list(20, virtuallistbox::Flags::CheckBoxes);
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_ctrl_a() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('item 2 is checked')
        Screen.Assert(0x91DE7B6EAF4D7949)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('Ctrl+A - not all items are checked, so all of them are checked (event: all true)')
        Screen.Assert(0xF40879BD3A349676)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('Ctrl+A again - all items were checked, so all of them are unchecked (event: all false)')
        Screen.Assert(0xF9CE4CCB5DDA3EA5)
        Keyboard.Press(Ctrl+A)
        Keyboard.Press(Space)
        Screen.Paint('Ctrl+A checks all items, then Space unchecks item 2')
        Screen.Assert(0xAB2BAF287F4CB1DA)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('not all items are checked - Ctrl+A checks all of them again')
        Screen.Assert(0x5CEA3E9A7EFB6471)
    ";
    let list = flags_list(20, virtuallistbox::Flags::CheckBoxes);
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_ctrl_a_without_checkboxes() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('no check boxes - Ctrl+A does nothing (no event)')
        Screen.Assert(0xE92949D0802851BA)
    ";
    let list = flags_list(20, virtuallistbox::Flags::None);
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_shift_and_insert_without_checkboxes() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Keyboard.Press(Insert)
        Keyboard.Press(Shift+Down)
        Screen.Paint('no check boxes - Insert and Shift+Down do not check items')
        Screen.Assert(0xE92949D0802851BA)
    ";
    let list = flags_list(20, virtuallistbox::Flags::None);
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_auto_scroll() {
    let script = "
        { screen.visible = false }
        Screen.Paint('AutoScroll - the list starts with the last item (4) selected')
        Screen.Assert(0x1ECED920C681A687)
        Keyboard.Press(Alt+G)
        Screen.Paint('15 items - the last item (14) is selected')
        Screen.Assert(0xC362EF15EB001C66)
        Mouse.Click(5,2,left)
        Keyboard.Press(Alt+G)
        Screen.Paint('item 9 was selected with the mouse, 25 items - the last item (24) is selected')
        Screen.Assert(0xB69A0B8D7A07960)
        Keyboard.Press(Alt+S)
        Screen.Paint('back to 5 items - the last item (4) is selected')
        Screen.Assert(0xB21221946148806C)
    ";
    let list = flags_list(5, virtuallistbox::Flags::AutoScroll);
    run(Size::new(60, 12), script, list, simple_rows, true, true);
}

fn three_line_rows(index: usize, _version: u32) -> Row {
    Row::Text(format!("Item {index}\n  second line\n  third line"))
}

#[test]
fn check_auto_scroll_multi_line() {
    let script = "
        { screen.visible = false }
        Screen.Paint('items with 3 lines - the last item (4) is fully visible')
        Screen.Assert(0xD30B4047CEF01751)
        Keyboard.Press(Alt+G)
        Screen.Paint('15 items - the last item (14) is fully visible')
        Screen.Assert(0xC5273AADFD900501)
    ";
    let list = flags_list(5, virtuallistbox::Flags::AutoScroll | virtuallistbox::Flags::MultiLine);
    run(Size::new(60, 14), script, list, three_line_rows, true, true);
}

#[test]
fn check_auto_scroll_api() {
    let mut list = flags_list(100, virtuallistbox::Flags::AutoScroll);
    assert_eq!(list.current_item(), 99);
    list.set_count(150);
    assert_eq!(list.current_item(), 149);
    // the same count or a smaller one does not move the current item (except to keep it in the list)
    list.set_current_item(10);
    list.set_count(150);
    assert_eq!(list.current_item(), 10);
    list.set_count(50);
    assert_eq!(list.current_item(), 10);
    list.set_count(5);
    assert_eq!(list.current_item(), 4);
    // an empty list with AutoScroll
    let mut list = flags_list(0, virtuallistbox::Flags::AutoScroll);
    assert_eq!(list.current_item(), 0);
    list.set_count(3);
    assert_eq!(list.current_item(), 2);
    // without AutoScroll the current item does not move
    let mut list = flags_list(100, virtuallistbox::Flags::None);
    assert_eq!(list.current_item(), 0);
    list.set_count(150);
    assert_eq!(list.current_item(), 0);
}

#[test]
fn check_checkboxes_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('items 1, 3 and 998 are checked')
        Screen.Assert(0x725E36046D10C8F3)
    ";
    let mut list = flags_list(1000, virtuallistbox::Flags::CheckBoxes);
    list.set_checked(1, true);
    list.set_checked(3, true);
    list.set_checked(5, true);
    list.set_checked(5, false);
    list.set_checked(998, true);
    list.set_checked(1000, true); // outside the list
    assert_eq!(list.count_checked(), 3);
    assert!(list.is_checked(1));
    assert!(!list.is_checked(5));
    assert!(!list.is_checked(1000));
    assert_eq!(list.checked_items().collect::<Vec<_>>(), vec![1, 3, 998]);
    list.check_all();
    assert_eq!(list.count_checked(), 1000);
    list.set_checked(500, false);
    assert_eq!(list.count_checked(), 999);
    list.set_count(2000);
    assert_eq!(list.count_checked(), 1999);
    list.set_count(10);
    assert_eq!(list.count_checked(), 10);
    list.uncheck_all();
    assert_eq!(list.count_checked(), 0);
    for i in [1, 3] {
        list.set_checked(i, true);
    }
    list.set_count(1000);
    list.set_checked(998, true);
    run(Size::new(40, 8), script, list, simple_rows, false, false);
}

fn styled_rows(index: usize, _version: u32) -> Row {
    let icon = match index % 4 {
        0 => ['F', 'D'],
        1 => ['日', '\0'],
        2 => ['\0', '\0'],
        _ => ['*', '\0'],
    };
    let attr = match index % 3 {
        1 => Some(CharAttribute::with_fore_color(Color::Red)),
        2 => Some(CharAttribute::with_color(Color::Yellow, Color::DarkBlue)),
        _ => None,
    };
    let text = if index == 2 { "two\nlines".to_string() } else { format!("Item {index} with a long tail of text to scroll") };
    Row::Styled(text, attr, icon)
}

#[test]
fn check_large_icons_and_attributes() {
    let script = "
        { screen.visible = false }
        Screen.Paint('large icons and check boxes - not focused: no item colors, icons have the normal color')
        Screen.Assert(0xC530E49D63421D36)
        Mouse.Click(10,1,left)
        Screen.Paint('focused - item colors, icon color from the theme, the current item is highlighted')
        Screen.Assert(0xB0028ACA75B776FB)
        Keyboard.Press(Right,6)
        Screen.Paint('scrolled right - the check box and icon columns do not move')
        Screen.Assert(0x814F01BD19968F6B)
    ";
    let list = flags_list(50, virtuallistbox::Flags::LargeIcons | virtuallistbox::Flags::CheckBoxes | virtuallistbox::Flags::MultiLine);
    run(Size::new(45, 10), script, list, styled_rows, false, false);
}

#[test]
fn check_small_icons() {
    let script = "
        { screen.visible = false }
        Screen.Paint('small icons (only the first character) - not focused')
        Screen.Assert(0x85E29679806093AD)
        Mouse.Click(10,1,left)
        Screen.Paint('small icons - focused: item colors and icon color')
        Screen.Assert(0x4D8C9B79D34B6224)
    ";
    let list = flags_list(50, virtuallistbox::Flags::SmallIcons);
    run(Size::new(45, 10), script, list, styled_rows, false, false);
}

#[test]
fn check_icons_are_not_shown_without_flags() {
    let script = "
        { screen.visible = false }
        Screen.Paint('no icons - not focused, so no item colors')
        Screen.Assert(0x3A3FFDFB928F7BA7)
        Mouse.Click(10,1,left)
        Screen.Paint('no icons - focused: item colors are used')
        Screen.Assert(0x3FEF39DB6D4956DB)
    ";
    let list = flags_list(50, virtuallistbox::Flags::None);
    run(Size::new(45, 10), script, list, styled_rows, false, false);
}

#[test]
fn check_highlight_when_inactive() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,4,left)
        Keyboard.Press(Tab)
        Screen.Paint('the list lost the focus - item 3 stays highlighted')
        Screen.Assert(0x60D72A10173455DA)
    ";
    let list = flags_list(50, virtuallistbox::Flags::HighlightSelectedItemWhenInactive);
    run(Size::new(60, 12), script, list, simple_rows, false, true);
}

#[test]
fn check_no_highlight_when_inactive() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,4,left)
        Keyboard.Press(Tab)
        Screen.Paint('the list lost the focus - item 3 is not highlighted')
        Screen.Assert(0x842F0CEEC75A0D7B)
    ";
    let list = flags_list(50, virtuallistbox::Flags::None);
    run(Size::new(60, 12), script, list, simple_rows, false, true);
}

#[test]
fn check_disabled() {
    let script = "
        { screen.visible = false }
        Screen.Paint('disabled list - inactive colors, even for items with their own colors')
        Screen.Assert(0x6762307E0B81B426)
    ";
    let mut list = flags_list(50, virtuallistbox::Flags::SmallIcons | virtuallistbox::Flags::CheckBoxes);
    list.set_checked(1, true);
    list.set_enabled(false);
    run(Size::new(45, 10), script, list, styled_rows, false, false);
}

#[test]
fn check_scrollbars_with_mouse() {
    let script = "
        { screen.visible = false }
        Mouse.Click(5,1,left)
        Mouse.Click(49,8,left)
        Mouse.Click(49,8,left)
        Mouse.Click(49,8,left)
        Screen.Paint('clicked 3 times on the down arrow of the vertical scroll bar')
        Screen.Assert(0x5B7A2A84E827BB0E)
        Mouse.Click(47,9,left)
        Mouse.Click(47,9,left)
        Screen.Paint('clicked 2 times on the right arrow of the horizontal scroll bar')
        Screen.Assert(0x9B7DE4D8C28C4213)
    ";
    run(Size::new(51, 11), script, flags_list(100, virtuallistbox::Flags::ScrollBars), long_rows, false, false);
}

#[test]
fn check_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('item 30 is the current item')
        Screen.Assert(0x45142CF289B4B2CC)
    ";
    let mut list = flags_list(100, virtuallistbox::Flags::ScrollBars | virtuallistbox::Flags::CheckBoxes);
    assert_eq!(list.count(), 100);
    assert_eq!(list.current_item(), 0);
    assert!(list.flags().contains(virtuallistbox::Flags::CheckBoxes));
    assert_eq!(list.max_item_height(), 32);
    list.set_max_item_height(0);
    assert_eq!(list.max_item_height(), 1);
    list.set_max_item_height(32);
    assert_eq!(list.loading_text(), "Loading ...");
    assert_eq!(list.error_text(), "<error>");
    list.set_loading_text("wait");
    list.set_error_text("failed");
    assert_eq!(list.loading_text(), "wait");
    assert_eq!(list.error_text(), "failed");
    list.set_loading_text("Loading ...");
    list.set_error_text("<error>");
    assert_eq!(list.empty_message(), "");
    list.set_empty_message("empty");
    assert_eq!(list.empty_message(), "empty");
    list.set_current_item(30);
    assert_eq!(list.current_item(), 30);
    list.set_current_item(1000);
    assert_eq!(list.current_item(), 99);
    list.set_current_item(30);
    run(Size::new(40, 8), script, list, simple_rows, false, false);
}

use super::string_data::StringData;
use crate::ui::components::VirtualListComponent;

fn lines_of(data: &StringData) -> Vec<&str> {
    (0..data.lines_count()).map(|i| data.line(i)).collect()
}

#[test]
fn check_string_data_single_line() {
    let mut d = StringData::default();
    assert_eq!(d.set("hello", None, ['\0'; 2], false, 0, 32), (1, 5));
    assert_eq!(lines_of(&d), vec!["hello"]);
    assert!(!d.is_truncated());
    // without MultiLine a new line is part of the line (it is drawn as a marker)
    assert_eq!(d.set("a\nb", None, ['\0'; 2], false, 0, 32), (1, 3));
    assert_eq!(lines_of(&d), vec!["a\nb"]);
    assert_eq!(d.set("", None, ['\0'; 2], false, 0, 32), (1, 0));
    assert_eq!(lines_of(&d), vec![""]);
    // tabs are 4 characters wide, wide characters 2, '\r' is not visible
    assert_eq!(d.set("\t日\r", None, ['\0'; 2], false, 0, 32), (1, 6));
}

#[test]
fn check_string_data_multi_line() {
    let mut d = StringData::default();
    assert_eq!(d.set("a\nbb\nccc", None, ['\0'; 2], true, 0, 32), (3, 3));
    assert_eq!(lines_of(&d), vec!["a\n", "bb\n", "ccc"]);
    assert_eq!(d.set("a\r\nb\r\n", None, ['\0'; 2], true, 0, 32), (3, 1));
    assert_eq!(lines_of(&d), vec!["a\r\n", "b\r\n", ""]);
    // limited number of lines
    assert_eq!(d.set("1\n2\n3\n4\n5", None, ['\0'; 2], true, 0, 3), (3, 1));
    assert_eq!(lines_of(&d), vec!["1\n", "2\n", "3\n"]);
    assert!(d.is_truncated());
    // the same text, with more lines allowed (no need to set the text again)
    assert_eq!(d.update_lines(true, 0, 10), (5, 1));
    assert!(!d.is_truncated());
}

#[test]
fn check_string_data_word_wrap() {
    let mut d = StringData::default();
    assert_eq!(d.set("hello world foo", None, ['\0'; 2], false, 7, 32), (3, 5));
    assert_eq!(lines_of(&d), vec!["hello ", "world ", "foo"]);
    // a word that is longer than the line is broken
    assert_eq!(d.set("abcdefghij", None, ['\0'; 2], false, 4, 32), (3, 4));
    assert_eq!(lines_of(&d), vec!["abcd", "efgh", "ij"]);
    // a word that fits exactly at the end of the line stays on that line
    assert_eq!(d.set("abc def ghi", None, ['\0'; 2], false, 7, 32), (2, 7));
    assert_eq!(lines_of(&d), vec!["abc def ", "ghi"]);
    // wrapping and new lines
    assert_eq!(d.set("aaa bbb\nccc", None, ['\0'; 2], true, 4, 32), (3, 3));
    assert_eq!(lines_of(&d), vec!["aaa ", "bbb\n", "ccc"]);
    // the same text re-wrapped for a different width
    assert_eq!(d.update_lines(true, 20, 32), (2, 7));
    assert_eq!(lines_of(&d), vec!["aaa bbb\n", "ccc"]);
}

#[test]
fn check_string_data_long_text() {
    let mut d = StringData::default();
    // more than 64K: the text is cut on a character boundary ('é' has 2 bytes)
    let text = "é".repeat(40000);
    let (height, _) = d.set(&text, None, ['\0'; 2], false, 0, 32);
    assert_eq!(height, 1);
    assert_eq!(d.line(0).len(), 65534);
    assert!(d.is_truncated());
    // many lines (more than the 14 kept without an allocation)
    let text = (0..100).map(|i| i.to_string()).collect::<Vec<_>>().join("\n");
    assert_eq!(d.set(&text, None, ['\0'; 2], true, 0, 255).0, 100);
    assert_eq!(d.line(99), "99");
    // the same data can be reused for a short text
    assert_eq!(d.set("one", None, ['\0'; 2], true, 0, 255), (1, 3));
    assert_eq!(lines_of(&d), vec!["one"]);
    assert!(!d.is_truncated());
}

#[test]
fn check_string_data_attributes() {
    let mut d = StringData::default();
    let attr = CharAttribute::with_fore_color(Color::Red);
    d.set("text", Some(attr), ['A', 'B'], false, 0, 32);
    assert_eq!(d.attr(), Some(attr));
    assert_eq!(d.icon(), ['A', 'B']);
    // a new value replaces the attribute and the icon as well
    d.set("text", None, ['\0'; 2], false, 0, 32);
    assert_eq!(d.attr(), None);
    assert_eq!(d.icon(), ['\0', '\0']);
}

fn component(count: usize, view_height: u32, heights: fn(usize) -> u8) -> VirtualListComponent<StringData> {
    let mut c: VirtualListComponent<StringData> = VirtualListComponent::new(count, 64);
    c.set_view_height(view_height);
    while let Some(range) = c.cache.take_requested_range() {
        for index in range {
            let h = heights(index);
            c.cache.set_available(index, h, 1);
        }
    }
    c.refresh();
    c
}

fn press(c: &mut VirtualListComponent<StringData>, key: u16) -> EventProcessStatus {
    c.on_key_pressed(Key::from(key), '\0')
}

#[test]
fn check_component_navigation() {
    let mut c = component(100, 10, |_| 1);
    assert_eq!((c.current_item, c.top_item, c.top_item_height_offset), (0, 0, 0));
    press(&mut c, key!("Down"));
    press(&mut c, key!("PageDown"));
    assert_eq!((c.current_item, c.top_item), (11, 2));
    press(&mut c, key!("End"));
    assert_eq!((c.current_item, c.top_item), (99, 90));
    // the view can not go past the last item
    press(&mut c, key!("Ctrl+Alt+Down"));
    assert_eq!(c.top_item, 90);
    press(&mut c, key!("Home"));
    assert_eq!((c.current_item, c.top_item), (0, 0));
    assert_eq!(c.index_from_y(3), Some(3));
    assert_eq!(c.index_from_y(10), None);
    assert!(!c.set_current_item(0));
    assert!(c.set_current_item(500));
    assert_eq!(c.current_item, 99);
    // unknown keys are ignored
    assert!(press(&mut c, key!("F5")) == EventProcessStatus::Ignored);
}

#[test]
fn check_component_tall_items() {
    // every item is 3 lines high
    let mut c = component(50, 10, |_| 3);
    press(&mut c, key!("Down"));
    press(&mut c, key!("Down"));
    assert_eq!((c.current_item, c.top_item, c.top_item_height_offset), (2, 0, 0));
    // item 3 ends on line 12: the first item is partially visible (offset -2)
    press(&mut c, key!("Down"));
    assert_eq!((c.current_item, c.top_item, c.top_item_height_offset), (3, 0, -2));
    assert_eq!(c.index_from_y(0), Some(0));
    assert_eq!(c.index_from_y(1), Some(1));
    assert_eq!(c.index_from_y(9), Some(3));
    press(&mut c, key!("End"));
    assert_eq!((c.current_item, c.top_item, c.top_item_height_offset), (49, 46, -2));
    press(&mut c, key!("Ctrl+Alt+Up"));
    assert_eq!((c.top_item, c.top_item_height_offset), (46, -1));
}

#[test]
fn check_component_item_taller_than_the_view() {
    let mut c = component(5, 4, |index| if index == 2 { 10 } else { 1 });
    c.set_current_item(2);
    // the first line of the item is shown
    assert_eq!((c.top_item, c.top_item_height_offset), (2, 0));
    c.set_current_item(3);
    // item 3 is at the bottom of the view, 7 lines of item 2 are above the view
    assert_eq!((c.top_item, c.top_item_height_offset), (2, -7));
    c.set_current_item(2);
    assert_eq!((c.top_item, c.top_item_height_offset), (2, 0));
}

#[test]
fn check_component_empty() {
    let mut c = component(0, 10, |_| 1);
    assert!(press(&mut c, key!("Down")) == EventProcessStatus::Ignored);
    assert!(!c.set_current_item(5));
    assert_eq!(c.index_from_y(0), None);
}

#[test]
fn check_macro_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('same as check_create - built with virtuallistbox!')
        Screen.Assert(0x7D36B6C72F44AF6C)
        Mouse.Click(5,3,left)
        Screen.Paint('focused - scroll bars are visible, item 2 is selected')
        Screen.Assert(0x8451DF9277C64E10)
    ";
    let list = virtuallistbox!("count: 1000, l:0,t:0,r:1,b:1, flags: ScrollBars");
    run(Size::new(50, 10), script, list, simple_rows, true, false);
}

#[test]
fn check_macro_index() {
    let script = "
        { screen.visible = false }
        Screen.Paint('index: 5 - item 5 is the current item (shown at the top)')
        Screen.Assert(0x74889BEBD390D5A5)
    ";
    let list = virtuallistbox!("c: 20, l:0,t:0,r:1,b:1, flags: ScrollBars+CheckBoxes, index: 5");
    run(Size::new(60, 12), script, list, simple_rows, true, false);
}

#[test]
fn check_macro_max_item_height() {
    let script = "
        { screen.visible = false }
        Screen.Paint('mih: 2 - items have at most 2 lines')
        Screen.Assert(0xF4DFCBA81C0960D3)
    ";
    let list = virtuallistbox!("c: 50, l:0,t:0,r:1,b:1, flags: MultiLine, max-item-height: 2");
    run(Size::new(60, 20), script, list, multi_line_rows, true, true);
}

#[test]
fn check_macro_placeholders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('lt and et - custom texts for loading items and for items with errors')
        Screen.Assert(0xC4BFFE3884A7EF4B)
    ";
    let list = virtuallistbox!("c: 100, l:0,t:0,r:1,b:1, flags: CheckBoxes, lt: 'please wait', et: 'could not read this item'");
    run(Size::new(40, 10), script, list, partial_rows, false, false);
}

#[test]
fn check_macro_empty_message() {
    let script = "
        { screen.visible = false }
        Screen.Paint('same as check_empty_message - built with virtuallistbox!')
        Screen.Assert(0xEDE979EA1187C3A4)
    ";
    let list = virtuallistbox!("l:0,t:0,r:1,b:1, flags: ScrollBars, em: 'There are no items in this list - press Grow to add some'");
    run(Size::new(60, 12), script, list, simple_rows, false, true);
}
