use crate::{prelude::*, ui};

use super::{
    toolbar::{self, GroupPosition},
    Window,
};

#[test]
fn check_window_just_title() {
    let script = "
        { screen.visible = false }
        // expect: ╔═════ 123456 ═════╗
        Screen.Paint('123456 centered')
        Screen.Assert(0x87AACF295BE859E6)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("123456", layout!("a:c,w:20,h:10"), window::Flags::NoCloseButton))
        .run()
        .unwrap();
}

#[test]
fn check_window_pos() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Centered')
        Screen.Assert(0x361C1A2F695D024B)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| Window::new("Centered", layout!("a:c,w:30,h:8"), window::Flags::NoCloseButton))
        .run()
        .unwrap();
}

#[test]
fn check_window_pos_using_layout_builder() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Centered')
        Screen.Assert(0x361C1A2F695D024B)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::new(
                "Centered",
                LayoutBuilder::new().width(30).height(8).alignment(Alignment::Center).build(),
                window::Flags::NoCloseButton,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_left_aligned_title() {
    let script = "
        { screen.visible = false }
        Screen.Paint('borderless title starts at the left')
        Screen.Assert(0x83A4065E30EE721A)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "123456",
                layout!("a:c,w:20,h:10"),
                window::Flags::NoCloseButton,
                window::Type::Borderless,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_just_large_title() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ 0123456789ABCD ═╗
        Screen.Paint('0123456789ABCD centered')
        Screen.Assert(0x21339488E2980718)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("0123456789ABCD", layout!("a:c,w:20,h:10"), window::Flags::NoCloseButton))
        .run()
        .unwrap();
}
#[test]
fn check_window_just_oversized_title() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ 01234...CDEFGH ═╗
        Screen.Paint('012345...BCDEFGH')
        Screen.Assert(0x8AD5C306676ACF04)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("0123456789ABCDEFGH", layout!("a:c,w:20,h:10"), window::Flags::NoCloseButton))
        .run()
        .unwrap();
}
#[test]
fn check_window_title() {
    let script = "
        { screen.visible = false }
        //expect:  ╔════ Title ════[x]╗
        Screen.Paint('title')
        Screen.Assert(0xA0CFD68A45B1786C)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_full_title_1() {
    let script = "
        { screen.visible = false }
        // expect:  ╔═ 1234567890A ═[x]╗
        Screen.Paint('full title')
        Screen.Assert(0xF410B9650F4ADF18)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("1234567890A", layout!("a:c,w:20,h:10"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_full_title_2() {
    let script = "
        { screen.visible = false }
        //expect: ╔════ Title ════[x]╗
        Screen.Paint('full title')
        Screen.Assert(0xA0CFD68A45B1786C)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_full_title_3() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ ABC ═[x]╗
        Screen.Paint('full title')
        Screen.Assert(0xEEBF652BB26E9C4C)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("ABC", layout!("a:c,w:12,h:8"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_title_close_button_and_minimize_button() {
    let script = "
        { screen.visible = false }
        //expect: ╔[↑]══ 123456 ══[x]╗
        Screen.Paint('full title')
        Screen.Assert(0xEF7A5C3AFD21BD32)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("123456", layout!("a:c,w:20,h:8"), window::Flags::Sizeable))
        .run()
        .unwrap();
}
#[test]
fn check_window_minimize_title_1() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ ABCD...IJKL ═[x]╗
        Screen.Paint('Title = ABCD...IJKL')
        Screen.Assert(0x671DB3CA4AD392AE)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("ABCDEFGHIJKL", layout!("a:c,w:20,h:10"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_minimize_title_2() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ AB...KL ═[x]╗
        Screen.Paint('Title = AB...KL')
        Screen.Assert(0x7F7F1F564130F50E)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("ABCDEFGHIJKL", layout!("a:c,w:16,h:8"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_minimize_title_3() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ A...L ═[x]
        Screen.Paint('Title = A...L')
        Screen.Assert(0x6CB0EAB5DDA0E087)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("ABCDEFGHIJKL", layout!("a:c,w:14,h:6"), window::Flags::None))
        .run()
        .unwrap();
}
#[test]
fn check_window_minimize_title_4() {
    let script = "
        { screen.visible = false }
        //expect: ╔═ A…L ═[x]╗
        Screen.Paint('Short title')
        Screen.Assert(0x3A1C142AE9968A2F)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| Window::new("ABCDEFGHIJKL", layout!("a:c,w:12,h:6"), window::Flags::None))
        .run()
        .unwrap();
}

#[test]
fn check_multiple_items_top_bar() {
    let script = "
    { screen.visible = false }
    //expect on top   : ╔[↑]═[F1]═[ABC]═[Lb-1|Lb-2]═[Single]═══ Title ═══[AB]═[Lb-2|Lb-1]═[x]╗
    //expect on bottom: ╚[Lb-1|Lb-2]═[Single]══════════════════════════════[AB]═[Lb-2|Lb-1]═─┘
    Screen.Paint('Multiple items on top and bottom bar')
    //Screen.Assert(0x3F0441B8433D629B)
    ";
    App::new()
        .size(Size::new(80, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:70,h:10"), window::Flags::Sizeable);
            w.set_tag("ABC");
            w.set_hotkey(key!("F1"));
            let g = w.toolbar().create_group(GroupPosition::TopLeft);
            w.toolbar().add(g, toolbar::Label::new("Lb-1"));
            w.toolbar().add(g, toolbar::Label::new("Lb-2"));
            let g = w.toolbar().create_group(GroupPosition::TopLeft);
            w.toolbar().add(g, toolbar::Label::new("Single"));
            let g = w.toolbar().create_group(GroupPosition::TopRight);
            w.toolbar().add(g, toolbar::Label::new("Lb-1"));
            w.toolbar().add(g, toolbar::Label::new("Lb-2"));
            let g = w.toolbar().create_group(GroupPosition::TopRight);
            w.toolbar().add(g, toolbar::Label::new("AB"));
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            w.toolbar().add(g, toolbar::Label::new("Lb-1"));
            w.toolbar().add(g, toolbar::Label::new("Lb-2"));
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            w.toolbar().add(g, toolbar::Label::new("Single"));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::Label::new("Lb-1"));
            w.toolbar().add(g, toolbar::Label::new("Lb-2"));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::Label::new("AB"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_tag_1() {
    let script = "
        { screen.visible = false }
        //expect: ╔[AB]══ Title ══[x]╗
        Screen.Paint('Tag=AB + Title')
        Screen.Assert(0x3A2846E4BAE2A1A1)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("AB");
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_tag_2() {
    let script = "
        { screen.visible = false }
        //expect: ╔[ABCD]═ Title ═[x]╗
        Screen.Paint('title should be visible')
        Screen.Assert(0xE2CB87CCC6FD9E4A)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("ABCD");
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_tag_and_split_title_1() {
    let script = "
        { screen.visible = false }
        // expect: ╔[ABCDE]═ T…le ═[x]╗
        Screen.Paint('title split with 3 special chars')
        Screen.Assert(0x34902E0B6D58F035)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("ABCDE");
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_tag_and_split_title_2() {
    let script = "
        { screen.visible = false }
        //expect: ╔[ABCDEF]═ T…e ═[x]╗
        Screen.Paint('╔[ABCDEF]═ T…e ═[x]╗')
        Screen.Assert(0xA52995587B045766)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("ABCDEF");
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_tag_and_title_first_letter() {
    let script = "
        { screen.visible = false }
        //expect: ╔[ABCDEFG]═ T… ═[x]╗
        Screen.Paint('title first letter and special char with 3 points')
        Screen.Assert(0x6F914F802B3B7B5D)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("ABCDEFG");
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_tag_and_title_not_visible() {
    let script = "
        { screen.visible = false }
        //expect: ╔[ABCDEFGH]═════[x]╗
        Screen.Paint('title not visible')
        Screen.Assert(0xA2C91CB6A1484009)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_tag("ABCDEFGH");
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_title_pos_recompute() {
    #[Window(events = ToolBarEvents,internal = true)]
    struct MyWin {
        info: Handle<toolbar::Label>,
        change_info: Handle<toolbar::Button>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("12345678", layout!("a:c,w:30,h:8"), window::Flags::None),
                info: Handle::None,
                change_info: Handle::None,
            };
            let g = me.toolbar().create_group(GroupPosition::TopLeft);
            me.info = me.toolbar().add(g, toolbar::Label::new("?"));
            let g = me.toolbar().create_group(GroupPosition::BottomLeft);
            me.change_info = me.toolbar().add(g, toolbar::Button::new("&Change Info Size"));
            me
        }
    }
    impl ToolBarEvents for MyWin {
        fn on_button_clicked(&mut self, handle: Handle<toolbar::Button>) -> EventProcessStatus {
            if handle == self.change_info {
                let h = self.info;
                self.toolbar().get_mut(h).unwrap().set_content("ABCDEFGHI");
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        // expect on top:    ╔[?]══════ 12345678 ══════[x]╗
        // expect on bottom: ╚[Change Info Size]══════════╝ 
        Screen.Paint('initial state')
        Screen.Assert(0xB64C88B7BC1DE1B2)
        Mouse.Click(20,8,left)
        // expect on top: ╔[ABCDEFGHI]══ 12345678 ══[x]╗
        Screen.Paint('after click on button --> title move to right (MOUSE is OVER)')
        Screen.Assert(0x2524C7C64CAF6368)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_hotkey_1() {
    let script = "
        { screen.visible = false }
        //expect: ╔[F1]══ Title ══[x]╗
        Screen.Paint('hotkey')
        Screen.Assert(0x4454159FD9AA73E9)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_hotkey(key!("Alt+F1"));
            w
        })
        .run()
        .unwrap();
}
#[test]
fn check_window_hotkey_2() {
    let script = "
        { screen.visible = false }
        //expect: ╔[Enter]═ T…le ═[x]╗
        Screen.Paint('hotkey')
        Screen.Assert(0xC9D2F0E450475385)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_hotkey(KeyCode::Enter);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_hotkey_and_tag() {
    let script = "
        { screen.visible = false }
        //expect: ╔[1]═[XYZ]═ T… ═[x]╗
        Screen.Paint('hotkey & tag')
        Screen.Assert(0x8F6D9DF3500A2D7A)
    ";
    App::new()
        .size(Size::new(20, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:20,h:10"), window::Flags::None);
            w.set_hotkey(key!("Alt+1"));
            w.set_tag("XYZ");
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_resize() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x4BA8D83661491642)
        Mouse.Move(39,7)
        Screen.Paint('over the resize handler')
        Screen.Assert(0x4104D1AD861DF6F6)
        Mouse.Press(39,7,left)
        Screen.Paint('click on resize handler')
        Screen.Assert(0x20EFD3353E8B662E)
        Mouse.Move(41,8)
        Screen.Paint('resized')
        Screen.Assert(0xF03C109AE54A7CC2)
        Mouse.Move(51,8)
        Screen.Paint('even bigger')
        Screen.Assert(0x33208E261BC024C6)
        Mouse.Move(47,6)
        Screen.Paint('smaller')
        Screen.Assert(0x1DEAE376D9FCDF6)
        Mouse.Release(47,6,left)
        Screen.Paint('after release of left button')
        // since mouse is still over the window corner, the window corner should be selected after the left button is released
        Screen.Assert(0x24D38D8CA6584432)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:20,h:5"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

#[test]
fn check_window_move() {
    let script = "
        { screen.visible = false }
        Mouse.Move(30,3)
        Screen.Paint('over the title')
        Screen.Assert(0xB13AACDBDB5FD18C)
        Mouse.Press(30,3,left)
        Screen.Paint('press on window title')
        Screen.Assert(0xA1C4D2F2B8B883A8)
        Mouse.Move(15,1)
        Screen.Paint('window moved')
        Screen.Assert(0x67671A5381A27E24)
        Mouse.Move(1,1)
        Screen.Paint('window moved outside')
        Screen.Assert(0x31A5BA52AA70667B)
        Mouse.Release(1,1,left)
        Screen.Paint('after release of left mouse button')
        Screen.Assert(0x22B329EC1888AB5E)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:21,h:5"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

#[test]
fn check_window_move_2() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xB1471A30B30F5C6C)
        Mouse.Drag(30,3,35,5)
        Screen.Paint('window was moved')
        Screen.Assert(0x419533D4BBEFE538)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:20,h:5"), window::Flags::None))
        .run()
        .unwrap();
}

#[test]
fn check_window_on_layout_changed() {
    #[Window(events = WindowEvents,internal = true)]
    struct MyWin {
        info: Handle<Label>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:40,h:7"), window::Flags::Sizeable),
                info: Handle::None,
            };
            me.info = me.add(Label::new("", layout!("x:1,y:1,w:36,h:3")));
            me
        }
    }
    impl WindowEvents for MyWin {
        fn on_layout_changed(&mut self, old_layout: Rect, new_layout: Rect) {
            let label_handle = self.info;
            let size = self.size();
            let client_size = self.client_size();
            if let Some(label) = self.control_mut(label_handle) {
                label.set_caption(
                    format!(
                        "Previous rect : {},{} - {}x{}\nNew rect      : {},{} - {}x{}\nClient size   : {}x{}",
                        old_layout.left(),
                        old_layout.top(),
                        old_layout.width(),
                        old_layout.height(),
                        new_layout.left(),
                        new_layout.top(),
                        new_layout.width(),
                        new_layout.height(),
                        client_size.width,
                        client_size.height
                    )
                    .as_str(),
                );
            }
            assert!(size.width == new_layout.width());
            assert!(size.height == new_layout.height());
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial (pos=10,2 with 40x7)')
        Screen.Assert(0x303678F286D0D033)
        Mouse.Move(49,8)
        Mouse.Press(49,8,left)
        Mouse.Move(51,9)
        Mouse.Release(51,9,left)
        Screen.Paint('Resize to 51x9')
        Screen.Assert(0xEA3976FE4B283B6E)
        Mouse.Move(28,2)
        Mouse.Press(28,2,left)
        Mouse.Move(26,1)
        Mouse.Release(26,1,left)
        Screen.Paint('Move to 8,1 with 42x8 size')
        Screen.Assert(0xA79AF7FBE4808C6A)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_on_activate_deactivate() {
    #[Window(events = WindowEvents,internal = true)]
    struct MyWin {
        info: Handle<Label>,
    }
    impl MyWin {
        fn new(layout: Layout) -> Self {
            let mut me = Self {
                base: Window::new("Win", layout, window::Flags::None),
                info: Handle::None,
            };
            me.info = me.add(Label::new("<no-state>", layout!("x:1,y:1,w:16")));
            me
        }
    }
    impl WindowEvents for MyWin {
        fn on_activate(&mut self) {
            let h = self.info;
            if let Some(label) = self.control_mut(h) {
                label.set_caption("Activated");
            }
        }

        fn on_deactivate(&mut self) {
            let h = self.info;
            if let Some(label) = self.control_mut(h) {
                label.set_caption("Deactivated");
            }
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (left=no-state,right=activated)')
        Screen.Assert(0x28340BCAB3DD9C4E)
        Mouse.Click(10,1,left)
        Screen.Paint('left=activated, right=deactivated')
        Screen.Assert(0x9D3DA7A748B1F238)
        Mouse.Click(40,1,left)
        Screen.Paint('left=deactivated, right=activated')
        Screen.Assert(0xBFA2B90246E3753C)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| MyWin::new(layout!("x:1,y:1,w:25,h:6")))
        .window(|| MyWin::new(layout!("x:30,y:1,w:25,h:6")))
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_label() {
    let script = "
        { screen.visible = false }
        //expect on bottom: ╚[Label 1|Label 2]════════════[Label 3]╝
        Screen.Paint('multiple label')
        Screen.Assert(0xDF61C8FA80CF037F)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::None);
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            let l = toolbar::Label::new("Label 1");
            assert_eq!(l.caption(), "Label 1");
            w.toolbar().add(g, l);
            w.toolbar().add(g, toolbar::Label::new("Label 2"));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::Label::new("Label 3"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_label_tooltip() {
    let script = "
        { screen.visible = false }
        Mouse.Move(12,8)
        Screen.Paint('Tooltip shown for the first label')
        Screen.Assert(0xAA0FA9F4B624EF51)
        Mouse.Move(22,8)
        Screen.Paint('Tooltip shown for the second label')
        Screen.Assert(0x1983A71F1BB817BD)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::None);
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            let mut l = toolbaritem!("first,type:label");
            l.set_tooltip("A toolbar label");
            w.toolbar().add(g, l);
            w.toolbar().add(g, toolbaritem!("second,type:label,tooltip:'second tooltip'"));
            w.toolbar().add(g, toolbaritem!("caption:hidden,type:label,visible:false"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_button() {
    let script = "
        { screen.visible = false }
        // expect on bottom: ╚[Start|Stop]════════════════════[Exit]╝
        Screen.Paint('buttons')
        Screen.Assert(0xDF332807DB1EA7F9)
        Mouse.Move(16,8)
        Screen.Paint('Mouse on button start')
        Screen.Assert(0x393CEF7541C6CAC3)
        Mouse.Move(21,8)
        Screen.Paint('Mouse on button stop')
        Screen.Assert(0x79F3F04E3DCFA549)
        Mouse.Press(21,8,left)
        Screen.Paint('Mouse press over stop button')
        Screen.Assert(0x1128DAD41B3E99B9)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::None);
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            w.toolbar().add(g, toolbar::Button::new("Start"));
            w.toolbar().add(g, toolbar::Button::new("Stop"));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::Button::new("Exit"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_button_click() {
    #[Window(events = ToolBarEvents, internal = true)]
    struct MyWin {
        increase_button: Handle<toolbar::Button>,
        decrease_button: Handle<toolbar::Button>,
        text: Handle<Label>,
        number: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("'My Win',a:c,w:40,h:6"),
                increase_button: Handle::None,
                decrease_button: Handle::None,
                text: Handle::None,
                number: 10,
            };
            // create a group
            let g = win.toolbar().create_group(toolbar::GroupPosition::BottomRight);
            // add buttons
            win.increase_button = win.toolbar().add(g, toolbaritem!("'+',type:button,tooltip:'Click to increase'"));
            win.decrease_button = win.toolbar().add(g, toolbar::Button::new("-"));
            // add a label
            win.text = win.add(label!("10,a:c,w:2,h:1"));
            win
        }
    }
    impl ToolBarEvents for MyWin {
        fn on_button_clicked(&mut self, handle: Handle<toolbar::Button>) -> EventProcessStatus {
            match () {
                _ if handle == self.increase_button => self.number += 1,
                _ if handle == self.decrease_button => self.number -= 1,
                _ => {}
            }
            let h = self.text;
            let n = self.number;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(format!("{n}").as_str());
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('value = 10')
        Screen.Assert(0x93866D3CDC262038)
        Mouse.Move(47,7)
        Screen.Paint('Mouse over increase button')
        Screen.Assert(0x578BA3778B17CB87)
        Mouse.Click(47,7,left)
        Mouse.Click(47,7,left)
        Screen.Paint('value = 12')
        Screen.Assert(0x532FBC16FB8C9B08)
        Mouse.Click(45,7,left)
        Screen.Paint('value = 11')
        Screen.Assert(0xD5FB8878CC6A03E3)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_toolbar_button_events() {
    #[Window(events = ToolBarEvents,internal = true)]
    struct MyWin {
        info: Handle<Label>,
        run_button: Handle<toolbar::Button>,
        stop_button: Handle<toolbar::Button>,
        exit_button: Handle<toolbar::Button>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:40,h:8"), window::Flags::None),
                info: Handle::None,
                run_button: Handle::None,
                stop_button: Handle::None,
                exit_button: Handle::None,
            };
            me.info = me.add(Label::new("<no-state>", layout!("x:1,y:1,w:16")));
            let g = me.toolbar().create_group(GroupPosition::BottomLeft);
            me.run_button = me.toolbar().add(g, toolbar::Button::new("&Run"));
            me.stop_button = me.toolbar().add(g, toolbar::Button::new("&Stop"));
            me.exit_button = me.toolbar().add(g, toolbar::Button::new("E&xit"));
            me
        }
        fn set_info(&mut self, info: &str) {
            let h = self.info;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(info);
            }
        }
    }
    impl ToolBarEvents for MyWin {
        fn on_button_clicked(&mut self, handle: Handle<toolbar::Button>) -> EventProcessStatus {
            if handle == self.run_button {
                self.set_info("Run pressed");
                return EventProcessStatus::Processed;
            }
            if handle == self.stop_button {
                self.set_info("Stop pressed");
                return EventProcessStatus::Processed;
            }
            if handle == self.exit_button {
                self.set_info("Exit pressed");
                return EventProcessStatus::Processed;
            }

            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        // expect on bottom: ╚[Run|Stop|Exit]═══════════════════════╝
        Screen.Paint('initial state (no button pressed)')
        Screen.Assert(0xBA8D94B2CED24515)
        Mouse.Click(14,8,left)
        Screen.Paint('Run button pressed')
        Screen.Assert(0x635616EB62F477C2)
        Mouse.Click(18,8,left)
        Screen.Paint('Stop button pressed')
        Screen.Assert(0x9D7A9FFD20295CDE)
        Mouse.Click(22,8,left)
        Screen.Paint('Exit button pressed')
        Screen.Assert(0x3573E5B4967E93C6)
        Keyboard.Press(Alt+R)
        Screen.Paint('Run button pressed (with hotkey) - mouse over Exit button')
        Screen.Assert(0x3FE5987F9A9BDD40)
        Mouse.Move(22,9)
        Keyboard.Press(Alt+S)
        Screen.Paint('Stop button pressed (with hotkey) - mouse inside window')
        Screen.Assert(0x6A94FBA39DD0582)
        Mouse.Move(22,8)
        Screen.Paint('Mouse over exit button')
        Screen.Assert(0xC09C0468269358E)
        Mouse.Move(0,0)
        Keyboard.Press(Alt+R)
        Screen.Paint('Run button pressed (with hotkey) - mouse outside window')
        Screen.Assert(0xAED6AA2070247D44)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_toolbar_checkbox() {
    let script = "
        { screen.visible = false }
        //expect: ╚[√ Task 1|  Task 2]═════[  Enable All]╝
        Screen.Paint('Task1 is checkes, Task2 + Enable all are not')
        Screen.Assert(0xF3733435595ED5E4)
        Mouse.Move(16,8)
        Screen.Paint('Mouse over Task 1')
        Screen.Assert(0x9262823526914F49)
        Mouse.Move(23,8)
        Screen.Paint('Mouse over Task 2')
        Screen.Assert(0xD7B160520844D260)
        Mouse.Click(23,8,left)
        Screen.Paint('Task 2 checked')
        //Screen.Assert(0x11C054FAECF9D51F)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::None);
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            w.toolbar().add(g, toolbar::CheckBox::new("Task &1", true));
            w.toolbar().add(g, toolbar::CheckBox::new("Task &2", false));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::CheckBox::new("Enable &All", false));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_checkbox_events() {
    #[Window(events = ToolBarEvents,internal = true)]
    struct MyWin {
        cb: Handle<toolbar::CheckBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:50,h:6"), window::Flags::None),
                cb: Handle::None,
            };
            let g = me.toolbar().create_group(GroupPosition::TopLeft);
            me.cb = me.toolbar().add(g, toolbar::CheckBox::new("No State", false));
            me
        }
    }
    impl ToolBarEvents for MyWin {
        fn on_checkbox_clicked(&mut self, handle: Handle<toolbar::CheckBox>, checked: bool) -> EventProcessStatus {
            if handle == self.cb {
                let h = self.cb;
                if let Some(checkbox) = self.toolbar().get_mut(h) {
                    if checked {
                        checkbox.set_content("&Checked");
                    } else {
                        checkbox.set_content("&Not checked");
                    }
                    return EventProcessStatus::Processed;
                }
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        //expect: ╔[  No State]══════════════ Win ══════════════[x]╗
        Screen.Paint('checbox = <No State>, NOT hovered')
        Screen.Assert(0x20443FB3C98F025C)
        Mouse.Click(12,2,left)
        //expect: ╔[√ Checked]═══════════════ Win ══════════════[x]╗
        Screen.Paint('checkbox = Checked (Mouse is OVER)')
        Screen.Assert(0x30D2AC3FDE47AB74)
        Mouse.Click(12,2,left)
        //expect: ╔[  Not checked]═════════════ Win ════════════[x]╗
        Screen.Paint('checkbox = Not checked (Mouse is OVER)')
        Screen.Assert(0x3E2001B74B24EE81)
        Keyboard.Press(Alt+N)
        //expect: ╔[√ Checked]═══════════════ Win ══════════════[x]╗
        Screen.Paint('Checkbox is checked again (via Alt+N) (Mouse is OVER)')
        Screen.Assert(0x30D2AC3FDE47AB74)
        Mouse.Move(0,0)
        Keyboard.Press(Alt+N)
        //expect: ╔[  Not checked]═════════════ Win ════════════[x]╗
        Screen.Paint('checkbox = Not checked (via Alt+N), NOT hovered')
        Screen.Assert(0x4BEB73AE53479ABF)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_toolbar_single_choice() {
    let script = "
        { screen.visible = false }
        //expect on bottom: ╚[Opt 1|Opt 2|Opt 3]══════════════════[Opt C|Opt B|Opt A]╝
        Screen.Paint('2 groupse of options (opt 1,2,3) and (opt A,B,C)')
        Screen.Assert(0x9A4788CCD67E31CC)
        Mouse.Move(5,8)
        Screen.Paint('Mouse over Opt 1')
        Screen.Assert(0x68D92FF00A40FDEE)
        Mouse.Move(40,8)
        Screen.Paint('Mouse over Opt C')
        Screen.Assert(0xCEE59E5E54543176)
        Mouse.Move(11,8)
        Screen.Paint('Mouse over Opt 2')
        Screen.Assert(0x30F92AB21E82C25E)
        Mouse.Click(11,8,left)
        Screen.Paint('Opt 2 selected')
        Screen.Assert(0x94FB8F617FAAD206)
        Mouse.Click(6,8,left)
        Screen.Paint('Opt 1 selected')
        Screen.Assert(0x55454B312AB9A1A6)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:58,h:8"), window::Flags::None);
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &1"));
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &2"));
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &3"));
            let g = w.toolbar().create_group(GroupPosition::BottomRight);
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &A"));
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &B"));
            w.toolbar().add(g, toolbar::SingleChoice::new("Opt &C"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_singlechoice_events() {
    #[Window(events = ToolBarEvents,internal = true)]
    struct MyWin {
        opt1: Handle<toolbar::SingleChoice>,
        opt2: Handle<toolbar::SingleChoice>,
        opt3: Handle<toolbar::SingleChoice>,
        optA: Handle<toolbar::SingleChoice>,
        optB: Handle<toolbar::SingleChoice>,
        optC: Handle<toolbar::SingleChoice>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win", layout!("a:c,w:58,h:8"), window::Flags::None),
                opt1: Handle::None,
                opt2: Handle::None,
                opt3: Handle::None,
                optA: Handle::None,
                optB: Handle::None,
                optC: Handle::None,
            };
            let g = me.toolbar().create_group(GroupPosition::BottomLeft);
            me.opt1 = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &1"));
            me.opt2 = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &2"));
            me.opt3 = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &3"));
            let g = me.toolbar().create_group(GroupPosition::BottomRight);
            me.optA = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &A"));
            me.optB = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &B"));
            me.optC = me.toolbar().add(g, toolbar::SingleChoice::new("Opt &C"));
            me
        }
    }
    impl ToolBarEvents for MyWin {
        fn on_choice_selected(&mut self, handle: Handle<toolbar::SingleChoice>) -> EventProcessStatus {
            if handle == self.opt1 {
                let h = self.optA;
                if let Some(opt_a) = self.toolbar().get_mut(h) {
                    opt_a.select();
                }
                return EventProcessStatus::Processed;
            }
            if handle == self.opt2 {
                let h = self.optB;
                if let Some(opt_b) = self.toolbar().get_mut(h) {
                    opt_b.select();
                }
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    let script = "
        { screen.visible = false }
        // expect: ╚[Opt 1|Opt 2|Opt 3]══════════════════[Opt C|Opt B|Opt A]╝
        Screen.Paint('original status - nothing set up')
        Screen.Assert(0x5922FFDD9B712DD4)
        Mouse.Move(5,8)
        Screen.Paint('Mouse over Opt 1')
        Screen.Assert(0x29A6F76CEBDB98B6)
        Mouse.Click(5,8,left)
        Screen.Paint('Opt 1 selected => Opt A selected as a result')
        Screen.Assert(0x8C79B1ADB4DAA4EC)
        Mouse.Click(10,8,left)
        Screen.Paint('Opt 2 selected => Opt B selected as a result')
        Screen.Assert(0xDD22A81F2349BD90)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_toolbar_maximize_restore() {
    let script = "
        { screen.visible = false }
        //expect on top: ╔[↑]═════════════ Title ════════════[x]╗▒
        Screen.Paint('initial state')
        Screen.Assert(0x85955D7DF379551A)
        Mouse.Click(12,1,left)
        Screen.Paint('Now it should be maximized')
        Screen.Assert(0x5EFE0CAA67490E16)
        Mouse.Move(2,0)
        Screen.Paint('Mouse over Minimize Restore button')
        // expect: ╔[↕]═══════════════════════ Title ══════════════════════[x]╗
        // expect: ║ ↑                                                        ║
        // expect:  Press to maximize or restore                              ║
        Screen.Assert(0xBAA8B69A66EBB8ED)
        Mouse.Click(2,0,left)
        Screen.Paint('Now it should be restored')
        Screen.Assert(0x85955D7DF379551A)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_item_visibility() {
    #[Window(events = ButtonEvents+CheckBoxEvents, internal=true)]
    struct MyWin {
        increase_button: Handle<Button>,
        dec: Handle<toolbar::Label>,
        hex: Handle<toolbar::Label>,
        bin: Handle<toolbar::Label>,
        show_dec: Handle<CheckBox>,
        show_hex: Handle<CheckBox>,
        show_bin: Handle<CheckBox>,
        number: u32,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("'My Win',a:c,w:40,h:6"),
                increase_button: Handle::None,
                dec: Handle::None,
                hex: Handle::None,
                bin: Handle::None,
                show_dec: Handle::None,
                show_hex: Handle::None,
                show_bin: Handle::None,
                number: 24,
            };
            // add the increasebutton
            win.increase_button = win.add(button!("Increase,w:15,a:l,h:100%"));
            // add checkboxes
            win.show_dec = win.add(checkbox!("'Show decimal',x:20,y:1,w:16,checked:true"));
            win.show_hex = win.add(checkbox!("'Show hex',x:20,y:2,w:16,checked:true"));
            win.show_bin = win.add(checkbox!("'Show binary',x:20,y:3,w:16,checked:true"));
            // add toolbar labels
            let first_group = win.toolbar().create_group(toolbar::GroupPosition::BottomLeft);
            let second_group = win.toolbar().create_group(toolbar::GroupPosition::TopRight);
            win.dec = win.toolbar().add(first_group, toolbar::Label::new(""));
            win.hex = win.toolbar().add(first_group, toolbar::Label::new(""));
            win.bin = win.toolbar().add(second_group, toolbar::Label::new(""));
            win.update_toolbar_labels();
            win
        }
        fn update_toolbale_label(&mut self, handle: Handle<toolbar::Label>, text: String) {
            if let Some(label) = self.toolbar().get_mut(handle) {
                label.set_content(text.as_str());
            }
        }
        fn update_visibility_status_for_label(&mut self, handle: Handle<toolbar::Label>, visible: bool) {
            if let Some(label) = self.toolbar().get_mut(handle) {
                label.set_visible(visible);
            }
        }
        fn update_toolbar_labels(&mut self) {
            self.update_toolbale_label(self.dec, format!("Dec:{}", self.number));
            self.update_toolbale_label(self.hex, format!("Hex:{:X}", self.number));
            self.update_toolbale_label(self.bin, format!("Bin:{:b}", self.number));
        }
    }

    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
            self.number += 1;
            self.update_toolbar_labels();
            EventProcessStatus::Processed
        }
    }
    impl CheckBoxEvents for MyWin {
        fn on_status_changed(&mut self, handle: Handle<CheckBox>, checked: bool) -> EventProcessStatus {
            match () {
                _ if handle == self.show_bin => self.update_visibility_status_for_label(self.bin, checked),
                _ if handle == self.show_hex => self.update_visibility_status_for_label(self.hex, checked),
                _ if handle == self.show_dec => self.update_visibility_status_for_label(self.dec, checked),
                _ => {}
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        //expect on top    : ╔════════ My Win ═══════[Bin:11000]═[x]╗
        //expect on bottom : ╚[Dec:24|Hex:18]═══════════════════════╝
        Screen.Paint('initial state')
        Screen.Assert(0x26CBACC61695381B)
        Mouse.Click(17,4,left)
        Mouse.Click(17,4,left)
        //expect on top    : ╔════════ My Win ═══════[Bin:11010]═[x]╗
        //expect on bottom : ╚[Dec:26|Hex:1A]═══════════════════════╝
        Screen.Paint('Number is 26')
        Screen.Assert(0x5093F71409CDB401)
        Mouse.Click(36,4,left)
        //expect on top    : ╔════════ My Win ═══════[Bin:11010]═[x]╗
        //expect on bottom : ╚[Hex:1A]══════════════════════════════╝
        Screen.Paint('Decimal is missing')
        Screen.Assert(0x6E330F6FF7C5A9E9)
        Mouse.Click(36,6,left)
        //expect on top    : ╔══════════════ My Win ═════════════[x]╗
        //expect on bottom : ╚[Hex:1A]══════════════════════════════╝
        Screen.Paint('Bin & Dec are missing')
        Screen.Assert(0x553722D16D8569A8)
        Mouse.Click(17,4,left)
        //expect on top    : ╔══════════════ My Win ═════════════[x]╗
        //expect on bottom : ╚[Hex:1B]══════════════════════════════╝
        Screen.Paint('Number if nou 27')
        Screen.Assert(0x5DF422977AF47E13)
        Mouse.Click(36,5,left)
        //expect on top    : ╔══════════════ My Win ═════════════[x]╗
        //expect on bottom : ╚══════════════════════════════════════╝
        Screen.Paint('All are hidden')
        Screen.Assert(0x7E23A72AB78B3DA3)
        Mouse.Click(17,4,left)
        Mouse.Click(36,4,left)
        //expect on top    : ╔══════════════ My Win ═════════════[x]╗
        //expect on bottom : ╚[Dec:28]══════════════════════════════╝
        Screen.Paint('Dec is visible, number is 28')
        Screen.Assert(0x89AB3F6209F291DD)
        Mouse.Click(36,5,left)
        Mouse.Click(36,6,left)
        //expect on top    : ╔════════ My Win ═══════[Bin:11100]═[x]╗
        //expect on bottom : ╚[Dec:28|Hex:1C]═══════════════════════╝
        Screen.Paint('All are visible')
        Screen.Assert(0x38A45512A58B0DE5)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_move_and_resize_via_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x85955D7DF379551A)
        Keyboard.Press(Ctrl+Alt+M)
        Screen.Paint('moving state')
        Screen.Assert(0xDC4029B447A8AA86)
        Keyboard.Press(Left)
        Screen.Paint('Moved to left')
        Screen.Assert(0xF7D7B25914F7C796)
        Keyboard.Press(Down)
        Screen.Paint('Moved down')
        Screen.Assert(0x30767E399BB306F6)
        Keyboard.Press(Ctrl+Right,3)
        Screen.Paint('Increase with by 3')
        Screen.Assert(0x923F6BE5676D333E)
        Keyboard.Press(Escape)
        Screen.Paint('Exit resize mode')
        Screen.Assert(0x477535899976906A)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

#[test]
fn check_modal_window() {
    #[ModalWindow(events = ButtonEvents+WindowEvents,response=i32,internal=true)]
    struct MyWin {
        b1: Handle<Button>,
        b2: Handle<Button>,
        b3: Handle<Button>,
        lb: Handle<Label>,
        counter: i32,
    }

    impl MyWin {
        fn new(title: &str, counter: i32) -> Self {
            let mut win = MyWin {
                base: ModalWindow::new(title, layout!("a:c,w:40,h:9"), window::Flags::None),
                b1: Handle::None,
                b2: Handle::None,
                b3: Handle::None,
                lb: Handle::None,
                counter,
            };
            win.b1 = win.add(button!("'Show modal &window',x:50%,y:2,p:c,w:30"));
            win.b2 = win.add(Button::with_type(
                format!("Counter = {counter}").as_str(),
                layout!("x:50%,y:4,p:c,w:30"),
                button::Type::Normal,
            ));
            win.b3 = win.add(button!("E&xit,x:50%,y:6,p:c,w:30"));
            win.lb = win.add(Label::new("", layout!("x:0,y:0,w:100%")));
            win
        }
        fn update_counter(&mut self) {
            let handle = self.b2;
            let counter = self.counter;
            if let Some(b2) = self.control_mut(handle) {
                b2.set_caption(format!("Counter = {counter}").as_str());
            }
        }
    }

    impl WindowEvents for MyWin {
        fn on_accept(&mut self) {
            self.exit_with(self.counter * 3);
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, button_handle: Handle<Button>) -> EventProcessStatus {
            if button_handle == self.b1 {
                let response = MyWin::new(format!("{}", self.counter + 1).as_str(), self.counter + 1).show();
                let handle = self.lb;
                if let (Some(r), Some(lb)) = (response, self.control_mut(handle)) {
                    lb.set_caption(format!("Reponse from modal window: {r}").as_str());
                } else if response.is_none() {
                    if let Some(lb) = self.control_mut(handle) {
                        lb.set_caption("Exit with None from modal window !");
                    }
                }
                return EventProcessStatus::Processed;
            }
            if button_handle == self.b2 {
                self.counter += 1;
                self.update_counter();
                return EventProcessStatus::Processed;
            }
            if button_handle == self.b3 {
                self.exit_with(self.counter * 2);
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }

    #[Desktop(events=CommandBarEvents,internal=true, commands=CreateModal)]
    struct MyDesktop {}
    impl MyDesktop {
        fn new() -> Self {
            Self { base: Desktop::new() }
        }
    }
    impl CommandBarEvents for MyDesktop {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Create a modal window", mydesktop::Commands::CreateModal);
        }

        fn on_event(&mut self, command_id: mydesktop::Commands) {
            if command_id == mydesktop::Commands::CreateModal {
                let _response = MyWin::new("1", 1).show();
            }
        }
    }

    let script = "
    { screen.visible = false }
    Screen.Paint('initial state (no window)')
    Screen.Assert(0x172AA26FB2F2488C)
    Keyboard.Press(F1);    
    // we should see a window with Title '1' and Exit Button seleected
    Screen.Paint('One Window, nothing on command bar')
    Screen.Assert(0x7240CD633AEAD74C)
    Mouse.Click(30,10,left)
    Screen.Paint('Counter = 2')
    Screen.Assert(0xF657C3966674A472)
    Mouse.Click(30,8,left)
    Mouse.Drag(30,6,20,1)
    // we have two windows, second with title = 3
    Screen.Paint('2 windows')
    Screen.Assert(0xBDB15B3066946AFE)       
    Mouse.Click(20,5,left)
    Mouse.Click(20,3,left)
    Mouse.Drag(30,6,40,0)
    // we have the 3rd window created with Counter=5
    Screen.Paint('New window created')
    Screen.Assert(0x8EAEAD312FC57319)
    Keyboard.Press(Tab,2)
    Keyboard.Press(Enter,2)
    Screen.Paint('Press enter on 1st button')
    // now we should have window 5 with counter = 7 and focus button on Counter button
    Screen.Assert(0xD0AD1B5F86BCD962)
    Keyboard.Press(Tab)
    Keyboard.Press(Enter)
    // the 3rd window is closed, the message received on the second window should be:
    // Reponse from modal window: 14 
    Screen.Paint('3rd window closed')
    Screen.Assert(0xD17830D3177DAA48)
    Keyboard.Press(Escape)
    Screen.Paint('2rd window closed')
    // the 2nd window is closed, the message received on the first window should be None:
    // Exit with None from modal window !
    Screen.Assert(0x10E7726F51F0AA03)
    Mouse.Click(30,13,left)
    // we should expect the same desktop as with the initial state
    Screen.Paint('1rd window closed')
    Screen.Assert(0x172AA26FB2F2488C)
    ";
    App::new()
        .size(Size::new(60, 20))
        .debug_script(script)
        .desktop(MyDesktop::new())
        .command_bar()
        .run()
        .unwrap();
}

#[test]
fn check_window_fixed_pos() {
    let script = "
        { screen.visible = false }
        Screen.Paint('centered window')
        Screen.Assert(0x47625E4DA1A7B38F)
        Mouse.Drag(12,1,10,0)
        Screen.Paint('Moveable window moved')
        Screen.Assert(0xC3DDD1ED3F648A7)
        Mouse.Drag(40,1,30,2)
        Screen.Paint('Non-Moveable window not-moved, just focused')
        Screen.Assert(0x9A7FCF55DCA77E9F)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Moveable", layout!("x:5,y:1,w:20,h:6"), window::Flags::None))
        .window(|| Window::new("Non-Moveable", layout!("x:30,y:1,w:25,h:6"), window::Flags::FixedPosition))
        .run()
        .unwrap();
}

#[test]
fn check_window_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('two windows')
        Screen.Assert(0x88E8AE83D20D73A7)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| window!("First,x:5,y:2,w:20,h:6"))
        .window(|| window!("title='Test me',x:30,y:1,w:25,h:6,flags=[Sizeable,FixedPosition]"))
        .run()
        .unwrap();
}

#[test]
fn check_window_resize_mode_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('centered window')
        Screen.Assert(0x7062D4CC2F7219DA)
        Keyboard.Press(Ctrl+Alt+M)
        Screen.Paint('Resize mode')
        Screen.Assert(0x609DD7B9237DC346)
        Keyboard.Press(Left,4)
        Keyboard.Press(Down,2)
        Screen.Paint('After moving')
        Screen.Assert(0x2BB68415887137A6)
        Keyboard.Press(Ctrl+Right,5)
        Keyboard.Press(Ctrl+Up,1)
        Screen.Paint('After Resizing')
        Screen.Assert(0x7B2E82058CE2E560)
        Keyboard.Press(M)
        Screen.Paint('Maximizing')
        Screen.Assert(0x34CC388C72DC662)
        Keyboard.Press(R)
        Screen.Paint('Restored')
        Screen.Assert(0x7B2E82058CE2E560)
        Keyboard.Press(Alt+Up)
        Keyboard.Press(Alt+Right)
        Screen.Paint('Align to TopRight')
        Screen.Assert(0x4DECC8DF7632F5EC)
        Keyboard.Press(Alt+Left)
        Keyboard.Press(Alt+Down)
        Screen.Paint('Align to BottomRight')
        Screen.Assert(0x9166F8D445C80E10)
        Keyboard.Press(Escape)
        Screen.Paint('Exit from resize mode')
        Screen.Assert(0x1D6AFE13EB1B0934)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("a:c,w:20,h:6"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

/// A Sizeable window larger than the terminal must not panic in move/resize mode
/// when Alt+arrows snap it to a desktop edge (`move_window_pos_to` clamp with a
/// negative max bound: `screen_size - window_size`).
#[test]
fn check_window_move_when_larger_than_terminal() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Normal window enabled')
        Screen.Assert(0x8A08E884EB4DC7F7)
        Keyboard.Press(Ctrl+Alt+M)
        Screen.Paint('2. Resize mode enabled')
        Screen.Assert(0x82668CAE1725EBFC)
        Keyboard.Press(Alt+Left)
        Screen.Paint('3. Window moved to left')
        Screen.Assert(0x82668CAE1725EBFC)
        Keyboard.Press(Alt+Right)
        Screen.Paint('4. Window moved to right')
        Screen.Assert(0x82668CAE1725EBFC)
        Keyboard.Press(Alt+Up)
        Screen.Paint('5. Window moved to top')
        Screen.Assert(0x82668CAE1725EBFC)
        Keyboard.Press(Alt+Down)
        Screen.Paint('6. Window moved to bottom')
        Screen.Assert(0x82668CAE1725EBFC)
        Keyboard.Press(Escape)
        Screen.Paint('7. Resize mode disabled')
        Screen.Assert(0x8A08E884EB4DC7F7)
    ";
    App::new()
        .size(Size::new(80, 24))
        .debug_script(script)
        .window(|| Window::new("Title", layout!("x:0,y:0,w:200,h:60"), window::Flags::Sizeable))
        .run()
        .unwrap();
}

#[test]
fn check_window_background() {
    let script = "
        { screen.visible = false }
        Mouse.Click(10,2,left)
        Screen.Paint('Normal window enabled')
        Screen.Assert(0xCB2510920C66FDB)
        Mouse.Click(40,2,left)
        Screen.Paint('Error window enabled')
        Screen.Assert(0x1E3C6A9A4F7E2ED7)
        Mouse.Click(10,7,left)
        Screen.Paint('Notify window enabled')
        Screen.Assert(0x6A9C490B34C3AA7B)
        Mouse.Click(40,7,left)
        Screen.Paint('Warning window enabled')
        Screen.Assert(0x8786A6E5A142320F)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| window!("Normal,x:0,y:0,w:30,h:5"))
        .window(|| window!("Error,x:30,y:0,w:30,h:5,bg=Error"))
        .window(|| window!("Notify,x:0,y:5,w:30,h:5,bg=Notification"))
        .window(|| window!("Warning,x:30,y:5,w:30,h:5,bg=Warning"))
        .run()
        .unwrap();
}

#[test]
fn check_window_on_cancel_callback() {
    #[Window(events=WindowEvents, internal = true)]
    struct MyWin {
        count: u32,
        txt: Handle<Label>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Test,a:c,w:30,h:6"),
                txt: Handle::None,
                count: 4,
            };
            win.txt = win.add(label!("'',x:1,y:1,w:10"));
            win.update_count();
            win
        }
        fn update_count(&mut self) {
            let h = self.txt;
            let c = self.count;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(format!("tries: {c}").as_str());
            }
        }
    }
    impl WindowEvents for MyWin {
        fn on_cancel(&mut self) -> ActionRequest {
            self.count -= 1;
            self.update_count();
            if self.count == 0 {
                ActionRequest::Allow
            } else {
                ActionRequest::Deny
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('tries: 4')
        Screen.Assert(0x37BC6BC2CBE19B06)
        Mouse.Click(42,2,left)
        Screen.Paint('tries: 3')
        Screen.Assert(0x2E1FABC21167ED70)
        Keyboard.Press(Escape,2)
        Screen.Paint('tries: 1')
        Screen.Assert(0xC745411D9CC128DE)
        Mouse.Click(42,2,left)
        Screen.Paint('Windows is closed')
        Screen.Assert(0x734FECAF52FDE955)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_enter_resize_mode() {
    #[Window(events=ButtonEvents, internal = true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Test,a:c,w:30,h:6"),
            };
            win.add(button!("ResizeMe,a:c,w:16,h:100%"));
            win
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            self.enter_resize_mode();
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x4CAC2CA20D555971)
        Keyboard.Press(Enter)
        Screen.Paint('Windows in resize mode')
        Screen.Assert(0xA09BD0005E903DE4)
        Keyboard.Press(Left,4)
        Keyboard.Press(Up,2)
        Screen.Paint('Windows move')
        Screen.Assert(0x2A18B451961FA2A4)
        Keyboard.Press(Escape)
        Screen.Paint('Normal mode again')
        Screen.Assert(0xC394FEBC8D729121)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_keybeforechildren() {
    #[CustomControl(overwrite=OnPaint+OnKeyPressed,internal=true)]
    struct MyCustomControl {
        text: String,
    }
    impl MyCustomControl {
        fn new() -> Self {
            MyCustomControl {
                base: ControlBase::with_status_flags(
                    layout!("a:c,w:100%,h:1"),
                    StatusFlags::AcceptInput | StatusFlags::Enabled | StatusFlags::Visible,
                ),
                text: String::new(),
            }
        }
    }
    impl OnPaint for MyCustomControl {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
            surface.write_string(1, 0, self.text.as_str(), CharAttribute::with_color(Color::White, Color::Black), false);
        }
    }
    impl OnKeyPressed for MyCustomControl {
        fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
            self.text = format!("Key = {:?}", key.code);
            if key.code == KeyCode::Enter {
                // this is not a safe practice as a custom control can not emmit a ButtonEvent
                // not it is possible when using the crate.
                // However, sa this is an internal implementation, we can access this type of
                // data and we can emit such am event.
                self.raise_event(ControlEvent {
                    emitter: self.handle,
                    receiver: self.event_processor,
                    data: ControlEventData::Button(button::events::EventData {}),
                });
            }
            // all keys are processed
            EventProcessStatus::Processed
        }
    }
    #[Window(events=ButtonEvents, internal = true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Test,a:c,w:40,h:6"),
            };
            win.add(MyCustomControl::new());
            win
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
            // the _handle is in fact the handle of the MyCustomControl
            // as such we will not check it here nor we will try to convert it into a Button
            // as this will result in an undefine behavior (most likely a crash)
            // However, as we just want to test if the event reaches this point, we can use it safely.
            self.enter_resize_mode();
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xB78356C77DB102B1)
        Keyboard.Press(Left)
        Screen.Paint('Key = Left')
        Screen.Assert(0xF64D6BBF7331F0F0)
        Keyboard.Press(Enter)
        Screen.Paint('Key = Enter, Go to resize mode')
        Screen.Assert(0x55A350BD025BC27A)
        Keyboard.Press(Left,4)
        Screen.Paint('Key = Enter, Window is moved')
        Screen.Assert(0x5E72A50367CD6A1A)
        Keyboard.Press(Escape)
        Screen.Paint('Window is normal now (Key = Enter)')
        Screen.Assert(0x4713697F6B3E4713)
        // starting from this point, the keys are process by child and not by the window
        Keyboard.Press(Left)
        Screen.Paint('Key = Left')
        Screen.Assert(0x8A6D6218FD2656D0)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_on_close_default() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Two windows')
        Screen.Assert(0x782B90B5A3044A22)
        Mouse.Click(57,0,left)
        Screen.Paint('Win-2 is closed (only Win-1 exists)')
        // Screen.Assert(0x1E3C6A9A4F7E2ED7)
        // Mouse.Click(10,7,left)
        // Screen.Paint('Notify window enabled')
        // Screen.Assert(0x6A9C490B34C3AA7B)
        // Mouse.Click(40,7,left)
        // Screen.Paint('Warning window enabled')
        // Screen.Assert(0x8786A6E5A142320F)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| window!("Win-1,x:0,y:0,w:30,h:5"))
        .window(|| window!("Win-2,x:30,y:0,w:30,h:5"))
        .run()
        .unwrap();
}

#[test]
fn check_window_close() {
    #[Window(events = ButtonEvents,internal = true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:30,h:8"),
            };
            me.add(button!("Close,a:c,w:14,h:1"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            self.close();
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x9E8F35BB0431A941)
        Mouse.Click(30,4,left)
        Screen.Paint('window is closed - empty desktop')
        Screen.Assert(0x734FECAF52FDE955)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_modal_window_close() {
    #[ModalWindow(events = ButtonEvents, response: i32, internal=true)]
    struct MyModalWin {
        value: i32,
    }
    impl MyModalWin {
        fn new(value: i32) -> Self {
            let mut me = Self {
                base: ModalWindow::with_background("Modal", layout!("a:c,w:50,h:6"), window::Flags::None, window::Background::Notification),
                value,
            };
            if value % 2 == 0 {
                me.add(button!("Close,a:c,w:24,h:1"));
            } else {
                me.add(button!("Exit,a:c,w:24,h:1"));
            }
            me
        }
    }
    impl ButtonEvents for MyModalWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            if self.value % 2 == 0 {
                self.close();
            } else {
                self.exit();
            }
            EventProcessStatus::Processed
        }
    }

    #[Window(events = ButtonEvents,internal = true)]
    struct MyWin {
        value: i32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:30,h:8"),
                value: 0,
            };
            me.add(button!("Run,a:c,w:14,h:1"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            MyModalWin::new(self.value).show();
            self.value += 1;
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xF724A64E6A51AC9E)
        Mouse.Click(30,4,left)
        Screen.Paint('Modal with close button')
        Screen.Assert(0xC1F4302009EB0D63)
        Keyboard.Press(Enter)
        Screen.Paint('back initial state')
        Screen.Assert(0xF724A64E6A51AC9E)
        Keyboard.Press(Enter)
        Screen.Paint('Modal with exit button')
        Screen.Assert(0xD2F95351BFDDC8A1)
        Keyboard.Press(Enter)
        Screen.Paint('back initial state')
        Screen.Assert(0xF724A64E6A51AC9E)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_window_close_with_commandbar_and_menu() {
    #[Window(events = CommandBarEvents+AppBarEvents, commands: A, internal = true)]
    struct MyWin {
        h_menu: Handle<ui::appbar::MenuButton>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Test,a:c,w:30,h:8"),
                h_menu: Handle::None,
            };
            w.h_menu = w.appbar().add(ui::appbar::MenuButton::new(
                "File",
                menu!("class:MyWin,items=[{New,cmd:A}]"),
                0,
                ui::appbar::Side::Left,
            ));
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Do something", mywin::Commands::A);
        }

        fn on_event(&mut self, _: mywin::Commands) { /* do nothing */
        }
    }
    impl AppBarEvents for MyWin {
        fn on_update(&self, appbar: &mut AppBar) {
            appbar.show(self.h_menu);
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (F1 Do something is visible, File menu is visible)')
        Screen.Assert(0x3BC0083FFBDD10CF)
        Keyboard.Press(Escape)
        Screen.Paint('window is closed - empty desktop & empty command bar, no menus')
        // we should NOT see any command visible on the command bar
        // we should NOT see any menu in the app bar
        Screen.Assert(0x75E8571FB3005265)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .command_bar()
        .app_bar()
        .window(MyWin::new)
        .run()
        .unwrap();
}

#[test]
fn check_procmacro_tag() {
    let script = "
        { screen.visible = false }
        // ╔[myWin]══════ Test ══════[x]╗
        Screen.Paint('has myWin tag')
        Screen.Assert(0x68F0A3E0FB3C4F91)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| window!("Test,a:c,w:30,h:8,tag:'myWin'"))
        .run()
        .unwrap();
}

#[test]
fn check_procmacro_hotkey() {
    let script = "
        { screen.visible = false }
        // ┌[3]──────── Test ────────[x]┐╔[F10]═══════ Test ═══════[x]╗
        Screen.Paint('hot keys')
        Screen.Assert(0xD9C42D40B16A6F46)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| window!("Test,x:0,y:1,w:30,h:8,hotkey:Ctrl+3"))
        .window(|| window!("Test,x:30,y:1,w:30,h:8,hotkey:Ctrl+Alt+F10"))
        .run()
        .unwrap();
}

#[test]
fn check_procmacro_auto_hotkey() {
    let script = "
        { screen.visible = false }
        // ┌[1]─── Test ───[x]┐┌[2]─── Test ───[x]┐┌[3]─── Test ───[x]┐╔[4]═══ Test ═══[x]╗
        Screen.Paint('hot keys (1 to 4) - 4th window selected')
        Screen.Assert(0x293B1966B54D22E6)
        Keyboard.Press(Alt+2)
        Screen.Paint('hot keys (1 to 4) - 2nd window selected')
        Screen.Assert(0x2FB120200251AD9E)
    ";
    App::new()
        .size(Size::new(80, 10))
        .debug_script(script)
        .window(|| window!("Test,x:0,y:1,w:20,h:8,hotkey:auto"))
        .window(|| window!("Test,x:20,y:1,w:20,h:8,hotkey:auto"))
        .window(|| window!("Test,x:40,y:1,w:20,h:8,hotkey:auto"))
        .window(|| window!("Test,x:60,y:1,w:20,h:8,hotkey:auto"))
        .run()
        .unwrap();
}

#[test]
fn check_single_window() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (full-screen)')
        Screen.Assert(0x70DB7F5F830E5A25)
    ";
    //App::main_window(|| window!("Test,x:0,y:1,w:10,h:8,hotkey:auto"))
    App::main_window(MainWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .run()
        .unwrap();
}

#[test]
fn check_single_window_with_commandbar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (full-screen,command bar visible)')
        Screen.Assert(0x73B4E6B5DCDC4925)
    ";
    //App::main_window(|| window!("Test,x:0,y:1,w:10,h:8,hotkey:auto"))
    App::main_window(MainWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .command_bar()
        .run()
        .unwrap();
}

#[test]
fn check_single_window_with_menubar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (full-screen,app bar visible)')
        Screen.Assert(0x2CDFEAD5181F4925)
    ";
    //App::main_window(|| window!("Test,x:0,y:1,w:10,h:8,hotkey:auto"))
    App::main_window(MainWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .app_bar()
        .run()
        .unwrap();
}

#[test]
fn check_single_window_with_menu_and_command_bar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (full-screen,menu and command bar visible)')
        Screen.Assert(0x2FB9522B71ED3825)
    ";
    //App::main_window(|| window!("Test,x:0,y:1,w:10,h:8,hotkey:auto"))
    App::main_window(MainWindow::new)
        .size(Size::new(40, 10))
        .debug_script(script)
        .app_bar()
        .command_bar()
        .run()
        .unwrap();
}

#[test]
fn check_multiple_windows_focus() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0x97D61849202889DF)
        Mouse.Click(18,4,left)
        Screen.Paint('Win2 on top & focus')
        Screen.Assert(0xFB56BEF5838FD80C)
        Mouse.Click(10,1,left)
        Screen.Paint('Win1 on top & focus')
        Screen.Assert(0x53405223F149E9D)
        Mouse.Click(35,6,left)
        Screen.Paint('Win3 on top & focus')
        Screen.Assert(0x97D61849202889DF)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| window!("Win1,x:1,y:1,w:30,h:5"))
        .window(|| window!("Win2,x:11,y:3,w:30,h:5"))
        .window(|| window!("Win3,x:21,y:5,w:30,h:5"))
        .run()
        .unwrap();
}

#[test]
fn check_window_toolbar_single_choice_caption() {
    let script = "
        { screen.visible = false }
        //expect on bottom: ╚[Option 1|Option 2]═══════════════════════╝
        Screen.Paint('Initial state - Option 1 selected')
        Screen.Assert(0x6A43F6EA0169CF5B)
    ";
    App::new()
        .size(Size::new(60, 10))
        .debug_script(script)
        .window(|| {
            let mut w = Window::new("Title", layout!("a:c,w:40,h:8"), window::Flags::None);

            // Create toolbar with single choice items
            let g = w.toolbar().create_group(GroupPosition::BottomLeft);
            // Add items to toolbar
            let h1 = w.toolbar().add(g, toolbar::SingleChoice::new("Option &1"));
            let h2 = w.toolbar().add(g, toolbar::SingleChoice::new("Option &2"));

            // Verify initial state
            assert_eq!(w.toolbar().get(h1).unwrap().caption(), "Option 1");
            assert_eq!(w.toolbar().get(h2).unwrap().caption(), "Option 2");
            assert!(!w.toolbar().get(h1).unwrap().is_selected());
            assert!(!w.toolbar().get(h2).unwrap().is_selected());
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_resize_mode_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xFB90C0EC876B3F5)
        Mouse.Click(12,3,left)
        Screen.Paint('2. Maximized')
        Screen.Assert(0xA4905A9581B29981)
        Mouse.Click(3,0,left)
        Screen.Paint('3. Restore initial size')
        Screen.Assert(0xFB90C0EC876B3F5)
        Keyboard.Press(Ctrl+Alt+R)
        Screen.Paint('4. Enter in resize mode')
        Screen.Assert(0x9D898E4DE3BD8DE8)
        Keyboard.Press(Right,10)
        Screen.Paint('5. Move to Right 10 characters')
        Screen.Assert(0x7EE9041F0A3176B8)
        Keyboard.Press(C)
        Screen.Paint('6. Center the window')
        Screen.Assert(0x9D898E4DE3BD8DE8)
        Keyboard.Press(Alt+F1)
        Screen.Paint('7. Nothing happens')
        Screen.Assert(0x9D898E4DE3BD8DE8)      
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('8. Increase height')
        Screen.Assert(0x8344EF1CD0DB1C08)   
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('9. Decrease Width')
        Screen.Assert(0xE0A5BFC25FE43E2E)   
    ";
    App::new()
        .size(Size::new(60, 15))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,a:c,w:40,h:8,flags: Sizeable");
            w.set_tag("XYZ");
            assert_eq!(w.tag(), Some("XYZ"));
            assert_eq!(w.title(), "Title");
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_type_classic() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x40447F81353AA2DB)
        Mouse.Move(38,1)
        Screen.Paint('2. Hover over close button (regular window)')
        Screen.Assert(0x658766613B99AB73)
        Mouse.Move(82,1)
        Screen.Paint('3. Hover over close button (focus window)')
        Screen.Assert(0x4E82FB1773BD5A64)
        Mouse.Click(3,1,left)
        Screen.Paint('4. Maximize window')
        Screen.Assert(0x8F35BA5DC274A881)        
    ";
    App::new()
        .size(Size::new(90, 15))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:40,h:8,flags: Sizeable");
            w.set_tag("XYZ");
            w.set_hotkey(key!("Alt+1"));
            w
        })
        .window(|| {
            let mut w = window!("Second,x:44,y:1,w:40,h:8,flags: Sizeable");
            w.set_tag("Tag");
            w.set_hotkey(key!("Alt+2"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_type_rounded() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x880DD092C6551CA)
        Mouse.Move(38,1)
        Screen.Paint('2. Hover over close button (regular window)')
        Screen.Assert(0x90E1D9A24DF1C5A5)
        Mouse.Move(82,1)
        Screen.Paint('3. Hover over close button (focus window)')
        Screen.Assert(0x9E640FEAEFE7640A)
        Mouse.Click(3,1,left)
        Screen.Paint('4. Maximize window')
        Screen.Assert(0xAB292A0B70116754)        
    ";
    App::new()
        .size(Size::new(90, 15))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:40,h:8,flags: Sizeable, type: rounded");
            w.set_tag("XYZ");
            w.set_hotkey(key!("Alt+1"));
            w
        })
        .window(|| {
            let mut w = window!("Second,x:44,y:1,w:40,h:8,flags: Sizeable, type: rounded");
            w.set_tag("Tag");
            w.set_hotkey(key!("Alt+2"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_type_panel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x54E4E9E4F80D4578)
        Mouse.Move(38,1)
        Screen.Paint('2. Hover over close button (regular window)')
        Screen.Assert(0x2F0F74FB3663475E)
        Mouse.Move(82,1)
        Screen.Paint('3. Hover over close button (focus window)')
        Screen.Assert(0x5D91D3F269A11613)
        Mouse.Click(35,1,left)
        Screen.Paint('4. Maximize window')
        Screen.Assert(0xDF6AC55C98FAF6D3)        
    ";
    App::new()
        .size(Size::new(90, 15))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:40,h:8,flags: Sizeable, type: panel");
            w.set_tag("XYZ");
            w.set_hotkey(key!("Alt+1"));
            w
        })
        .window(|| {
            let mut w = window!("Second,x:44,y:1,w:40,h:8,flags: Sizeable, type: panel");
            w.set_tag("Tag");
            w.set_hotkey(key!("Alt+2"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_window_type_panel_background_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x2F512DBD8B02E368)
        Mouse.Move(38,1)
        Screen.Paint('2. Hover over close button (regular window)')
        Screen.Assert(0x41C35C3570BD2D15)
        Mouse.Move(82,1)
        Screen.Paint('3. Hover over close button (focus window)')
        Screen.Assert(0xFA8F1379BD40FA94)
        Mouse.Click(35,1,left)
        Screen.Paint('4. Maximize window')
        Screen.Assert(0xCF070970950091A3)        
    ";
    App::new()
        .size(Size::new(90, 15))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:40,h:8,flags: Sizeable, type: panel, bg: error");
            w.set_tag("XYZ");
            w.set_hotkey(key!("Alt+1"));
            w
        })
        .window(|| {
            let mut w = window!("Second,x:44,y:1,w:40,h:8,flags: Sizeable, type: panel, bg: error");
            w.set_tag("Tag");
            w.set_hotkey(key!("Alt+2"));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_borderless_window_flags_none() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Borderless: Flags = None')
        Screen.Assert(0xD97439E9F2EF20D1)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::None,
                window::Type::Borderless,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_borderless_window_flags_sizeable() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Borderless: Flags = Sizeable')
        Screen.Assert(0x11F1929DD34CA9D6)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::Sizeable,
                window::Type::Borderless,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_borderless_window_flags_all() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Borderless: Flags = Sizeable')
        Screen.Assert(0x5A5D19B3DB3D214E)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            let mut w = Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::Sizeable,
                window::Type::Borderless,
                window::Background::Normal,
            );
            w.set_tag("XYZ");
            w.set_hotkey(key!("Alt+1"));
            w
        })
        .run()
        .unwrap();
}


#[test]
fn check_borderless_window_flags_no_title() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Borderless: Flags = NoTitle')
        Screen.Assert(0xADA07D7741AA6CAE)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::NoTitle,
                window::Type::Borderless,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_classic_window_flags_no_title() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Classic: Flags = NoTitle')
        Screen.Assert(0x601AC56F34270AAB)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::NoTitle,
                window::Type::Classic,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}

#[test]
fn check_borderless_window_flags_no_title_no_close_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Borderless: Flags = NoTitle + NoCloseButton')
        Screen.Assert(0xF7AD33F1B77AE5D5)
        Mouse.Drag(30,8,20,4)
        Screen.Paint('2. Drag window')
        Screen.Assert(0xF521F4F098FA9DE9)
    ";
    App::new()
        .size(Size::new(60, 14))
        .debug_script(script)
        .window(|| {
            Window::with_type(
                "Title",
                layout!("a:c,w:30,h:8"),
                window::Flags::NoTitle | window::Flags::NoCloseButton,
                window::Type::Borderless,
                window::Background::Normal,
            )
        })
        .run()
        .unwrap();
}