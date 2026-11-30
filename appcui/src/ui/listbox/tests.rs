use crate::prelude::*;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x6063E984F2B99F35)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(
            layout!("d:f"),
            listbox::Flags::ScrollBars | listbox::Flags::CheckBoxes | listbox::Flags::SearchBar,
        );
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_macro_1() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x6063E984F2B99F35)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = listbox!("d:f,flags: ScrollBars+CheckBoxes+SearchBar, lsm:2");
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_macro_2() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0xB00B42A9B1771A31)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let l = listbox!("d:f,flags: ScrollBars, lsm:2, items:[Red,Gree,Blue,White,Black,Orange,Yellow,Purple]");
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_macro_3() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (White is selected,Red is the first item)')
        Screen.Assert(0xE2D9A09340BE3EFD)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:8,flags: Sizeable");
        let l = listbox!("d:f,index:3,flags: ScrollBars, lsm:2, items:[Red,Gree,Blue,White,Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_macro_4() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (White is selected,Red is the first item)')
        Screen.Assert(0xAD52FAF15DEBDF73)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:8,flags: Sizeable");
        let l = listbox!("d:f,index:3,flags: SearchBar, lsm:2, items:[Red,Gree,Blue,White,Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_movement_keys() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x6063E984F2B99F35)
        Keyboard.Press(Down)
        Screen.Paint('Item 1 selected')
        Screen.Assert(0xAC9889BE6AB84F91)
        Keyboard.Press(Down,10)
        Screen.Paint('Item 11 selected')
        Screen.Assert(0xA3883875FC9A3271)
        Keyboard.Press(PageDown)
        Screen.Paint('Item 16 selected')
        Screen.Assert(0x2FBC55EEB1DDF27F)
        Keyboard.Press(PageUp)
        Screen.Paint('Item 11 selected (first from the page)')
        Screen.Assert(0xA1ED77DFFAE5B01)
        Keyboard.Press(Home)
        Screen.Paint('Back to initial state')
        Screen.Assert(0x6063E984F2B99F35)
        Keyboard.Press(End)
        Screen.Paint('Item 99 selected')
        Screen.Assert(0xBB5E6CFADECD2695)
        Keyboard.Press(Up,2)
        Screen.Paint('Item 97 selected')
        Screen.Assert(0x7D4E807C521DA5D)
        Keyboard.Press(Enter)
        Screen.Paint('Item 97 Checked')
        Screen.Assert(0xBC6601936E1716C1)
        Keyboard.Press(Space)
        Screen.Paint('Item 97 un-Checked')
        Screen.Assert(0x7D4E807C521DA5D)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('Item 97 selected, scroll starts from item 94')
        Screen.Assert(0x485E17D81967435A)
        Keyboard.Press(Ctrl+Alt+Up,2)
        Screen.Paint('No visible selection, scroll starts from item 92')
        Screen.Assert(0x8434A20459C1FA52)
        Keyboard.Press(Ctrl+Alt+Down,4)
        Screen.Paint('Item 97 selected, scroll starts from item 95')
        Screen.Assert(0x7D4E807C521DA5D)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(
            layout!("d:f"),
            listbox::Flags::ScrollBars | listbox::Flags::CheckBoxes | listbox::Flags::SearchBar,
        );
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_horizontal_scroll_keys() {
    let script = "
        { screen.visible = false }
        Mouse.Click(20,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x48187EA7A323BEB9)
        Keyboard.Press(Right,3)
        Screen.Paint('Text: long...')
        Screen.Assert(0x91A7B533331C0C5E)
        Keyboard.Press(Right,4)
        Screen.Paint('Text ends with number 0 plus 2 spaces')
        Screen.Assert(0x7CB43A82FA003A0F)
        Keyboard.Press(Left,2)
        Screen.Paint('Text ends with number 0')
        Screen.Assert(0x4D0E74FA48AD993A)
        Keyboard.Press(Left,10)
        Screen.Paint('Back to initial state')
        Screen.Assert(0x48187EA7A323BEB9)
        Keyboard.Press(Ctrl+Alt+Right)
        Screen.Paint('(2) Text ends with number 0 plus two space')
        Screen.Assert(0x7CB43A82FA003A0F)
        Keyboard.Press(End)
        Screen.Paint('(2) Text ends with number 99 plus one space')
        Screen.Assert(0x65673E7122B34563)
        Keyboard.Press(Ctrl+Alt+Left)
        Screen.Paint('Text: My long 0 textual ...')
        Screen.Assert(0xF552C5DD89A89A58)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:35,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(
            layout!("d:f"),
            listbox::Flags::ScrollBars | listbox::Flags::CheckBoxes | listbox::Flags::SearchBar,
        );
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_horizontal_scroll_keys_no_checkboxes() {
    let script = "
        { screen.visible = false }
        Mouse.Click(20,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x8E353010059659F2)
        Keyboard.Press(Right,3)
        Screen.Paint('Text: long...')
        Screen.Assert(0xF37B858D1F32F6E6)
        Keyboard.Press(Right,4)
        Screen.Paint('Text ends with number 0 plus 2 spaces')
        Screen.Assert(0xA35208251E5B262)
        Keyboard.Press(Left,2)
        Screen.Paint('Text ends with number 0')
        Screen.Assert(0xEFA93D65A82F9DDE)
        Keyboard.Press(Left,10)
        Screen.Paint('Back to initial state')
        Screen.Assert(0x8E353010059659F2)
        Keyboard.Press(Ctrl+Alt+Right)
        Screen.Paint('(2) Text ends with number 0 plus two space')
        Screen.Assert(0xA35208251E5B262)
        Keyboard.Press(End)
        Screen.Paint('(2) Text ends with number 99 plus one space')
        Screen.Assert(0x275F91C95C024736)
        Keyboard.Press(Ctrl+Alt+Left)
        Screen.Paint('Text: My long 0 textual ...')
        Screen.Assert(0xB5EF8D0830462D7F)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:35,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(layout!("d:f"), listbox::Flags::ScrollBars);
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_search() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x6063E984F2B99F35)
        Keyboard.Press(3)
        Screen.Paint('item with number 3 selected')
        Screen.Assert(0x77F2B2A16DC57592)
        Keyboard.Press(Enter)
        Screen.Paint('item with number 13 selected')
        Screen.Assert(0x6A06D517F0AFD720)
        Keyboard.Press(Enter)
        Screen.Paint('My long 3 textual item number 14')
        Screen.Assert(0x839A3B3FE1C88B62)
        Keyboard.Press(Enter)
        Screen.Paint('item with number 23 selected')
        Screen.Assert(0xF8FAEE7802252B2B)
        Cursor.Assert(12,8)
        Keyboard.Press(4)
        Screen.Paint('item with number 34 selected')
        Screen.Assert(0xA310DECEF6DAD532)
        Cursor.Assert(13,8)
        Keyboard.Press(Enter)
        Screen.Paint('item with number 34 remains selected')
        Screen.Assert(0xA310DECEF6DAD532)
        Cursor.Assert(13,8)
        Keyboard.Press(Up)
        Screen.Paint('item with number 33 selected')
        Screen.Assert(0x321DDD364829236)
        Cursor.Assert(hidden)
        Keyboard.Press(Backspace,2)
        Screen.Paint('item with number 33 selected, nothing on filter')
        Screen.Assert(0xC67D8535BB675FCC)
        Cursor.Assert(11,8)
        Keyboard.TypeText('textual')
        Screen.Paint('99+ matches, item with number 33 remains selected')
        Screen.Assert(0xB326140771C7B175)
        Cursor.Assert(18,8)
        Keyboard.TypeText(' item')
        Screen.Paint('99+ matches, filter contains: ual item')
        Screen.Assert(0xB9D4D59DB11028AD)
        Cursor.Assert(19,8)
        Keyboard.Press(Backspace)
        Screen.Paint('99+ matches, filter contains: tual ite')
        Screen.Assert(0x557FB0D9EF43F0D4)
        Cursor.Assert(19,8)
        Keyboard.Press(Escape)
        Screen.Paint('Filter is cleared, item with number 33 remains selected')
        Screen.Assert(0xD14E71E597E07A1C)
        Cursor.Assert(hidden)
        Keyboard.Press(Escape)
        Screen.Paint('Window is closed (in non-edit mode Escape is not proccessed)')
        Screen.Assert(0x3900AF2CBDF4157D)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(
            layout!("d:f"),
            listbox::Flags::ScrollBars | listbox::Flags::CheckBoxes | listbox::Flags::SearchBar,
        );
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_resize() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x6063E984F2B99F35)
        Keyboard.TypeText('textual item')
        Screen.Paint('99+ matches, filter contains: ual item')
        Screen.Assert(0x1AAEFD071EA0A6AC)
        Cursor.Assert(19,8)    
        Mouse.Press(54,10,left)    
        Mouse.Move(53,10)
        Screen.Paint('1. resize -1')
        Screen.Assert(0x62CCB6C4ADF7A944)
        Mouse.Move(43,10)
        Screen.Paint('2. resize -11 (hscrollbar enabeled)')
        Screen.Assert(0xA613C1648737F792)
        Mouse.Move(33,10)
        Screen.Paint('3. resize -21 (hscrollbar 4 characters)')
        Screen.Assert(0xB26C43B1BE3E2AAC)
        Mouse.Move(32,10)
        Screen.Paint('4. resize -22 (searchbar: |al item 99+|)')
        Screen.Assert(0xA79F143C4D6A2A24)
        Cursor.Assert(18,8)
        Mouse.Move(30,10)
        Screen.Paint('5. resize -24 (searchbar: | item 99+|)')
        Screen.Assert(0xCC8BDA112FEA5274)
        Cursor.Assert(16,8)
        Mouse.Move(29,10)
        Screen.Paint('6. resize -25 (searchbar: |item 99+|)')
        Screen.Assert(0x8AA1B5E6E52D57FC)
        Cursor.Assert(15,8)
        Mouse.Move(28,10)
        Screen.Paint('7. resize -26 (searchbar: |tem 99+|)')
        Screen.Assert(0xA5EFB2617AC4A6D9)
        Cursor.Assert(14,8)
        Mouse.Move(27,10)
        Screen.Paint('8. resize -27 (searchbar: |l item| - count is not shown)')
        Screen.Assert(0xBD85603D712F9F21)
        Cursor.Assert(17,8)
        Mouse.Move(25,10)
        Screen.Paint('9. resize -29 (searchbar: |item| - count is not shown)')
        Screen.Assert(0x10203BA9F674373C)
        Cursor.Assert(15,8)
        Mouse.Move(23,10)
        Screen.Paint('10. resize -31 (searchbar is not visible)')
        Screen.Assert(0x815B0867843C1DE0)
        Cursor.Assert(hidden)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:1,t:1,b:1,r:1");
        let mut l = ListBox::new(
            layout!("d:f"),
            listbox::Flags::ScrollBars | listbox::Flags::CheckBoxes | listbox::Flags::SearchBar,
        );
        for i in 0..100 {
            l.add(&format!("My long {} textual item number {}", i % 11, i));
        }
        l.set_components_toolbar_margins(2, 0);
        p.add(l);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_search_ignore_case() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xB158DD83CDC989A2)
        Keyboard.TypeText('green')
        Screen.Paint('4 matches, all green (now at Green)')
        Screen.Assert(0x82A41F9E2DCA2055)
        Cursor.Assert(14,10)
        Keyboard.Press(Enter)
        Screen.Paint('4 matches, all green (now at dark green)')
        Screen.Assert(0x1A61E75B7D994F7E)
        Cursor.Assert(14,10)
        Keyboard.Press(Enter)
        Screen.Paint('4 matches, all green (now at light GREEn)')
        Screen.Assert(0x8C1D65C5086980E9)
        Cursor.Assert(14,10)
        Keyboard.Press(Enter)
        Screen.Paint('4 matches, all green (now at Special GrEeN)')
        Screen.Assert(0xB1A0CB915D5EC26D)
        Cursor.Assert(14,10)
        Keyboard.Press(Enter)
        Screen.Paint('4 matches, all green (back to initial Green)')
        Screen.Assert(0x82A41F9E2DCA2055)
        Cursor.Assert(14,10)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let l = listbox!("d:f,flags: ScrollBars+CheckBoxes+SearchBar, lsm:2, items:[Red,Green,'dark green', 'light GREEn',White,'Special GrEeN',Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_search_use_space() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0x711F311CB5D1D016)
        Keyboard.Press(Space)
        Screen.Paint('Red is checked')
        Screen.Assert(0xA2566D97A4924322)
        Keyboard.Press(K)
        Screen.Paint('Edit mode - dark green is selected (2 matches)')
        Screen.Assert(0xB7E19FA73A5AFB7A)
        Keyboard.Press(Backspace)
        Keyboard.Press(Space)
        Screen.Paint('Edit mode - dark green is selected (3 matches that contain space)')
        Screen.Assert(0x716D450967818537)
        Keyboard.Press(Down)
        Keyboard.Press(Space)
        Screen.Paint('Normal mode - light green is checked')
        Screen.Assert(0x9EC9834D8A0DDBB8)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let l = listbox!("d:f,flags: ScrollBars+CheckBoxes+SearchBar, lsm:2, items:[Red,Green,'dark green', 'light green',White,'Special Greeb',Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events=ListBoxEvents, internal: true)]
    struct MyWin {
        lbox: Handle<ListBox>,
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'Colors',a:c,w:60,h:10,flags:Sizeable"),
                lbox: Handle::None,
                log: Handle::None,
            };
            let mut vs = vsplitter!("25%,d:f");
            w.lbox = vs.add(
                vsplitter::Panel::Left,
                listbox!(
                    "d:f,flags: ScrollBars+CheckBoxes+SearchBar,items:['Red','Green','Blue','Yellow','Black','White'],tsm:4,lsm:1"
                ),
            );
            let mut p = panel!("caption:'Event logs',d:f,type: TopBar");
            w.log = p.add(listbox!("d:f,flags: ScrollBars+SearchBar+AutoScroll, lsm:1"));
            vs.add(vsplitter::Panel::Right, p);
            w.add(vs);
            w
        }
    }
    impl ListBoxEvents for MyWin {
        fn on_current_item_changed(&mut self, handle: Handle<ListBox>, index: usize) -> EventProcessStatus {
            if self.lbox == handle {
                let idx = self.control(self.lbox).map(|l| l.index()).unwrap_or(usize::MAX);
                // idx should be the sae of index
                assert_eq!(idx, index);
                let h = self.log;
                if let Some(log) = self.control_mut(h) {
                    let idx = log.count() + 1;
                    log.add(&format!("{idx} => Current item changed to index: {index}"));
                }
            }
            EventProcessStatus::Processed
        }

        fn on_item_checked(&mut self, handle: Handle<ListBox>, index: usize, checked: bool) -> EventProcessStatus {
            if self.lbox == handle {
                let correct_checked = self.control(self.lbox).map(|l| l.item(index).unwrap().is_checked()==checked).unwrap_or(false);
                assert!(correct_checked);
                let h = self.log;
                if let Some(log) = self.control_mut(h) {
                    log.add(&format!(
                        "Item with index: {} is {}",
                        index,
                        if checked { "checked" } else { "unchecked" }
                    ));
                }
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x869E551D2A656160)
        Keyboard.Press(Down)
        Screen.Paint('One item in log')
        Screen.Assert(0x79F6E686682C941E)
        Keyboard.Press(Space)
        Screen.Paint('two items in log')
        Screen.Assert(0xD180C851FE95ADD1)
        Keyboard.Press(Space)
        Screen.Paint('three items in log')
        Screen.Assert(0x6B1BBAB7CC71CFC9)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_autoscroll() {
    #[Window(events=ButtonEvents, internal: true)]
    struct MyWin {
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'AutoScroll',a:c,w:60,h:10"),
                log: Handle::None,
            };
            w.log = w.add(listbox!("x:50%,y:0,w:50%,h:100%,flags: ScrollBars+CheckBoxes+SearchBar+AutoScroll"));
            w.add(button!("Inc,x:1,y:1,w:10"));
            w
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let h = self.log;
            if let Some(log) = self.control_mut(h) {
                let idx = log.count() + 1;
                log.add(&format!("Item {idx}"));
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0x50250C606662391B)
        Keyboard.Press(Enter)
        Screen.Paint('Items: 1')
        Screen.Assert(0x4F9BCD302EA34064)
        Keyboard.Press(Enter,5)
        Screen.Paint('Items: 6')
        Screen.Assert(0xB3C12E90A284F20)
        Keyboard.Press(Enter,10)
        Screen.Paint('Items: 16 (last item index is 16)')
        Screen.Assert(0x87CEEDA275074E5F)
        Keyboard.Press(Tab)
        Screen.Paint('ListBox is focused and has vscroll enabled and position to last char')
        Screen.Assert(0x2BA891709571BF8D)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_clear() {
    #[Window(events=ButtonEvents, internal: true)]
    struct MyWin {
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'AutoScroll',a:c,w:60,h:10"),
                log: Handle::None,
            };
            w.log = w.add(listbox!(
                "x:50%,y:0,w:50%,h:100%,flags: ScrollBars+CheckBoxes, items=[1,2,3,4,5,6,7,8,9,10]"
            ));
            w.add(button!("Clear,x:1,y:1,w:10"));
            w
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let h = self.log;
            if let Some(log) = self.control_mut(h) {
                log.clear();
                log.sort(); // this wil do nothing, but will force the execution through a different path
                log.sort_by(|a, b| b.text().cmp(a.text())); // this wil do nothing, but will force the execution through a different path
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xF6AD8317293168DA)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox has scrollbar and is focused')
        Screen.Assert(0x88628681D2D53749)
        Keyboard.Press(End)
        Screen.Paint('Listbox has scrollbar - last element selected')
        Screen.Assert(0xDAB730F14A7DCA4E)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('Listbox is cleared')
        Screen.Assert(0xC86821FC74AB4BA)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox has inactive vertical scrollbar')
        Screen.Assert(0xB80B6F0694BA7F8B)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_autoscroll_on_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (15 should be selected and on the bottom of the window)')
        Screen.Assert(0x64D5987E9F212984)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let l = listbox!("d:f,flags: ScrollBars+AutoScroll, lsm:2, items:[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]");
        w.add(l);
        w
    }).run().unwrap();
}


#[test]
fn check_empty_list_message() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x5D6BE4A96323ECD6)
        Keyboard.Press(Tab);
        Screen.Paint('Width focus')    
        Screen.Assert(0x3D264DF35A9248A9)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:10,t:1,b:1,r:1");
        let mut l = listbox!("d:f,flags: ScrollBars+CheckBoxes+SearchBar, lsm:2");
        l.set_empty_message("No items in the list. Insert some items by pressing the 'Add' button.");
        p.add(l);
        w.add(p);
        w.add(button!("Add,x:1,y:1,w:7,type:flat"));
        w
    }).run().unwrap();
}


#[test]
fn check_empty_list_message_with_macro() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state')
        Screen.Assert(0xA2D72BDE0BE182DC)
        Keyboard.Press(Tab);
        Screen.Paint('Width focus')    
        Screen.Assert(0x36162E7E39B5F673)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:10,t:1,b:1,r:1");
        let l = listbox!("d:f,flags: ScrollBars+CheckBoxes+SearchBar, lsm:2, em='No items in the list. Insert some items by pressing the <Add> button.'");
        p.add(l);
        w.add(p);
        w.add(button!("Add,x:1,y:1,w:7,type:flat"));
        w
    }).run().unwrap();
}

#[test]
fn check_sort() {
    #[Window(events=ButtonEvents, internal: true)]
    struct MyWin {
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'Sort',a:c,w:60,h:10"),
                log: Handle::None,
            };
            w.log = w.add(listbox!(
                "x:50%,y:0,w:50%,h:100%,flags: ScrollBars+CheckBoxes, items=[Red,Green,Blue,Yellow,Black,White,Orange,Purple]"
            ));
            w.add(button!("Sort,x:1,y:1,w:10"));
            w
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let h = self.log;
            if let Some(log) = self.control_mut(h) {
                log.sort();
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xC02891D8E535215)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox has scrollbar and is focused')
        Screen.Assert(0xE86843629485A14D)
        Keyboard.Press(Down,3)
        Screen.Paint('Yellow is selected')
        Screen.Assert(0x19199C80DA1101F2)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('List is sorted')
        Screen.Assert(0x1C8CADCF8F9DBA81)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox is sorted, Yellow is selected')
        Screen.Assert(0x14EC25C01F6E20A6)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_sort_by() {
    #[Window(events=ButtonEvents, internal: true)]
    struct MyWin {
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'Sort',a:c,w:60,h:10"),
                log: Handle::None,
            };
            w.log = w.add(listbox!(
                "x:50%,y:0,w:50%,h:100%,flags: ScrollBars+CheckBoxes, items=[Red,Green,Blue,Yellow,Black,White,Orange,Purple]"
            ));
            w.add(button!("Sort,x:1,y:1,w:10"));
            w
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let h = self.log;
            if let Some(log) = self.control_mut(h) {
                log.sort_by(|a, b| a.text().len().cmp(&b.text().len()));
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xC02891D8E535215)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox has scrollbar and is focused')
        Screen.Assert(0xE86843629485A14D)
        Keyboard.Press(Down,3)
        Screen.Paint('Yellow is selected')
        Screen.Assert(0x19199C80DA1101F2)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('List is sorted (based on length: Red,Blue,Greem,Black,White,Yellow,Orange,Purple)')
        Screen.Assert(0xEC290E75D5C9A6C9)
        Keyboard.Press(Tab)
        Screen.Paint('Listbox is sorted, Yellow is selected')
        Screen.Assert(0x7793BA7F95CF1B06)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_empty_highlight_selected_when_inactive() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state (1st item highlighed)')
        Screen.Assert(0x8BF3E970899BE985)
        Keyboard.Press(Tab);
        Screen.Paint('Width focus (first item)')    
        Screen.Assert(0xE06F3CA0C8FEC6E9)
        Keyboard.Press(Down,3)
        Screen.Paint('Width focus (4th item)')    
        Screen.Assert(0x967F46130D49EB19)
        Keyboard.Press(Tab)
        Screen.Paint('Button has focus (4th item is highlighet)')    
        Screen.Assert(0x791D611DAE470635)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:10,t:1,b:1,r:1");
        let l = listbox!("d:f,flags: ScrollBars+HighlightSelectedItemWhenInactive, lsm:2, items=[1,2,3,4,5,6,7,8,9,10]");
        p.add(l);
        w.add(p);
        w.add(button!("Add,x:1,y:1,w:7,type:flat"));
        w
    }).run().unwrap();
}

#[test]
fn check_empty_highlight_selected_when_inactive_2() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,3,left)
        Screen.Paint('Initial state (1st item highlighed)')
        Screen.Assert(0xD162FF2B84F7A4D5)
        Keyboard.Press(Tab);
        Screen.Paint('Width focus (first item)')    
        Screen.Assert(0x6001DC468E08D2F1)
        Keyboard.Press(Down,3)
        Screen.Paint('Width focus (4th item)')    
        Screen.Assert(0x206A093518CCEB39)
        Keyboard.Press(Tab)
        Screen.Paint('Button has focus (4th item is highlighet)')    
        Screen.Assert(0xABD626D0EDE05CAD)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let mut p = panel!("Test,l:10,t:1,b:1,r:1");
        let l = listbox!("d:f,flags: ScrollBars+HighlightSelectedItemWhenInactive+CheckBoxes, lsm:2, items=[1,2,3,4,5,6,7,8,9,10]");
        p.add(l);
        w.add(p);
        w.add(button!("Add,x:1,y:1,w:7,type:flat"));
        w
    }).run().unwrap();
}

#[test]
fn check_items_checked_with_mouse() {
    #[Window(events=ListBoxEvents, internal: true)]
    struct MyWin {
        lbox: Handle<ListBox>,
        log: Handle<ListBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title:'Colors',a:c,w:60,h:10,flags:Sizeable"),
                lbox: Handle::None,
                log: Handle::None,
            };
            let mut vs = vsplitter!("25%,d:f");
            w.lbox = vs.add(
                vsplitter::Panel::Left,
                listbox!(
                    "d:f,flags: ScrollBars+CheckBoxes+SearchBar,items:['Red','Green','Blue','Yellow','Black','White'],tsm:4,lsm:1"
                ),
            );
            let mut p = panel!("caption:'Event logs',d:f,type: TopBar");
            w.log = p.add(listbox!("d:f,flags: ScrollBars+SearchBar+AutoScroll, lsm:1"));
            vs.add(vsplitter::Panel::Right, p);
            w.add(vs);
            w
        }
    }
    impl ListBoxEvents for MyWin {

        fn on_item_checked(&mut self, handle: Handle<ListBox>, index: usize, checked: bool) -> EventProcessStatus {
            if self.lbox == handle {
                let h = self.log;
                let cnt = self.control(self.lbox).map(|l| l.count_checked()).unwrap_or(0);
                let log_cnt = self.control(self.log).map(|l| l.count_checked()).unwrap_or(usize::MAX);
                // log does not have the Checkboxes flag set up --> so count_check() should return 0
                assert_eq!(log_cnt,0);
                if let Some(log) = self.control_mut(h) {
                    log.add(&format!(
                        "Item with index: {} is {}",
                        index,
                        if checked { "checked" } else { "unchecked" }
                    ));
                    log.add(&format!("Total checked items: {cnt}"));
                    
                }
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Mouse.Click(10,1,left)
        Screen.Paint('Initial state')
        Screen.Assert(0x869E551D2A656160)
        Mouse.Click(1,2,left)
        Screen.Paint('Checked: Green, ItemsChecked: 1')
        Screen.Assert(0xAE2962CC9B98DAFB)
        Mouse.Click(1,4,left)
        Screen.Paint('Checked: Green,Yellow, ItemsChecked: 2')
        Screen.Assert(0x9DD60AF5535A49CC)
        Mouse.Click(1,5,left)
        Screen.Paint('Checked: Green,Yellow,Black, ItemsChecked: 3')
        Screen.Assert(0x139815234DC93155)
        Mouse.Click(1,5,left)
        Screen.Paint('Checked: Green,Yellow, ItemsChecked: 2')
        Screen.Assert(0x6855A969D5D764BC)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_scroll_from_scrollbar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (White is selected,Red is the first item)')
        Screen.Assert(0x77D7DB5C1EE81C58)
        Mouse.Click(29,7,left)
        Screen.Paint('Scroll: Green -> Yellow')
        Screen.Assert(0x24ADD0AFDD88A744)
        Mouse.Click(29,7,left)
        Screen.Paint('Scroll: Blue -> Purple')
        Screen.Assert(0xC761A8E1BB84BA1E)
        Mouse.Click(20,5,left)
        Screen.Paint('Scroll: Blue -> Purple, selected: Orange')
        Screen.Assert(0x4718103A7AA79E79)
        Mouse.Click(29,2,left)
        Screen.Paint('Scroll: Green -> Yellow')
        Screen.Assert(0x576DA8ED102C4F24)
        Mouse.Click(29,2,left)
        Screen.Paint('Scroll: Red -> Orange')
        Screen.Assert(0x9C13452BDE1FBA10)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:20,h:8,flags: Sizeable");
        let l = listbox!("d:f,flags: ScrollBars, lsm:2, items:[Red,Green,Blue,White,Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_scroll_from_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (White is selected,Red is the first item)')
        Screen.Assert(0x77D7DB5C1EE81C58)
        Mouse.Scroll(20,5,down,1)
        Screen.Paint('Scroll down by wheel: Green->Yellow')
        Screen.Assert(0x92DB91CD71A7864F)
        Mouse.Scroll(20,5,down,1)
        Screen.Paint('Scroll down by wheel: Blue->Purple')
        Screen.Assert(0xB63121D5EC6EF23D)
        Mouse.Scroll(20,5,down,1)
        Screen.Paint('Scroll down by wheel: Blue->Purple')
        Screen.Assert(0xB63121D5EC6EF23D)
        Mouse.Scroll(20,5,up,1)
        Screen.Paint('Scroll down by wheel: Green->Yellow')
        Screen.Assert(0x92DB91CD71A7864F)
        Mouse.Scroll(20,5,up,100)
        Screen.Paint('Back to initial state')
        Screen.Assert(0x77D7DB5C1EE81C58)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:20,h:8,flags: Sizeable");
        let l = listbox!("d:f,flags: ScrollBars, lsm:2, items:[Red,Green,Blue,White,Black,Orange,Yellow,Purple]");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_search_enter_on_empty_or_cleared_list_does_not_overflow() {
    // Empty list: pos is the usize::MAX "no selection" sentinel.
    // Typing a character enters search/edit mode; Enter used to overflow on `pos + 1`.
    let mut empty = ListBox::new(layout!("d:f"), listbox::Flags::SearchBar);
    assert_eq!(empty.count(), 0);
    assert_eq!(empty.index(), usize::MAX);
    assert!(OnKeyPressed::on_key_pressed(&mut empty, Key::from('a'), 'a') == EventProcessStatus::Processed);
    assert!(OnKeyPressed::on_key_pressed(&mut empty, Key::from(KeyCode::Enter), 0 as char) == EventProcessStatus::Processed);
    assert_eq!(empty.count(), 0);
    assert_eq!(empty.index(), usize::MAX);

    // After clear(), pos is reset to the same sentinel.
    let mut cleared = ListBox::new(layout!("d:f"), listbox::Flags::SearchBar);
    cleared.add("one");
    cleared.add("two");
    assert_eq!(cleared.index(), 0);
    cleared.clear();
    assert_eq!(cleared.count(), 0);
    assert_eq!(cleared.index(), usize::MAX);
    assert!(OnKeyPressed::on_key_pressed(&mut cleared, Key::from('a'), 'a') == EventProcessStatus::Processed);
    assert!(OnKeyPressed::on_key_pressed(&mut cleared, Key::from(KeyCode::Enter), 0 as char) == EventProcessStatus::Processed);
    assert_eq!(cleared.count(), 0);
    assert_eq!(cleared.index(), usize::MAX);
}

#[test]
fn check_search_enter_on_empty_list_ui() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial empty list')
        Screen.Assert(0x66C560163CE331EB)
        Keyboard.TypeText('a')
        Screen.Paint('Search mode with letter a')
        Screen.Assert(0x1F2C0EA31A130551)
        Keyboard.Press(Enter)
        Screen.Paint('Enter in search mode on empty list (no overflow)')
        Screen.Assert(0x1F2C0EA31A130551)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:11,flags: Sizeable");
        let l = ListBox::new(layout!("d:f"), listbox::Flags::SearchBar);
        w.add(l);
        w
    }).run().unwrap();
}