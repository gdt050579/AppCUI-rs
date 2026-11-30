use crate::prelude::*;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded (3 rows)')   
        Screen.Assert(0xDDEF06221F6E1482)  
        Keyboard.Press(Space)
        Screen.Paint('3. Back to initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        w.add(CharPicker::new(Some('a'),LayoutBuilder::new().x(1).y(1).width(20).build()));
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_all() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded (3 rows)')   
        Screen.Assert(0xDE871A7CD2881D34)  
        Keyboard.Press(Space)
        Screen.Paint('3. Back to initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        w.add(charpicker!("a,x:1,y:1,w:20,sets:[*]"));
        w
    }).run().unwrap();
}

#[test]
fn check_create_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded (3 rows)')   
        Screen.Assert(0x460C52EC7CFAF066)  
        Keyboard.Press(Space)
        Screen.Paint('3. Back to initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        w.add(charpicker!("a,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_create_macro_with_code() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded (3 rows)')   
        Screen.Assert(0x460C52EC7CFAF066)  
        Keyboard.Press(Space)
        Screen.Paint('3. Back to initial state')   
        Screen.Assert(0x89DCEE13ABCD4574)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        w.add(charpicker!("x:1,y:1,w:20,code: 97"));
        w
    }).run().unwrap();
}


#[test]
fn check_ctor_one_set() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xC8F1ACF560D85904)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down')   
        Screen.Assert(0xBA5C4FBD4C2E24E6)  
        Keyboard.Press(Down)
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        let set = charpicker::Set::new("Vowals", "AEIOUaeiou").unwrap();
        w.add(CharPicker::with_set(Some('e'), layout!("x:1,y:1,w:20"), set));
        w
    }).run().unwrap();
}

#[test]
fn check_expand_up_and_down() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (focus on second control)')   
        Screen.Assert(0x79B93797825FB3D4)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded up (second control)')   
        Screen.Assert(0x198BBD28407011)  
        Keyboard.Press(Tab)
        Screen.Paint('3. Focus on first charpicker')   
        Screen.Assert(0x1D6ABC5029E07D2C)  
        Keyboard.Press(Space)
        Screen.Paint('4. Expanded down (first control)')   
        Screen.Assert(0xD9C071575AE05055)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,char: 0"));
        w.add(charpicker!("l:1,b:1,r:1,code: 41"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down')   
        Screen.Assert(0x65004700C4283CED)  
        Keyboard.Press(Down)
        Screen.Paint('3. Letter <E> selected')   
        Screen.Assert(0x39FF15AAEDD4F1C1)  
        Keyboard.Press(Left)
        Screen.Paint('4. Letter <D> selected')   
        Screen.Assert(0x35E683866FA4AD79)  
        Keyboard.Press(Right,3)
        Screen.Paint('5. Letter <G> selected')   
        Screen.Assert(0x6D1218E62C360CD)  
        Keyboard.Press(Down,1)
        Screen.Paint('6. Letter <K> selected')   
        Screen.Assert(0x8126AA535DD818E0)  
        Keyboard.Press(Down,3)
        Screen.Paint('7. Letter <W> selected')   
        Screen.Assert(0x1094432CC98C84D8)  
        Keyboard.Press(Right,2)
        Screen.Paint('8. Letter <Y> selected')   
        Screen.Assert(0x1B312457A3405AE0)  
        Keyboard.Press(Left,4)
        Keyboard.Press(Up,3)
        Keyboard.Press(Left,8)
        Screen.Paint('9. Letter <A> selected')   
        Screen.Assert(0x65004700C4283CED)  
        Keyboard.Press(Right)
        Keyboard.Press(PageUp)
        Screen.Paint('10. Char <6> selected (row:1, line:1)')   
        Screen.Assert(0x68F81497AFD3755A)  
        Keyboard.Press(PageUp)
        Screen.Paint('11. Char <*> selected')   
        Screen.Assert(0x553786F42017271C)  
        Keyboard.Press(PageUp)
        Screen.Paint('12. Char < > (space) selected')   
        Screen.Assert(0x4ECC9CE7E41B55DF)  
        Keyboard.Press(Right,2)
        Keyboard.Press(PageDown)
        Screen.Paint('13. Char <.> selected')   
        Screen.Assert(0x7950CC10C1D8B48C)  
        Keyboard.Press(PageDown)
        Screen.Paint('14. Char <:> (line: 3, row: 3) selected')   
        Screen.Assert(0xE3994812C8D775BD)  
        Keyboard.Press(PageDown)
        Screen.Paint('15. Letter <F> selected')   
        Screen.Assert(0x240DAE0EAD2556BD)  
        Keyboard.Press(Home)
        Screen.Paint('16. Char < > (space) selected (back home)')   
        Screen.Assert(0x4ECC9CE7E41B55DF)  
        Keyboard.Press(End)
        Screen.Paint('17. Char <~> (last char) selected')   
        Screen.Assert(0x6FBE8396B77AED3D)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_scroll_view() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down')   
        Screen.Assert(0x65004700C4283CED)  
        Keyboard.Press(Down)
        Screen.Paint('3. Letter <E> selected')   
        Screen.Assert(0x39FF15AAEDD4F1C1)  
        Keyboard.Press(Alt+Down)
        Screen.Paint('4. Letter <E> selected, scroll starts from <E>')   
        Screen.Assert(0xA4B17004684B8ED)  
        Keyboard.Press(Ctrl+Down,2)
        Screen.Paint('5. Letter <E> selected (not visible), scroll starts from <M>')   
        Screen.Assert(0x1708AF1B9438F911)  
        Keyboard.Press(Ctrl+Up)
        Screen.Paint('6. Letter <E> selected (not visible), scroll starts from <I>')   
        Screen.Assert(0x3246559469614989)  
        Keyboard.Press(Alt+Up,3)
        Screen.Paint('7. Letter <E> selected, scroll starts from <=>')   
        Screen.Assert(0xB3208D72921A80DD)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_escape() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down')   
        Screen.Assert(0x65004700C4283CED)  
        Keyboard.Press(Escape)
        Screen.Paint('3. Packed again')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Escape)
        Screen.Paint('4. Exit window')   
        Screen.Assert(0x97CFA8E09EF9879D)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_chars() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down')   
        Screen.Assert(0x65004700C4283CED)  
        Keyboard.TypeText('0')
        Screen.Paint('3. Character <0> is not set (row:1, col:1)')   
        Screen.Assert(0xD6AF1A0F970524E6)  
        Keyboard.TypeText(':')
        Screen.Paint('4. Character <:> is not set (row:3, col:3)')   
        Screen.Assert(0xE3994812C8D775BD)  
        Keyboard.TypeText('z')
        Screen.Paint('5. Character <z> is not set (row:3, col:3)')   
        Screen.Assert(0x5B5C442256534B1)  
        Keyboard.TypeText('G')
        Screen.Paint('6. Character <G> is not set (row:1, col:3)')   
        Screen.Assert(0xD8A1E8478C65CC79)  
        Keyboard.TypeText('▒')
        Screen.Paint('7. Nothing chagest as ▒ is not in the set')   
        Screen.Assert(0xD8A1E8478C65CC79)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_change_sets() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down (current set: Ascii)')   
        Screen.Assert(0xD721C8C4FDA0F9F5)  
        Keyboard.Press(Alt+Right)
        Screen.Paint('3. Move to set Braille')   
        Screen.Assert(0xB88956750EA2542B)  
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('4. Move to set Animals')   
        Screen.Assert(0x48BCC9693003963F)  
        Keyboard.Press(Alt+Right)
        Screen.Paint('5. Last set (no change)')   
        Screen.Assert(0x48BCC9693003963F)  
        Keyboard.Press(Ctrl+Left)
        Screen.Paint('6. Move to set Braille')   
        Screen.Assert(0xB88956750EA2542B)  
        Keyboard.Press(Alt+Left)
        Screen.Paint('7. Move to set Ascii (first character (space) is selecte)')   
        Screen.Assert(0x2BD74D5589035BC7)          
        Keyboard.Press(Alt+Left)
        Screen.Paint('8. Nothing changes (already at first set)')   
        Screen.Assert(0x2BD74D5589035BC7)          
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii,Braille,Animals],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_paste() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down (current set: Ascii)')   
        Screen.Assert(0xD721C8C4FDA0F9F5)  
        Keyboard.Press(Ctrl+V)
        Screen.Paint('3. Rmains the same (nothing to paste)')   
        Screen.Assert(0xD721C8C4FDA0F9F5)  
        Clipboard.SetText('z')
        Keyboard.Press(Ctrl+V)
        Screen.Paint('4. Seleced character is <z>')   
        Screen.Assert(0x2696253A2ED859F5)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii,Braille,Animals],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_navigation_copy() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xECFFDFB22EF3A9AF)  
        Keyboard.Press(Space)
        Screen.Paint('2. Expanded down (current set: Ascii)')   
        Screen.Assert(0xD721C8C4FDA0F9F5)  
        Keyboard.Press(Right,6)
        Screen.Paint('3. Current char is <G>')   
        Screen.Assert(0xB319CD11C2DD3B65)  
        Keyboard.Press(Ctrl+C)
        Screen.Paint('4. Character copied')   
        Screen.Assert(0xB319CD11C2DD3B65) 
        Clipboard.Assert('G') 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8");
        w.add(charpicker!("x:1,y:1,w:15,sets:[Ascii,Braille,Animals],char:A"));
        w
    }).run().unwrap();
}

#[test]
fn check_expand_up_and_down_via_mouse() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (focus on second control)')   
        Screen.Assert(0x79B93797825FB3D4)  
        Mouse.Move(20,2)
        Screen.Paint('2. Mouse over first charpicker')   
        Screen.Assert(0x963675ABFFBF05E2)  
        Mouse.Click(20,2,left)
        Screen.Paint('3. first charpicker expanded')   
        Screen.Assert(0xD9C071575AE05055)  
        Mouse.Click(20,2,left)
        Screen.Paint('4. first charpicker packed')   
        Screen.Assert(0x1D6ABC5029E07D2C)  
        Mouse.Click(20,12,left)
        Screen.Paint('5. second charpicker expanded')   
        Screen.Assert(0x198BBD28407011)  
        Mouse.Click(20,12,left)
        Screen.Paint('6. second charpicker packed')   
        Screen.Assert(0x79B93797825FB3D4)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,char: 0"));
        w.add(charpicker!("l:1,b:1,r:1,code: 41"));
        w
    }).run().unwrap();
}

#[test]
fn check_set_none_via_mouse() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (focus on second control)')   
        Screen.Assert(0x79B93797825FB3D4)  
        Mouse.Move(20,2)
        Screen.Paint('2. Mouse over first charpicker')   
        Screen.Assert(0x963675ABFFBF05E2)  
        Mouse.Click(20,2,left)
        Screen.Paint('3. first charpicker expanded')   
        Screen.Assert(0xD9C071575AE05055)  
        Mouse.Move(9,10)
        Screen.Paint('4. Hover over None button')   
        Screen.Assert(0xD91B40CA0DA7BE45)  
        Mouse.Press(9,10,left)
        Screen.Paint('5. Hold None button')   
        Screen.Assert(0x29FAE6267EDC3EB5)  
        Mouse.Release(9,10,left)
        Screen.Paint('6. Release None button (value is now None)')   
        Screen.Assert(0xDFE0514F5DB45992)  
        Mouse.Click(20,12,left)
        Screen.Paint('7. second charpicker expanded')   
        Screen.Assert(0xAF1B7D96348EA8F)  
        Mouse.Move(7,11)
        Screen.Paint('8. Hover over None button')   
        Screen.Assert(0x9EAD7A9A239468FF)  
        Mouse.Press(7,11,left)
        Screen.Paint('9. Hold None button')   
        Screen.Assert(0x7EE17BFAC03F3997)  
        Mouse.Release(7,11,left)
        Screen.Paint('10. Release None button (value is now None)')   
        Screen.Assert(0x371CB57507BC9A19)  
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,char: 0"));
        w.add(charpicker!("l:1,b:1,r:1,code: 41"));
        w
    }).run().unwrap();
}

#[test]
fn check_change_sets_via_mouse_expand_from_top() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x6EB73C011EEF023B)  
        Mouse.Click(20,2,left)
        Screen.Paint('2. charpicker expanded')   
        Screen.Assert(0x307446D3D5EE2D90)  
        Mouse.Move(35,4)
        Screen.Paint('3. Hover over > button')   
        Screen.Assert(0x469C0437F562EAF8)  
        Mouse.Press(35,4,left)
        Screen.Paint('4. Hold > button')   
        Screen.Assert(0x1D5C8180237593B4)  
        Mouse.Release(35,4,left)
        Screen.Paint('5. Release > button (set is now Braille)')   
        Screen.Assert(0x971965F815ED1D8B)  
        Mouse.Click(35,4,left)
        Screen.Paint('6. Set is now Animals')   
        Screen.Assert(0x3A6BCF382C82CF17)  
        Mouse.Click(35,4,left)
        Screen.Paint('7. Nothing changes ( > button is inactive)')   
        Screen.Assert(0x3A6BCF382C82CF17)  
        Mouse.Move(4,4)
        Screen.Paint('8. Hover over < button')   
        Screen.Assert(0xD9346209BB83504F)  
        Mouse.Press(4,4,left)
        Screen.Paint('9. Hold < button')   
        Screen.Assert(0xE4D71946AF7731F3)  
        Mouse.Release(4,4,left)
        Screen.Paint('10. Release < button (set is now Braille)')   
        Screen.Assert(0x271C2CA2EE660F4B)  
        Mouse.Click(4,4,left)
        Screen.Paint('11. Set is now Ascii')   
        Screen.Assert(0x102BF166271EC867)  
        Mouse.Click(4,4,left)
        Screen.Paint('12. Nothing changes ( < button is inactive)')   
        Screen.Assert(0x102BF166271EC867)  
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,sets: [Ascii, Braille, Animals]"));
        w
    }).run().unwrap();
}


#[test]
fn check_change_sets_via_mouse_expand_from_bottom() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xC5A937A08B015E6B)  
        Mouse.Click(20,12,left)
        Screen.Paint('2. charpicker expanded')   
        Screen.Assert(0xB3EC99E73DE7F1E8)  
        Mouse.Move(35,5)
        Screen.Paint('3. Hover over > button')   
        Screen.Assert(0x6045B0AF7A710530)  
        Mouse.Press(35,5,left)
        Screen.Paint('4. Hold > button')   
        Screen.Assert(0x8E773710AC00CB98)  
        Mouse.Release(35,5,left)
        Screen.Paint('5. Release > button (set is now Braille)')   
        Screen.Assert(0xE095C96310B964FF)  
        Mouse.Click(35,5,left)
        Screen.Paint('6. Set is now Animals')   
        Screen.Assert(0x85E3C7186812D7E3)  
        Mouse.Click(35,5,left)
        Screen.Paint('7. Nothing changes ( > button is inactive)')   
        Screen.Assert(0x85E3C7186812D7E3)  
        Mouse.Move(4,5)
        Screen.Paint('8. Hover over < button')   
        Screen.Assert(0x77B705DDE9FDD07B)  
        Mouse.Press(4,5,left)
        Screen.Paint('9. Hold < button')   
        Screen.Assert(0x511E92286B205C27)  
        Mouse.Release(4,5,left)
        Screen.Paint('10. Release < button (set is now Braille)')   
        Screen.Assert(0xE4686A1E30ABCC6F)  
        Mouse.Click(4,5,left)
        Screen.Paint('11. Set is now Ascii')   
        Screen.Assert(0x2D206D16A0C0EF13)  
        Mouse.Click(4,5,left)
        Screen.Paint('12. Nothing changes ( < button is inactive)')   
        Screen.Assert(0x2D206D16A0C0EF13)  
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,b:1,r:1,sets: [Ascii, Braille, Animals]"));
        w
    }).run().unwrap();
}

#[test]
fn check_change_char_via_mouse_expand_from_top() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x6EB73C011EEF023B)  
        Mouse.Click(20,2,left)
        Screen.Paint('2. charpicker expanded')   
        Screen.Assert(0x307446D3D5EE2D90)  
        Mouse.Move(19,6)
        Screen.Paint('3. Hover over <0> character')   
        Screen.Assert(0xE453CDBC3532E1D8)  
        Mouse.Move(34,9)
        Screen.Paint('4. Hover over <K> character')   
        Screen.Assert(0x7383BB5C2BD82298)  
        Mouse.Click(22,9, left)
        Screen.Paint('5. Selected character is <G>')   
        Screen.Assert(0xFED46F2CC0D70D8E)  
        Mouse.Click(20,2,left)
        Mouse.Move(37,7)
        Screen.Paint('6. Outside hover aria (nothing happens)')   
        Screen.Assert(0x8E2E80DFF7723D75)  
        Mouse.Click(37,7, left)
        Screen.Paint('7. Outside clickable aria (nothing happens)')   
        Screen.Assert(0x8E2E80DFF7723D75)  
        Mouse.Click(20,13, left)
        Screen.Paint('8. Control is packed')   
        Screen.Assert(0xFED46F2CC0D70D8E)  
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,sets: [Ascii, Braille, Animals]"));
        w
    }).run().unwrap();
}

#[test]
fn check_change_char_via_mouse_expand_from_bottom() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xC5A937A08B015E6B)  
        Mouse.Click(20,12,left)
        Screen.Paint('2. charpicker expanded')   
        Screen.Assert(0xB3EC99E73DE7F1E8)  
        Mouse.Move(19,8)
        Screen.Paint('3. Hover over <0> character')   
        Screen.Assert(0x355DBDFFE2CEC90)  
        Mouse.Move(34,10)
        Screen.Paint('4. Hover over <K> character')   
        Screen.Assert(0xD477F9A6494E6270)  
        Mouse.Click(22,10, left)
        Screen.Paint('5. Selected character is <G>')   
        Screen.Assert(0x821FF576DEC8014E)  
        Mouse.Click(20,12,left)
        Mouse.Move(37,7)
        Screen.Paint('6. Outside hover aria (nothing happens)')   
        Screen.Assert(0xA6A1AB11D45D0E09)  
        Mouse.Click(37,7, left)
        Screen.Paint('7. Outside clickable aria (nothing happens)')   
        Screen.Assert(0xA6A1AB11D45D0E09)  
        Mouse.Click(20,13, left)
        Screen.Paint('8. Control is packed')   
        Screen.Assert(0x821FF576DEC8014E)  
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,b:1,r:1,sets: [Ascii, Braille, Animals]"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x6EB73C011EEF023B)  
        Mouse.Click(20,2,left)
        Screen.Paint('2. charpicker expanded')   
        Screen.Assert(0x307446D3D5EE2D90)  
        Mouse.Scroll(20,4,down,1)
        Screen.Paint('3. Move scroll down (1 pos)')   
        Screen.Assert(0x5A96E990FE8FB9B8)  
        Mouse.Scroll(20,4,down,1)
        Screen.Paint('4. Move scroll down (1 pos)')   
        Screen.Assert(0xEDA8EC9863AF449C)  
        Mouse.Scroll(20,4,up,2)
        Screen.Paint('5. Move scroll up (2 pos)')   
        Screen.Assert(0x307446D3D5EE2D90)   
        Mouse.Scroll(20,4,right,1)
        Screen.Paint('6. New set: Braille')   
        Screen.Assert(0xFA1089E0C91CE8D3)         
        Mouse.Scroll(20,4,right,1)
        Screen.Paint('7. New set: Animals')   
        Screen.Assert(0x3A6BCF382C82CF17)         
        Mouse.Scroll(20,4,right,1)
        Screen.Paint('8. Nothing changes (same set - Animals)')   
        Screen.Assert(0x3A6BCF382C82CF17)         
        Mouse.Scroll(20,4,left,1)
        Screen.Paint('9. New set: Braille')   
        Screen.Assert(0xFA1089E0C91CE8D3)         
        Mouse.Scroll(20,4,left,1)
        Screen.Paint('10. New set: Ascii')   
        Screen.Assert(0x102BF166271EC867)         
        Mouse.Scroll(20,4,left,1)
        Screen.Paint('11. Nothing changes - set remains Ascii')   
        Screen.Assert(0x102BF166271EC867)         
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        w.add(charpicker!("l:1,t:1,r:1,sets: [Ascii, Braille, Animals]"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events = CharPicker, internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:40,h:8")
            };
            let mut cp = charpicker!("A,l:1,t:2,r:1,sets:[Ascii]");
            cp.unselect_char();
            me.add(cp);
            me
        }
    }
    impl CharPickerEvents for MyWin {
        fn on_char_changed(&mut self, _handle: Handle<CharPicker>, code: Option<char>) -> EventProcessStatus {
            if let Some(c) = code {
                self.set_title(format!("C:{c}").as_str());
            } else {
                self.set_title("None");
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (None)')   
        Screen.Assert(0xD12EA7ABD24E212E)
        Keyboard.TypeText('A')
        Screen.Paint('2. Selected: A')   
        Screen.Assert(0x8AE217BDA720929A)
        Keyboard.TypeText('Z')
        Screen.Paint('3. Selected: Z')   
        Screen.Assert(0xEE6386FD8EC8744B)
        Keyboard.Press(Up)
        Screen.Paint('4. Selected: Y')   
        Screen.Assert(0xC99CF510730FE40F)
        Keyboard.Press(Space)
        Screen.Paint('5. Expanded')   
        Screen.Assert(0xDFF8616E796F01CB)
        Mouse.Click(5,12,left)
        Screen.Paint('6. None selected')   
        Screen.Assert(0xFE200074A00051E2)
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(MyWin::new).run().unwrap();    
}

#[test]
fn check_no_set() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (char should be None)')   
        Screen.Assert(0x6EB73C011EEF023B)  
        Keyboard.Press(Space)        
        Screen.Paint('2. No painting')   
        Screen.Assert(0x6EB73C011EEF023B) 
        Keyboard.TypeText('abcdefg0123456')
        Keyboard.Press(Up)
        Keyboard.Press(Down)
        Keyboard.Press(Alt+Up)
        Keyboard.Press(Ctrl+Down,10)
        Keyboard.Press(Alt+Left,2)
        Keyboard.Press(Alt+Right,10)
        Screen.Paint('3. Nothing changes')   
        Screen.Assert(0x6EB73C011EEF023B) 
    ";
    App::new().size(Size::new(40, 15)).debug_script(script).window(|| {
        let mut w = window!("Title,d:f");
        let mut c = CharPicker::new(Some('A'), layout!("l:1,t:1,r:1"));
        c.clear_sets();
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_set_ctor() {
    assert!(charpicker::Set::new("Test", "").is_none()); 
    assert!(charpicker::Set::with_interval("Test", u32::MAX, u32::MAX).is_none());

}