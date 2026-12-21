use crate::prelude::*;

#[test]
fn check_keyboard() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xDD19FB5257AF4C39)
        Keyboard.Press(Right)
        Screen.Paint('2')
        Screen.Assert(0x9072EEB8678E62E)
        Keyboard.Press(Right,3)
        Screen.Paint('3')
        Screen.Assert(0xCDCA2B1AA0D0ED78)
        Keyboard.Press(Right,2)
        Screen.Paint('4')
        Screen.Assert(0x8D74117DDF999E46)
        Keyboard.Press(Right,100)
        Screen.Paint('4 (already at margin)')
        Screen.Assert(0x8D74117DDF999E46)
        Keyboard.Press(Left,3)
        Screen.Paint('5')
        Screen.Assert(0x7AEB60F729867DDE)
        Keyboard.Press(Left,2)
        Screen.Paint('Back to initial state')
        Screen.Assert(0xDD19FB5257AF4C39)
        Keyboard.Press(Down,2)
        Screen.Paint('6')
        Screen.Assert(0x33CCFDF3A125050)
        Keyboard.Press(Down,4)
        Screen.Paint('7')
        Screen.Assert(0xAE6E99E7D14B45D0)
        Keyboard.Press(Up,2)
        Screen.Paint('8')
        Screen.Assert(0x17A3D40C19A04DA8)
        Keyboard.Press(Shift+Up)
        Screen.Paint('Back to initial state')
        Screen.Assert(0xDD19FB5257AF4C39)
        Keyboard.Press(Shift+Right)
        Screen.Paint('Right top margin')
        Screen.Assert(0x8D74117DDF999E46)
        Keyboard.Press(Shift+Down)
        Screen.Paint('9')
        Screen.Assert(0x94C6FF9EDFF78BD0)
        Keyboard.Press(Shift+Left)
        Screen.Paint('10')
        Screen.Assert(0xAE6E99E7D14B45D0)
        Keyboard.Press(Home)
        Screen.Paint('Back to initial state')
        Screen.Assert(0xDD19FB5257AF4C39)
        Keyboard.Press(End)
        Screen.Paint('11')
        Screen.Assert(0x94C6FF9EDFF78BD0)
";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        let mut c = Canvas::new(Size::new(20, 10), layout!("x:1,y:1,w:15,h:4"), canvas::Flags::None);
        let s = c.drawing_surface_mut();
        s.write_string(
            0,
            0,
            "         11111111112",
            CharAttribute::with_color(Color::White, Color::DarkRed),
            false,
        );
        s.write_string(
            0,
            1,
            "12345678901234567890",
            CharAttribute::with_color(Color::White, Color::DarkRed),
            false,
        );
        s.fill_horizontal_line(0, 9, 20, Character::new('=', Color::White, Color::DarkRed, CharFlags::None));
        for i in 2..10 {
            s.write_char(
                0,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                7,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                14,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                19,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
        }
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_2() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xECD64DA8EC4ABB22)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('2')
        Screen.Assert(0x2F6B2D52610BE94A)
        Keyboard.Press(Ctrl+Right,2)
        Screen.Paint('3')
        Keyboard.Press(Ctrl+Right,3)
        Screen.Paint('4')
        Screen.Assert(0x91FA33F25664115F)
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('5')
        Screen.Assert(0x7939B4BF72AAB9CA)
        Keyboard.Press(Ctrl+Left,2)
        Screen.Paint('6')
        Keyboard.Press(Ctrl+Left,1)
        Screen.Paint('Back Initial state')
        Screen.Assert(0xECD64DA8EC4ABB22)
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('7')
        Screen.Assert(0x8C4B46EB47038066)
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('8')
        Screen.Assert(0x88133037D51CD5B5)
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('9')
        Screen.Assert(0x7D07BFDFFDFE8F0F)
        Keyboard.Press(Ctrl+Up,2)
        Screen.Paint('10')
        Screen.Assert(0x6B582357BD9EB6F5)
        Keyboard.Press(Ctrl+Up)
        Screen.Paint('Back Initial state')
        Screen.Assert(0xECD64DA8EC4ABB22)
";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        let mut c = Canvas::new(Size::new(20, 10), layout!("x:1,y:1,w:4,h:3"), canvas::Flags::None);
        let s = c.drawing_surface_mut();
        s.write_string(
            0,
            0,
            "         11111111112",
            CharAttribute::with_color(Color::White, Color::DarkRed),
            false,
        );
        s.write_string(
            0,
            1,
            "12345678901234567890",
            CharAttribute::with_color(Color::White, Color::DarkRed),
            false,
        );
        s.fill_horizontal_line(0, 9, 20, Character::new('=', Color::White, Color::DarkRed, CharFlags::None));
        for i in 2..10 {
            s.write_char(
                0,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                7,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                14,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
            s.write_char(
                19,
                i,
                Character::new(((i + 48) as u8) as char, Color::White, Color::DarkRed, CharFlags::None),
            );
        }
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_background_char() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0x209459BC48B6383C)
";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        let mut c = Canvas::new(Size::new(2, 2), layout!("x:1,y:1,w:15,h:4"), canvas::Flags::None);
        let s = c.drawing_surface_mut();
        s.clear(Character::new('X', Color::Yellow, Color::DarkRed, CharFlags::None));
        c.set_background(Character::new('.', Color::White, Color::Black, CharFlags::None));
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_on_scrollbars() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0x5482fcc49857230a)
        Keyboard.Press(Tab)
        Screen.Paint('Canvas focused')
        Screen.Assert(0x688773f2f69a827b)
        Keyboard.Press(Right,5)
        Screen.Paint('bottom scrollbar moved with keys')
        Screen.Assert(0x824c6aac59e00fc0)
        Keyboard.Press(Down,3)
        Screen.Paint('vertical scrollbar moved with keys')
        Screen.Assert(0x65f048227a2f5326)
        Keyboard.Press(Right,20)
        Keyboard.Press(Down,20)
        Screen.Paint('Scrollbars on bottom-right')
        Screen.Assert(0x2001b1a95626920f)
        Mouse.Move(49,7)
        Mouse.Click(49,7,left)
        Mouse.Move(31,13)
        Mouse.Click(31,13,left)
        Mouse.Move(44,16)
        Screen.Paint('scroll bars moved with mouse')
        Screen.Assert(0x58c2e5881e384722)
        Mouse.Move(31,13)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Screen.Paint('move even more through left')
        Screen.Assert(0x94a715f8bdb37e60)
        Mouse.Move(49,7)
        Mouse.Click(49,7,left)
        Mouse.Click(49,7,left)
        Mouse.Click(49,7,left)
        Mouse.Click(49,7,left)
        Mouse.Click(49,7,left)
        Mouse.Click(49,7,left)
        Screen.Paint('move to top')
        Screen.Assert(0xd602abd0107382d7)
        Mouse.Move(31,13)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Mouse.Click(31,13,left)
        Screen.Paint('Move to left')
        Screen.Assert(0xda9461e4fdcc6780)
        Mouse.Move(32,13)
        Screen.Paint('Mouse hover over bottom scrollbar')
        Screen.Assert(0xa8a93bbcfdf66b2d)
        Mouse.Press(32,13,left)
        Mouse.Move(41,13)
        Mouse.Release(41,13,left)
        Screen.Paint('Scroll moved via drag')
        Screen.Assert(0x4dc5e7857a64e487)
        Mouse.Move(49,8)
        Mouse.Press(49,8,left)
        Mouse.Move(49,10)
        Mouse.Release(49,10,left)
        Screen.Paint('Scroll move via drag (vertical)')
        Screen.Assert(0xd70e2e289ca96e54)
        Mouse.Move(48,13)
        Screen.Paint('Hover over window with scroll enabled')
        Screen.Assert(0x51e83736974739af)
        Mouse.Move(40,9)
        Mouse.Press(40,9,left)
        Mouse.Move(36,11)
        Mouse.Release(36,11,left)
        Screen.Paint('Move via direct drag from surface')
        Screen.Assert(0xaf34cf74037cd71e)
        Keyboard.Press(Tab)
        Mouse.Move(49,13)
        Screen.Paint('Hover over window (but with focus on button)')
        Screen.Assert(0x4e8b05d573a197ab)    
";
    let text: &str = r"012345678901234567890123456789
/- Some Text To Test -\
\=====================/
| () () () () () () ()| => 123
|---------------------|
\=-=-=-=-=-=-=-=-=-=-=/
 \-=-=-=-=-=-=-=-=-=-/
  \-=-=-=-=-=-=-=-=-/
   \===============/
    \ooooooooooooo/ => 1234567
";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");
        let mut c = Canvas::new(Size::new(30, 10), layout!("l:20,t:0,r:0,b:0"), canvas::Flags::ScrollBars);
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, text, CharAttribute::with_color(Color::White, Color::Black), true);
        w.add(c);
        w.add(button!("Test,l:1,t:1,w:10")); // removed a:tl,
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_on_scrollbars_resize() {
    let script = "
    { screen.visible = false }
    Screen.Paint('Initial State')
    Screen.Assert(0x5482fcc49857230a)
    Keyboard.Press(Tab)
    Screen.Paint('Focus on Canvas')
    Screen.Assert(0x966ee395984d4a52)
    Mouse.Move(48,13)
    Mouse.Drag(48,13,53,18)
    Mouse.Move(56,18)
    Screen.Paint('Right scroll bar disabled')
    Screen.Assert(0x16c9777fb66b6367)
    Mouse.Move(53,18)
    Mouse.Drag(53,18,58,18)
    Mouse.Move(34,6)
    Mouse.Drag(34,6,27,1)
    Mouse.Move(50,13)
    Mouse.Drag(50,13,58,13)
    Screen.Paint('Bottom scroll bar disabled')
    Screen.Assert(0x8f9d0e2f5da48de2)
    Mouse.Move(41,13)
    Mouse.Click(41,13,left)
    Mouse.Move(31,13)
    Mouse.Click(31,13,left)
    Mouse.Move(52,13)
    Mouse.Click(52,13,left)
    Mouse.Move(58,11)
    Mouse.Click(58,11,left)
    Mouse.Move(58,7)
    Mouse.Click(58,7,left)
    Mouse.Move(58,4)
    Mouse.Click(58,4,left)
    Mouse.Move(28,13)
    Mouse.Click(28,13,left)
    Screen.Paint('Nothing hapens after click on scrollbars')
    Screen.Assert(0x41f0bfa8a7682c72)
    Mouse.Move(58,13)
    Mouse.Drag(58,13,38,7)
    Mouse.Move(41,10)
    Screen.Paint('right scrollbar is hidden')
    Screen.Assert(0xc5fbc8e124456a4c)
    Mouse.Move(38,7)
    Mouse.Drag(38,7,38,9)
    Mouse.Move(39,12)
    Screen.Paint('right scrollbar visible')
    Screen.Assert(0xc7827de70d4271d4)
    Mouse.Move(37,9)
    Mouse.Drag(37,9,31,9)
    Screen.Paint('bottom scollbar hidden')
    Screen.Assert(0x78790845f2cd8e40)        
";
    let text: &str = r"012345678901234567890123456789
/- Some Text To Test -\
\=====================/
| () () () () () () ()| => 123
|---------------------|
\=-=-=-=-=-=-=-=-=-=-=/
 \-=-=-=-=-=-=-=-=-=-/
  \-=-=-=-=-=-=-=-=-/
   \===============/
    \ooooooooooooo/ => 1234567
";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");
        let mut c = Canvas::new(Size::new(30, 10), layout!("l:20,t:0,r:0,b:0"), canvas::Flags::ScrollBars);
        c.set_components_toolbar_margins(2, 1);
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, text, CharAttribute::with_color(Color::White, Color::Black), true);
        w.add(c);
        w.add(button!("Test,l:1,t:1,w:10")); // removed a:tl,
        w
    }).run().unwrap();
}

#[test]
fn check_macro_init_1() {
    let script = "
    { screen.visible = false }
    Screen.Paint('Initial State')
    Screen.Assert(0x5482fcc49857230a)
    Keyboard.Press(Tab)
    Screen.Paint('Focus')
    Screen.Assert(0x966EE395984D4A52)
";
    let text: &str = r"012345678901234567890123456789
/- Some Text To Test -\
\=====================/
| () () () () () () ()| => 123
|---------------------|
\=-=-=-=-=-=-=-=-=-=-=/
 \-=-=-=-=-=-=-=-=-=-/
  \-=-=-=-=-=-=-=-=-/
   \===============/
    \ooooooooooooo/ => 1234567
";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");
        let mut c = canvas!("'30 x 10',l:20,t:0,r:0,b:0,flags=Scrollbars,lsm=2,tsm=1");
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, text, CharAttribute::with_color(Color::White, Color::Black), true);
        w.add(c);
        w.add(button!("Test,l:1,t:1,w:10")); // removed a:tl,
        w
    }).run().unwrap();
}

#[test]
fn check_macro_init_2() {
    let script = "
    { screen.visible = false }
    Screen.Paint('Initial State')
    Screen.Assert(0x30DC80BF114CEFBE)     
    Keyboard.Press(Tab)
    Screen.Paint('With focus')
    Screen.Assert(0x4709CADE1C0994D3)
";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");
        let mut c = canvas!("'4 x 2',l:20,t:0,r:0,b:0,flags=Scrollbars,lsm=3,tsm=1,back={X,fore:Green,Back:Yellow}");
        let s = c.drawing_surface_mut();
        s.clear(char!("<->,r,black"));
        w.add(c);
        w.add(button!("Test,l:1,t:1,w:10")); // removed a:tl,
        w
    }).run().unwrap();
}

#[test]
fn check_pageup_pagedown() {
    let text = r"--- From Wiki ----
Rust is a multi-paradigm, general-purpose 
programming language that emphasizes performance, 
type safety, and concurrency. It enforces memory 
safety—meaning that all references point to valid 
memory—without a garbage collector. To 
simultaneously enforce memory safety and prevent 
data races, its 'borrow checker' tracks the object 
lifetime of all references in a program during 
compilation. Rust was influenced by ideas from 
functional programming, including immutability, 
higher-order functions, and algebraic data types. 
It is popular for systems programming.

From: https://en.wikipedia.org/wiki/Rust_(programming_language)
";
    let script = "
{ screen.visible = false }
Terminal.Resize(60,20)
Screen.Paint('Initial state')
Screen.Assert(0xc9196f52d863ff88)
Keyboard.Press(PageDown)
Screen.Paint('Page down (first line: simultabeously ...)')
Screen.Assert(0x27f6cbecd53c03f8)
Keyboard.Press(PageDown)
Screen.Paint('Page Down (first line: compilation. ....)')
Screen.Assert(0xe1527c32d87dfd3b)
Keyboard.Press(PageDown)
Screen.Paint('Another page down (nothing changes)')
Screen.Assert(0xe1527c32d87dfd3b)
Keyboard.Press(PageUp)
Screen.Paint('Page Up (first line: type safety, and ...)')
Screen.Assert(0x9e29d2f1826c129)
Keyboard.Press(PageUp)
Screen.Paint('Back to the initial state')
Screen.Assert(0xc9196f52d863ff88)
";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");
        let mut c = canvas!("'60x15',d:f,flags=ScrollBars,lsm:3,tsm:1");
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, text, CharAttribute::with_color(Color::White, Color::Black), true);
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_surface() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0x98D5E1882902B363)
        Keyboard.Press(Enter)
        Screen.Paint('Resized')
        Screen.Assert(0xE8ACC85E3F652EA2)
    ";
    const TEXT: &str = r"--- From Wiki ----
    Rust is a multi-paradigm, general-purpose 
    programming language that emphasizes performance, 
    type safety, and concurrency. It enforces memory 
    safety—meaning that all references point to valid 
    memory—without a garbage collector. To 
    simultaneously enforce memory safety and prevent 
    data races, its 'borrow checker' tracks the object 
    lifetime of all references in a program during 
    compilation. Rust was influenced by ideas from 
    functional programming, including immutability, 
    higher-order functions, and algebraic data types. 
    It is popular for systems programming.
    
    From: https://en.wikipedia.org/wiki/Rust_(programming_language)
    ";

    #[Window(events = ButtonEvents, internal: true)]
    struct MyWin {
        viewer: Handle<Canvas>,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("'My Win',a:c,w:40,h:16"),
                viewer: Handle::None,
            };
            let mut c = Canvas::new(Size::new(6, 3), layout!("l:15,t:0,b:0,r:0"), canvas::Flags::ScrollBars);
            let s = c.drawing_surface_mut();
            s.write_string(0, 0, TEXT, CharAttribute::with_color(Color::White, Color::Black), true);
            win.viewer = win.add(c);
            win.add(button!("Test,l:1,t:1,w:10")); // removed: a:tl,
            win
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
            let h = self.viewer;
            if let Some(canvas) = self.control_mut(h) {
                canvas.resize_surface(Size::new(60, 15));
                canvas
                    .drawing_surface_mut()
                    .write_string(0, 0, TEXT, CharAttribute::with_color(Color::White, Color::Black), true);
            }
            EventProcessStatus::Processed
        }
    }

    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x479AB05739A30F31)
        Mouse.Scroll(25,10,down,1)
        Screen.Paint('2. Move scrollbar down')
        Screen.Assert(0x771A5BA8169E8B8)
        Mouse.Scroll(25,10,right,3)
        Screen.Paint('3. Move scrollbar right')
        Screen.Assert(0x6E43010B3FDC45D2)
        Mouse.Scroll(25,10,down,5)
        Screen.Paint('4. Move scrollbar down (again)')
        Screen.Assert(0x72E84695E5A9938)
        Mouse.Scroll(25,10,right,6)
        Screen.Paint('5. Move scrollbar right')
        Screen.Assert(0x39AB1CFAC81B3418)
        Mouse.Scroll(25,10,up,2)
        Screen.Paint('6. Move scrollbar up')
        Screen.Assert(0xC6AC6E97FD8AD032)
        Mouse.Scroll(25,10,left,8)
        Screen.Paint('7. Move scrollbar left')
        Screen.Assert(0x1FD93707DFAA63B6)
        Mouse.DoubleClick(25,10,left)
        Screen.Paint('8. Double click (nothing happens - same hash as stept 7)')
        Screen.Assert(0x1FD93707DFAA63B6)
    ";
    const TEXT: &str = r"--- From Wiki ----
    Rust is a multi-paradigm, general-purpose 
    programming language that emphasizes performance, 
    type safety, and concurrency. It enforces memory 
    safety—meaning that all references point to valid 
    memory—without a garbage collector. To 
    simultaneously enforce memory safety and prevent 
    data races, its 'borrow checker' tracks the object 
    lifetime of all references in a program during 
    compilation. Rust was influenced by ideas from 
    functional programming, including immutability, 
    higher-order functions, and algebraic data types. 
    It is popular for systems programming.
    
    From: https://en.wikipedia.org/wiki/Rust_(programming_language)
    ";

    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        let mut c = canvas!("'60x15',d:f,flags=ScrollBars,lsm:3,tsm:1");
        c.clear_background();
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, TEXT, CharAttribute::with_color(Color::White, Color::Black), true);
        w.add(c);
        w
    }).run().unwrap();
}

#[cfg(feature = "TRUE_COLORS")]
#[test]
fn check_true_colors_rendering() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xBF4312A1691D7AD8)
    ";
    App::new().size(Size::new(70, 20)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        let mut c = canvas!("'68x15',d:f,flags=ScrollBars,lsm:3,tsm:1");
        c.clear_background();
        let s = c.drawing_surface_mut();
        for i in 0..64 {
            let v = (i * 4) as u8;
            s.write_char(1 + i, 1, Character::new(' ', Color::Black, Color::RGB(v, 0, 0), CharFlags::None));
            s.write_char(1 + i, 3, Character::new(' ', Color::Black, Color::RGB(0, v, 0), CharFlags::None));
            s.write_char(1 + i, 5, Character::new(' ', Color::Black, Color::RGB(0, 0, v), CharFlags::None));
            s.write_char(1 + i, 7, Character::new(' ', Color::Black, Color::RGB(v, v, v), CharFlags::None));
        }
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_char_flags() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xCF13E28C3D4AADA9)
    ";
    App::new().size(Size::new(70, 20)).debug_script(script).window(|| {
        let mut win = window!("Title:'Character Formatting Demo',a:c,w:60,h:20,flags:Sizeable");
        let mut c = canvas!("'60x20',d:f,flags=ScrollBars,lsm:3,tsm:1");
        let s = c.drawing_surface_mut();

        let normal_attr = charattr!("white,black");
        let bold_attr = charattr!("white,black,attr:Bold");
        let italic_attr = charattr!("white,black,attr:Italic");
        let underline_attr = charattr!("white,black,attr:Underline");
        let bold_italic_attr = charattr!("white,black,attr:Bold+Italic");
        let bold_underline_attr = charattr!("white,black,attr:Bold+Underline");
        let italic_underline_attr = charattr!("white,black,attr:Italic+Underline");
        let all_formats_attr = charattr!("white,black,attr:Bold+Italic+Underline");

        s.write_string(3, 2, "This is normal text", normal_attr, false);
        s.write_string(3, 4, "This is bold text", bold_attr, false);
        s.write_string(3, 6, "This is italic text", italic_attr, false);
        s.write_string(3, 8, "This is underlined text", underline_attr, false);
        s.write_string(3, 10, "Bold + Italic", bold_italic_attr, false);
        s.write_string(3, 12, "Bold + Underline", bold_underline_attr, false);
        s.write_string(3, 14, "Italic + Underline", italic_underline_attr, false);
        s.write_string(3, 16, "All three formats (Bold + Italic + Underline)", all_formats_attr, false);

        win.add(c);
        win
    }).run().unwrap();
}

#[test]
fn check_colors_schema_false() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x29C1D764587643BE)
    ";
    App::new().size(Size::new(70, 20)).debug_script(script).palette(crate::backend::Palette::BuiltIn).window(|| {
        let mut win = window!("Title:'Colors',a:c,w:60,h:20,flags:Sizeable");
        let mut c = canvas!("'60x20',d:f,flags=ScrollBars,lsm:3,tsm:1");
        let s = c.drawing_surface_mut();
        for b in 0..16 {
            let back = Color::from_value(b).unwrap();
            for f in 0..16 {
                let fore = Color::from_value(f).unwrap();
                s.write_string(f as i32 * 2 + 2, b as i32 + 1, "()", CharAttribute::with_color(fore, back), false);
            }
        }

        win.add(c);
        win
    }).run().unwrap();
}


#[test]
fn check_terminal_palette() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x29C1D764587643BE)
    ";
    App::new().size(Size::new(70, 20)).debug_script(script).palette(crate::backend::Palette::Terminal).window(|| {
        let mut win = window!("Title:'Colors',a:c,w:60,h:20,flags:Sizeable");
        let mut c = canvas!("'60x20',d:f,flags=ScrollBars,lsm:3,tsm:1");
        let s = c.drawing_surface_mut();
        for b in 0..16 {
            let back = Color::from_value(b).unwrap();
            for f in 0..16 {
                let fore = Color::from_value(f).unwrap();
                s.write_string(f as i32 * 2 + 2, b as i32 + 1, "()", CharAttribute::with_color(fore, back), false);
            }
        }

        win.add(c);
        win
    }).run().unwrap();
}
