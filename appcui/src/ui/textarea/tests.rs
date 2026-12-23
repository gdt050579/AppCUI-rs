use crate::{prelude::*, ui::textarea::textarea::TextPosition};

#[test]
fn check_move_left_right_1() {
    let script = "
        { screen.visible = false }        
        Screen.Paint('Initial State')
        Screen.Assert(0xA7E1DBC20D842008)
        Cursor.Assert(1, 1)

        // pressed Right arrow 4 times
        Keyboard.Press(Right, 4)

        Screen.Paint('Cursor on space')
        Screen.Assert(0xA7E1DBC20D842008)
        Cursor.Assert(5, 1)
    ";

    let text_print = "Unit Test 1";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();

}

#[test]
fn check_move_left_right_2() {
    let script = "
        
        { screen.visible = false }

        // pressed Left arrow 3 times, this should not change the cursor
        Keyboard.Press(Left, 3)
        
        // pressed Right arrow 4 times
        Keyboard.Press(Right, 4)

        Screen.Paint('Cursor on space')
        Screen.Assert(0x4F5508D58B910808)
        Cursor.Assert(9, 1)
    ";

    let text_print = "Unit Test 2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 2", layout!("a:c,w:52,h:10"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_left_right_3() {
    let script = "
        
        { screen.visible = false }

        // pressed Left arrow 3 times, this should not change the cursor
        Keyboard.Press(Left, 3)
        
        // pressed Right arrow 4 times
        Keyboard.Press(Right, 4)

        // pressed Left arrow 3 times
        Keyboard.Press(Left, 3)

        // pressed Right arrow 2 times
        Keyboard.Press(Right, 2)

        Screen.Paint('Cursor on t')
        Screen.Assert(0x4114051D9BA975C9)
        Cursor.Assert(8,0)
    ";

    let text_print = "Unit Test 3";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 3", layout!("a:c,w:52,h:12"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_newline_parsing_move_right_next_line() {
    let script = "
        
        { screen.visible = false }

        // pressed Right arrow 4 times
        Keyboard.Press(Right, 12)

        Screen.Paint('Text with newlines, cursor on N')
        Screen.Assert(0x27515333FFC2FBA2)
        Cursor.Assert(5, 1)
    ";

    let text_print = "Unit Test 4\nNewline test";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 4", layout!("a:c,w:52,h:12"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_newline_parsing() {
    let script = "
        
        { screen.visible = false }

        Screen.Paint('Text with newlines')
        Screen.Assert(0x27515333FFC2FBA2)
    ";

    let text_print = "Unit Test 4\nNewline test";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 4", layout!("a:c,w:52,h:12"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_newline_parsing_move_right_next_line_left_move_back() {
    let script = "
        
        { screen.visible = false }

        // pressed Right arrow 12 times
        Keyboard.Press(Right, 12)

        Keyboard.Press(Left, 4)

        Screen.Paint('Text with newlines, cursor on t')
        Screen.Assert(0x27515333FFC2FBA2)
        Cursor.Assert(13, 0)
    ";

    let text_print = "Unit Test 4\nNewline test";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 4", layout!("a:c,w:52,h:12"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Shift+Right, 4)

        Screen.Paint('Selection 1')
        Screen.Assert(0x9B960662CA00857C)
        Cursor.Assert(5, 1)
    ";

    let text_print = "Unit Test Selection 1";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Right, 6)

        Keyboard.Press(Shift+Left, 3)

        Screen.Paint('Selection 2')
        Screen.Assert(0xA0DC8380AD0B4EA3)
        Cursor.Assert(7, 1)
    ";

    let text_print = "Unit Test Selection 3";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 3", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_3() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Right, 6)

        Keyboard.Press(Shift+Left, 8)

        Screen.Paint('Selection 3')
        Screen.Assert(0xF020E9F24E406958)
        Cursor.Assert(2, 1)
    ";

    let text_print = "Unit Test Selection 3";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 3", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_select_all() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right, 5)
        Keyboard.Press(Ctrl+A)
        Screen.Paint('Select All')
        Screen.Assert(0x6B8761F8A495FFD3)
        Cursor.Assert(21, 1)
        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Unit Test Select All\\n')
    ";

    let text_print = "Unit Test Select All";
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);

    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Select All", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_4_copy() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Right, 6)

        Keyboard.Press(Shift+Left, 8)

        Screen.Paint('Selection 4')
        Screen.Assert(0xA72E33B3E94A4838)
        Cursor.Assert(2, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('ni')
    ";

    let text_print = "Unit Test Selection 4";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 4", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_5_delete() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 4)
        Keyboard.Press(Shift+Right, 6)

        Keyboard.Press(Backspace)

        Screen.Paint('Selection 5')
        Screen.Assert(0x77162F75F8756D8)
        Cursor.Assert(5, 1)
    ";

    let text_print = "Unitzzzzzz Test Selection 5";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 5", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_7_mouse_backspace() {
    let script = "
        
        { screen.visible = false }

        Mouse.Drag(11,1,15,1)
        Screen.Paint('Before Backspace')

        Keyboard.Press(Backspace)
        Screen.Paint('After Backspace')

        Screen.Assert(0x92C8C8286CABDAB0)
        Cursor.Assert(11, 1)
    ";

    let text_print = "Unit Test zzzzSelection 7 - Mouse";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 7", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_8_mouse() {
    let script = "
        
        { screen.visible = false }

        Mouse.Drag(11,1,3,2)

        Screen.Paint('Selection 8')
        Screen.Assert(0x2CCE8D8E09989690)
        Cursor.Assert(3, 2)
    ";

    let text_print = "Unit Test zz\nzzSelection 8 - Mouse";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 8", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_shift_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Down, 2)

        Keyboard.Press(Shift+Left, 1)

        Screen.Paint('Selection 8')
        Screen.Assert(0xF993DA08BB70241D)
        Cursor.Assert(3, 3)
    ";

    let text_print = "Unit Test Selection 8\nMultiline Selection\nUsing Shift Key";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 8", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_shift_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Right, 3)
        Screen.Paint('Selection After Shift+Right')

        Keyboard.Press(Shift+Down, 3)
        Screen.Paint('Selection After Shift+Down')


        Keyboard.Press(Shift+Left, 1)
        Screen.Paint('Selection After Shift+Left')

        Keyboard.Press(Shift+Up, 1)
        Screen.Paint('Selection After Shift+Up')

        Screen.Assert(0x67306E884E6584E6)
        Cursor.Assert(15, 2)
    ";

    let text_print = "Unit Test Selection Shift 2\nMultiline Selection\nUsing Shift Key";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection Shift 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_shift_3() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 5)
        Keyboard.Press(Shift+Right, 3)
        Keyboard.Press(Shift+Down, 3)

        Screen.Paint('Selection Shift 3.1')

        Keyboard.Press(Shift+Left, 6)
        Keyboard.Press(Shift+Up, 2)

        Screen.Paint('Selection Shift 3.2')
        Screen.Assert(0x2983C948E70A1252)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Test')

        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test Selection Shift 3\nMultiline Selection\nUsing Shift Key";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection Shift 3", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_multi_line() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 5)
        Keyboard.Press(Shift+Right, 24)

        Screen.Paint('Selection Multi-Line')
        Screen.Assert(0x8D7285F22873A690)
        Cursor.Assert(10, 2)
    ";

    let text_print = "Unit Test Selection\nMultiline Selection\nUsing Shift Key";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection Multi-Line", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_paste_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 3)
        Keyboard.Press(Shift+Right, 6)

        Keyboard.Press(Shift+Left, 8)

        Screen.Paint('Selection 4')
        Screen.Assert(0xA72E33B3E94A4838)
        Cursor.Assert(2, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('ni')
    ";

    let text_print = "Unit Test Selection 4";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 4", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_paste_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 4)
        Screen.Paint('Before Paste')

        Clipboard.SetText(' Test\\nPaste ')
        Keyboard.Press(Ctrl+V)

        Screen.Paint('Paste 2')
        Screen.Assert(0x122326FBF473D824)
        Cursor.Assert(7, 2)
    ";

    let text_print = "Unit2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Paste 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_paste_3() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 4)

        Screen.Paint('Paste Test No Newline before Paste')

        Clipboard.SetText(' Test Paste')
        Keyboard.Press(Ctrl+V)

        Screen.Paint('Paste Test No Newline')
        Screen.Assert(0x7637BD61981C32F3)
        Cursor.Assert(16, 1)
    ";

    let text_print = "Unit";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Paste 3", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn check_scrolling_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 65)

        Screen.Paint('Scrolling 1')
        Screen.Assert(0x895AF80E2463D0D0)
        Cursor.Assert(58, 1)
    ";

    let text_print = "Unit Test Scrolling, where I try to scroll as much as possible outside the displayed area\nof the text, to see test if the whole display moves";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 65)
        Keyboard.Press(Left, 10)

        Screen.Paint('Scrolling 2')
        Screen.Assert(0xA26661F3D512433)
        Cursor.Assert(48, 1)
    ";

    let text_print = "Unit Test Scrolling, where I try to scroll as much as possible outside the displayed area\nof the text, to see test if the whole display moves";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_3() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 65)
        Screen.Paint('After Right Moves')

        Keyboard.Press(Down, 1)
        Screen.Paint('After Down Moves')

        Keyboard.Press(Left, 1)
        Screen.Paint('After Left Move')

        Screen.Assert(0x487B386668755E06)
        Cursor.Assert(43, 2)
    ";

    let text_print = "Unit Test Scrolling, where I try to scroll as much as possible outside the displayed area\nof the text, to see test if the whole display moves";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling 3", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();

    
}

#[test]
fn check_scrolling_4() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 75)
        Keyboard.Press(Left, 70)

        Screen.Paint('Scrolling 4')
        Screen.Assert(0x50C85D3044D20B5C)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test Scrolling, where I try to scroll as much as possible outside the displayed area\nof the text, to see test if the whole display moves";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling 4", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_enter_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 10)
        Keyboard.Press(Enter, 1)

        Screen.Paint('Unit Test Enter Key')
        Screen.Assert(0x15DF1159B8CBC33C)
        Cursor.Assert(1, 2)
    ";

    let text_print = "Unit Test Enter Key 1";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Enter Key 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_backspace_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 10)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('Unit Test Enter Key')
        Screen.Assert(0x8B7F8B1872D06ADC)
        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test\n Enter Key 2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Enter Key 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_backspace_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 11)

        Keyboard.Press(Backspace, 2)

        Screen.Paint('Unit Test Enter Key')
        Screen.Assert(0x8B7F8B1872D06ADC)
        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test \n Enter Key 2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Enter Key 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_delete_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 9)
        Screen.Paint('Unit Test before Delete newline')
        Keyboard.Press(Delete, 2)
        Screen.Paint('Unit Test Delete newline')
        
        Screen.Assert(0x2BFA0D26576AE2D4)
        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test \n Delete Key";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Delete", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_scrolling_delete_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 9)
        Screen.Paint('Unit Test before Delete newline')
        Keyboard.Press(Delete, 2)
        Screen.Paint('Unit Test Delete newline')
        
        Screen.Assert(0x53FFA5BFCB0C00F0)
        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test \n Delete Key\n\n\n\n\n\n\n\nTest 2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Delete", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn check_line_number_1() {
    let script = "
        
        { screen.visible = false }

        Screen.Paint('Text with newlines and line numbers, cursor on U')
        Screen.Assert(0x30F87B74D74AE698)
        Cursor.Assert(3, 1)
    ";

    let text_print = "Unit Test 5\nLineNumber test";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 5", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Down, 10)

        Screen.Paint('Cursor on Scrolling')
        Screen.Assert(0xE697965D60DC9F74)
        Cursor.Assert(1, 9)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Down, 10)
        Keyboard.Press(Up, 5)

        Screen.Paint('Cursor on Test')
        Screen.Assert(0xE697965D60DC9F74)
        Cursor.Assert(1, 4)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_3() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Down, 15)
        Keyboard.Press(Up, 10)

        Screen.Paint('Cursor on Test')
        Screen.Assert(0x26DEF31B780D274C)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_4() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Down, 2)
        Keyboard.Press(PageDown, 1)

        Screen.Paint('Cursor on Scrolling')
        Screen.Assert(0xE697965D60DC9F74)
        Cursor.Assert(1, 9)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_5() {
    let script = "
        
        //{ screen.visible = false }

        Keyboard.Press(PageDown, 2)

        Screen.Paint('Cursor on Down')
        Screen.Assert(0x2AFAEA882ADB0DD0)
        Cursor.Assert(1, 9)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_6() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(PageDown, 2)

        Screen.Paint('Cursor on Down')
        Screen.Assert(0xF931EEE2A34103F8)

        Keyboard.Press(Up, 2)
        Keyboard.Press(PageUp, 1)

        Screen.Paint('Cursor on Test')
        Screen.Assert(0x26DEF31B780D274C)

        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit\n...\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_move_up_down_7() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Down, 2)
        Keyboard.Press(PageDown, 3)

        Screen.Paint('Cursor on Down')
        Screen.Assert(0xF931EEE2A34103F8)

        Keyboard.Press(Up, 2)
        Keyboard.Press(PageUp, 3)

        Screen.Paint('Cursor on Unit')
        Screen.Assert(0x4453FC08BE22CFE7)

        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit\n...\n...\n...\n...\nTest\n...\n...\n...\n...\nScrolling\n...\n...\n...\n...\nDown";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Scrolling", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_write_1() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 5)

        Keyboard.Press(T)
        Keyboard.Press(E)
        Keyboard.Press(S)
        Keyboard.Press(T)
        Keyboard.Press(Enter)
        Keyboard.Press(W)
        Keyboard.Press(R)
        Keyboard.Press(I)
        Keyboard.Press(T)
        Keyboard.Press(E)

        Screen.Paint('Text Write')
        Screen.Assert(0x27E9105FE0C5638)
        Cursor.Assert(6, 2)
    ";

    let text_print = "Unit ";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Paste 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_write_2() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Right, 4)

        Keyboard.TypeText(' Test')
        Keyboard.Press(Enter)
        Keyboard.TypeText('Write')

        Screen.Paint('Text Write')
        Screen.Assert(0xC40F747070F53B2A)
        Cursor.Assert(6, 2)
    ";

    let text_print = "Unit 2";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Paste 2", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_drag_1() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Press(9,1,left)
        Mouse.Move(3,2)

        Screen.Paint('Mouse Drag 1')

        Mouse.Move(6,1)

        Screen.Paint('Mouse Drag 2')

        Mouse.Release(6,1,left)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Tes')

        Screen.Assert(0xD5F8DC8568E16C25)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn check_mouse_drag_2() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Drag(3,2,9,1)

        Screen.Paint('Mouse Drag')

        // Keyboard.Press(Ctrl+C)
        // Clipboard.Assert('t\\nMou')

        Screen.Assert(0xA02D97F65F1989C9)
        Cursor.Assert(9, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_drag_3() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Drag(1,1,7,1)
        Screen.Paint('Mouse Drag')

        Keyboard.Press(Delete)
        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = " Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn check_selection_down_left_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 4)        
        Keyboard.Press(Down, 3)
        Screen.Paint('After Before Shift+Left')

        Keyboard.Press(Shift+Left, 20)        
        Screen.Paint('Before Shift+Down')

        Keyboard.Press(Shift+Down, 3)        
        Screen.Paint('After Shift+Down')

        Screen.Assert(0x8637EADB203A8AFA)
        Cursor.Assert(8, 5)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_down_left_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 4)        
        Keyboard.Press(Down, 3)
        Screen.Paint('After Before Shift+Left')

        Keyboard.Press(Shift+Left, 25)        
        Screen.Paint('Before Shift+Down')

        Keyboard.Press(Shift+Down, 2)        
        Screen.Paint('After Shift+Down')

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('ud')

        Screen.Assert(0x7EAD0B31C0DDA26E)
        Cursor.Assert(3, 4)
    ";
  
    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_down_left_3() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 5)        
        Keyboard.Press(Down, 4)      
        Screen.Paint('Before Shift+Down')

        Keyboard.Press(Shift+Down, 2)        
        Screen.Paint('After Shift+Down')

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Cargo et Rust')

        Screen.Assert(0xA3B9684803AAD769)
        Cursor.Assert(19, 5)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_scrollbar_1() {
    let script = "
        
        // { screen.visible = false }
   
        Screen.Paint('Initial View')

        Mouse.Click(59, 9, left)

        Screen.Paint('View After 1 Click Down')

        Screen.Assert(0x7B432D113EA7EFF4)
        Cursor.Assert(1, 1)

        Mouse.Click(59, 1, left)

        Screen.Paint('View After 1 Click Up')

        Screen.Assert(0xA83691DB58C957EC)
        Cursor.Assert(1, 2)
    ";

    let text_print = "Laus Cargo et Rust\n tipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\nUt enim ad minim veniam, quis nostrud exercitation ullamco laboris.\nNisi ut aliquip ex ea commodo consequat. Duis aute irure dolor.\nIn reprehenderit in voluptate velit esse cillum dolore eu fugiat.\nNulla pariatur. Excepteur sint occaecat cupidatat non proident.\nSunt in culpa qui officia deserunt mollit anim id est laborum.\nPraesent malesuada eros ut felis efficitur, vitae tincidunt velit.\nCurabitur nec nisl a odio euismod fringilla non nec risus.\nMorbi sit amet nulla ac nisi faucibus tempus sit amet a justo.";
    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ScrollBars);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag Scrollbar", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_scrollbar_2() {
    let script = "
        
        // { screen.visible = false }
   
        Screen.Paint('Initial View')

        Mouse.Click(57, 10, left)
        Mouse.Click(57, 10, left)
        Mouse.Click(57, 10, left)

        Screen.Paint('View After 3 Clicks Right')

        Screen.Assert(0x41F9155618775A5B)
        Cursor.Assert(1, 1)

        Mouse.Click(1, 10, left)
        Mouse.Click(1, 10, left)

        Screen.Paint('View After 2 Clicks Left')

        Screen.Assert(0x97613F6F9E73A50)
        Cursor.Assert(3, 1)
    ";

    let text_print = "Laus Cargo et Rust\n tipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\nUt enim ad minim veniam, quis nostrud exercitation ullamco laboris.\nNisi ut aliquip ex ea commodo consequat. Duis aute irure dolor.\nIn reprehenderit in voluptate velit esse cillum dolore eu fugiat.\nNulla pariatur. Excepteur sint occaecat cupidatat non proident.\nSunt in culpa qui officia deserunt mollit anim id est laborum.\nPraesent malesuada eros ut felis efficitur, vitae tincidunt velit.\nCurabitur nec nisl a odio euismod fringilla non nec risus.\nMorbi sit amet nulla ac nisi faucibus tempus sit amet a justo.";
    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ScrollBars);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag Scrollbar", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_scrollbar_3() {
    let script = "
        
        // { screen.visible = false }
   
        Screen.Paint('Initial View')

        Keyboard.Press(Down)
        Keyboard.Press(Right, 70)

        Screen.Paint('View After Some Right Moves')

        Mouse.Click(57, 10, left)
        Mouse.Click(57, 10, left)
        Mouse.Click(57, 10, left)
        Mouse.Click(57, 10, left)

        Screen.Paint('View After 4 Click Rights')

        Screen.Assert(0xDB65790755BAFE5)
        Cursor.Assert(54, 2)

        Mouse.Click(1, 10, left)
        Mouse.Click(1, 10, left)

        Screen.Paint('View After 2 Clicks Left')

        Screen.Assert(0xE1C77CA3A506A0EA)
        Cursor.Assert(56, 2)
    ";

    let text_print = "Laus Cargo et Rust\n tipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\nUt enim ad minim veniam, quis nostrud exercitation ullamco laboris.\nNisi ut aliquip ex ea commodo consequat. Duis aute irure dolor.\nIn reprehenderit in voluptate velit esse cillum dolore eu fugiat.\nNulla pariatur. Excepteur sint occaecat cupidatat non proident.\nSunt in culpa qui officia deserunt mollit anim id est laborum.\nPraesent malesuada eros ut felis efficitur, vitae tincidunt velit.\nCurabitur nec nisl a odio euismod fringilla non nec risus.\nMorbi sit amet nulla ac nisi faucibus tempus sit amet a justo.";
    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ScrollBars);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag Scrollbar", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_drag_delete() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Drag(6,2,5,1)

        Screen.Paint('Mouse Drag')

        Keyboard.Press(Backspace)

        Screen.Paint('After Backspace')

        Screen.Assert(0xF670818DB593C749)
        Cursor.Assert(5, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_drag_4() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Press(6, 2, left)
        Mouse.Move(19, 5)

        Screen.Paint('Mouse Drag 1')

        Mouse.Move(4, 5)
        Mouse.Move(4, 2)

        Mouse.Release(4, 2, left)

        Screen.Paint('Mouse Drag')

        Keyboard.Press(Backspace)

        Screen.Paint('After Backspace')

        Screen.Assert(0xCDA423FD5EBA7168)
        Cursor.Assert(4, 2)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_copy_unicode() {
    let script = "
        
        { screen.visible = false }

        Keyboard.Press(Down, 1)
        Keyboard.Press(Right, 2)
        Keyboard.Press(Shift+Right, 8)

        Screen.Paint('Selection Unicode')
        Screen.Assert(0x4CFC4AF356572440)
        Cursor.Assert(11, 2)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('♡ love ♡')
    ";

    let text_print = "Unit Test Selection.\nI ♡ love ♡ Unicode";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 4", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_selection_7_mouse_backspace_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Left, 3)

        Mouse.Drag(13,1,17,1)
        Screen.Paint('Before Backspace')

        Keyboard.Press(Backspace)
        Screen.Paint('After Backspace')

        Screen.Assert(0xEE8927570D0DE206)
        Cursor.Assert(13, 1)
    ";

    let text_print = "Unit Test zzzzSelection 7 - Mouse";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Selection 7", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn show_line_number_increase() {
    let script = "
        // { screen.visible = false }

        Screen.Paint('Initial State')
        Screen.Assert(0x4E9A5E71C0DB16C1)
        Cursor.Assert(3, 1)

        Keyboard.Press(Right, 4)

        Screen.Paint('Cursor on space')
        Cursor.Assert(7, 1)

        Keyboard.Press(Enter)

        Screen.Paint('Cursor on space, new line')
        Screen.Assert(0xA96EF9168B8DFBB7)
        Cursor.Assert(4, 2)
    ";

    let text_print = "Unit Test\n\n\n\n\n\n\n\nShowLineNumber";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn show_line_number_decrease() {
    let script = "
        // { screen.visible = false }

        Screen.Paint('Initial State')
        Screen.Assert(0x601AF9C95E6A93B7)
        Cursor.Assert(4, 1)

        Keyboard.Press(Down, 1)

        Cursor.Assert(4, 2)

        Keyboard.Press(Backspace)

        Screen.Paint('Cursor at the end of the line')
        Screen.Assert(0x4E9A5E71C0DB16C1)
        Cursor.Assert(12, 1)
    ";

    let text_print = "Unit Test\n\n\n\n\n\n\n\n\nShowLineNumber";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test 1", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)

        Screen.Paint('After Move to end of Test')

        Screen.Assert(0x57840FC2539DCB6E)
        Cursor.Assert(10, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_left() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Keyboard.Press(Ctrl+Left, 1)

        Screen.Paint('After Move to beginning of Test')

        Screen.Assert(0x57840FC2539DCB6E)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_shift_right() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Shift+Right, 3)

        Screen.Paint('After Move to end of Test')

        Screen.Assert(0xC20834940D3C8385)
        Cursor.Assert(10, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Unit Test')
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_shift_right_shift_left() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Shift+Right, 3)
        Keyboard.Press(Ctrl+Shift+Left, 1)

        Screen.Paint('After Move to beginning of Test')

        Screen.Assert(0xA4F9F46A799AAF21)
        Cursor.Assert(6, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Unit ')
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_shift_left() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Keyboard.Press(Ctrl+Shift+Left, 1)

        Screen.Paint('After Move to beginning of Test')

        Screen.Assert(0x5567B86FCDC7C972)
        Cursor.Assert(6, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Test')
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn ctrl_shift_left_shift_right() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Screen.Paint('After Move to end of Test')
        Keyboard.Press(Ctrl+Shift+Left, 2)
        Screen.Paint('After Move to end of Unit')
        Keyboard.Press(Ctrl+Shift+Right, 1)

        Screen.Paint('After Move to beginning of Test')

        Screen.Assert(0x5567B86FCDC7C972)
        Cursor.Assert(6, 1)

        Keyboard.Press(Ctrl+C)
        Clipboard.Assert('Test')
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_delete() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Delete, 2)

        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_ctrl_delete_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Shift+Right, 1)
        Keyboard.Press(Ctrl+Delete, 2)

        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_ctrl_delete_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Shift+Right, 2)
        Keyboard.Press(Ctrl+Delete, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_backspace() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 2)
        Keyboard.Press(Ctrl+Backspace, 2)

        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_ctrl_backspace_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Shift+Right, 2)
        Screen.Paint('After Delete')

        Keyboard.Press(Ctrl+Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0xAB1C34EA8C6AA8F8)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Unit Test\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 2)
        Keyboard.Press(Ctrl+Shift+Right, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0x7CEB5463C45970B4)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Tȅst\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Keyboard.Press(Ctrl+Shift+Left, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0x7CEB5463C45970B4)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Tȅst\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_3() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 2)
        Keyboard.Press(Ctrl+Shift+Right, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0xD8BDA97726B8B7A7)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Ꭲȅst\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_4() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Keyboard.Press(Ctrl+Shift+Left, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0xD8BDA97726B8B7A7)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Ꭲȅst\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_5() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 2)
        Keyboard.Press(Ctrl+Shift+Right, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0x14830EC1D7487311)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Ꭲȅst𓀀\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_selection_unicode_6() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Ctrl+Right, 3)
        Keyboard.Press(Ctrl+Shift+Left, 1)

        Screen.Paint('Before Delete')
        Screen.Assert(0x14830EC1D7487311)

        Keyboard.Press(Backspace, 1)

        Screen.Paint('After Delete')

        Screen.Assert(0x2ECEFCF1AAE2C608)
        Cursor.Assert(6, 1)
    ";

    let text_print = "Unit Ꭲȅst𓀀\nMouse Drag\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn ctrl_right_last_word() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 15)

        Screen.Paint('Before Ctrl+Right')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(16, 1)

        Keyboard.Press(Ctrl+Right, 3)

        Screen.Paint('After Ctrl+Right')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(19, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn move_up_first_row() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 15)

        Screen.Paint('Before Up')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(16, 1)

        Keyboard.Press(Up)

        Screen.Paint('After Up')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn move_down_last_row() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 15)

        Screen.Paint('Before Down')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(16, 1)

        Keyboard.Press(Down)

        Screen.Paint('After Down')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(19, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn move_right_new_row_1() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 18)

        Screen.Paint('Before Right')
        Screen.Assert(0x167D2194D362A3F4)
        Cursor.Assert(18, 1)

        Keyboard.Press(Right, 2)

        Screen.Paint('After Right')
        Screen.Assert(0xC9B3FE9E35DFC75A)
        Cursor.Assert(1, 2)
    ";

    let text_print = "Laus Cargo et Rust,\nLingua fortis, codi fust,\nMem'riam sacram curat bene,\nNulla bug nec error plene.\n\nFerrum solidum, verbum clarum,\nNulla segfault, nil amarum,\nTypi fortes, vita laeta,\nNulla poena, nulla peta.\n\nConcurrentia sine metu,\nOwnership est sacrum fretu,\nIterum atque iterum scriptum,\nCompile-time servat victum.\n\nSic ad astra, sic ad gloriam,\nRust regnat in memoriam! 🚀🦀";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(20, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn move_right_new_row_2() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Down, 8)
        Keyboard.Press(Right, 18)

        Screen.Paint('Before Right')
        Screen.Assert(0x167D2194D362A3F4)
        Cursor.Assert(18, 9)

        Keyboard.Press(Right, 7)

        Screen.Paint('After Right')
        Screen.Assert(0x6C1FC2EDFEA2CCAA)
        Cursor.Assert(1, 9)
    ";

    let text_print = "Laus Cargo et Rust,\nLingua fortis, codi fust,\nMem'riam sacram curat bene,\nNulla bug nec error plene.\n\nFerrum solidum, verbum clarum,\nNulla segfault, nil amarum,\nTypi fortes, vita laeta,\nNulla poena, nulla peta.\nConcurrentia sine metu,\nOwnership est sacrum fretu,\nIterum atque iterum scriptum,\nCompile-time servat victum.\n\nSic ad astra, sic ad gloriam,\nRust regnat in memoriam! 🚀🦀";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(20, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn enter_text_longer_line() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Down)

        Keyboard.Press(Enter)

        Keyboard.TypeText('Lingua fortis, codi fust,')

        Keyboard.Press(Enter)

        Keyboard.TypeText('Memriam sacram curat bene,')

        Keyboard.Press(Enter)

        Keyboard.TypeText('Nulla bug nec error plene.')

        Screen.Paint('After Write')
        Screen.Assert(0xA21DBA7AFD486D8A)
        Cursor.Assert(27, 4)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn delete_last_char() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Down)

        Keyboard.Press(Delete, 10)

        Screen.Paint('After Delete')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(19, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn backspace_first_char() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Backspace, 10)

        Screen.Paint('After Delete')
        Screen.Assert(0x5E5CD4BA23ACAD98)
        Cursor.Assert(1, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Unit Test Mouse Drag", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}


#[test]
fn out_ouf_bounds_mouse_click() {
    let script = "
        
        // { screen.visible = false }

        Mouse.Click(5, 5, left)

        Screen.Paint('After Click')
        Screen.Assert(0xAFD43010ED21E34F)
        Cursor.Assert(19, 1)
    ";

    let text_print = "Laus Cargo et Rust";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Issue #80 Mouse Click", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_empty_file() {
    let script = "
        
        // { screen.visible = false }

        Keyboard.Press(Right, 5)
        Keyboard.Press(Left, 5)

        Screen.Paint('After movement')

        Screen.Assert(0x8E9825D0A94B134)
        Cursor.Assert(1, 1)
    ";

    let text_print = "";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Empty file", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_paste_ascii_art() {
    let script = "
        
        // { screen.visible = false }

        Clipboard.SetText('  █████╗ ██████╗ ██████╗\\n██╔══██╗██╔══██╗██╔════╝\\n███████║██████╔╝██║\\n██╔══██║██╔══██╗██║\\n██║  ██║██████╔╝╚██████╗\\n╚═╝  ╚═╝╚═════╝  ╚═════╝')
        Keyboard.Press(Ctrl+V)

        Screen.Paint('After Paste')

        Screen.Assert(0xDBB8C89D945A64C8)
        Cursor.Assert(25, 6)
    ";

    let text_print = "";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Empty file", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_paste_ascii_art_crlf() {
    let script = "
        
        // { screen.visible = false }

        Clipboard.SetText('  █████╗ ██████╗ ██████╗\r\\n██╔══██╗██╔══██╗██╔════╝\r\\n███████║██████╔╝██║\r\\n██╔══██║██╔══██╗██║\r\\n██║  ██║██████╔╝╚██████╗\r\\n╚═╝  ╚═╝╚═════╝  ╚═════╝')
        Keyboard.Press(Ctrl+V)

        Screen.Paint('After Paste')

        Screen.Assert(0xDBB8C89D945A64C8)
        Cursor.Assert(25, 6)
    ";

    let text_print = "";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Empty file", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn test_paste_ascii_art_crlf_ctrl_back() {
    let script = "
        
        // { screen.visible = false }

        Clipboard.SetText('  █████╗ ██████╗ ██████╗\r\\n██╔══██╗██╔══██╗██╔════╝\r\\n███████║██████╔╝██║\r\\n██╔══██║██╔══██╗██║\r\\n██║  ██║██████╔╝╚██████╗\r\\n╚═╝  ╚═╝╚═════╝  ╚═════╝')
        Keyboard.Press(Ctrl+V)

        Keyboard.Press(Ctrl+Backspace, 1)

        Screen.Paint('After Delete, empty file')

        Keyboard.Press(Right, 5)

        Screen.Assert(0x8E9825D0A94B134)
        Cursor.Assert(1, 1)
    ";

    let text_print = "";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::None);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Empty file", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn scroll_with_scrollbars_and_linenumbers() {
    let script = "
        // { screen.visible = false }

        Screen.Paint('Before moving')
        Screen.Assert(0x90B478864909CDF8)

        Keyboard.Press(Right, 57)

        Screen.Paint('After moving')
        Screen.Assert(0x3BD6EA5E0E57E262)
        Cursor.Assert(58, 1)
    ";

    let text_print = "Issue #85 TextArea with LineNumber and ScrollBars enabled, causes lines to be shorter\nPlease fix";    
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber | textarea::Flags::ScrollBars);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Issue #85 TextArea", layout!("d:f"), window::Flags::None);

        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn pub_fn_set_text() {

        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x5DC89E2D2B797708)
    ";

    let text_print = "Old text, new line\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";    
    let mut textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ShowLineNumber | textarea::Flags::ScrollBars);
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut window = Window::new("TextArea public function test", layout!("d:f"), window::Flags::None);

        textarea.set_text("New text, new line\nLorem Ipsum\nLaudate Solem\nLaus Cargo et Rust");

        window.add(textarea);
        window
    }).run().unwrap();
}

#[test]
fn pub_fn_insert_text() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xA550C252F17F191B)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Screen.Assert(0x4526D8FF8DB231D2)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Old text, new line\n";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            let text_insert = "Lorem Ipsum\nLaudate Solem\nLaus Cargo et Rust";

            // Insert text at position 18
            // This will insert text at the end of the first line
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {

                assert!(!textarea.is_read_only(), "TextArea should not be read-only");

                textarea.insert_text(TextPosition::with_offset(19), text_insert);
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn pub_fn_move_set_cursor_position() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xFC9B1C739735A9E6)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Cursor.Assert(20, 1)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Text used to test the set_cursor_position function";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {
                textarea.set_cursor_position(TextPosition::with_offset(19));

                let cursor_pos = textarea.cursor_position();
                assert_eq!(cursor_pos.offset().unwrap(), 19, "Cursor position offset should be 19");
                assert_eq!(cursor_pos.line().unwrap(), 0, "Cursor position line should be 0");
                assert_eq!(cursor_pos.collumn().unwrap(), 19, "Cursor position collumn should be 19");
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn pub_fn_move_set_cursor_position_2() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xFC9B1C739735A9E6)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Cursor.Assert(20, 1)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Text used to test the set_cursor_position function";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {
                textarea.set_cursor_position(TextPosition::with_line_column(0, 19));

                let cursor_pos = textarea.cursor_position();
                assert_eq!(cursor_pos.offset().unwrap(), 19, "Cursor position offset should be 19");
                assert_eq!(cursor_pos.line().unwrap(), 0, "Cursor position line should be 0");
                assert_eq!(cursor_pos.collumn().unwrap(), 19, "Cursor position collumn should be 19");
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn pub_fn_remove_text() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xF4EC8573C7C30737)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Cursor.Assert(23, 1)
        Screen.Assert(0xE9B4911842E8EC73)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Text used to test the remove_text function";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {
                textarea.remove_text(TextPosition::with_offset(22), 11);
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn pub_fn_select_text() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x9D189F8C9F4DBDE9)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Cursor.Assert(34, 1)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Text used to test the select_text function";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {
                textarea.select_text(TextPosition::with_offset(22), 11);

                let string_selection = textarea.selection();
                assert!(string_selection.is_some(), "Selection should not be None");
                let selected_text = string_selection.unwrap();
                assert_eq!(selected_text, "select_text", "Selected text should be 'select_text'");
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn pub_fn_delete_selection() {
        let script = "
        // { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x6A2E29CB3FD2E685)

        Mouse.Click(50, 8, right)
        Screen.Paint('After Click')
        Cursor.Assert(23, 1)
        Screen.Assert(0xE9B4911842E8EC73)
    ";

    #[Window(events=ButtonEvents, internal=true)]
    struct MyWin {
        control: Handle<TextArea>,
        button: Handle<Button>,
    }
        impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("TextArea public function test", layout!("d:f"), window::Flags::None),
                control: Handle::None,
                button: Handle::None
            };
            let text_initial = "Text used to test the delete_selection function";    
            me.control = me.add(TextArea::new(text_initial, layout!("d:f"), textarea::Flags::None));
            me.button = me.add(Button::with_type("Test", layout!("x:45,y:7,w:10"), button::Type::Normal));

            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _button_handle: Handle<Button>) -> EventProcessStatus {
            
            let control_handle = self.control;
            if let Some(textarea) = self.control_mut(control_handle) {
                textarea.select_text(TextPosition::with_offset(22), 16);
                textarea.delete_selection();

                assert!(!textarea.has_selection(), "Textarea should not have a selection after deletion");
                assert!(textarea.selection().is_none(), "Selection should be None after deletion");
            }
            EventProcessStatus::Ignored
        }
    }
    
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn display_text_with_tabs_script_no_panic() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial: line1 tab line2 tab - X and Y aligned')
        Screen.Assert(0xCDEAC84662E26DB7)
        Keyboard.Press(Right, 8)
        Screen.Paint('After 8 Right')
        Cursor.Assert(13, 1)
        Screen.Assert(0xCDEAC84662E26DB7)
    ";

    let textarea = TextArea::new("line1\tX\nline2\tY", layout!("d:f"), textarea::Flags::None);
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Tabs display", layout!("a:c,w:52,h:10"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn display_text_with_tabs_stored_as_spaces() {
    let textarea = TextArea::new("L1\tA\nL2\t\tB\nL3\t\t\tC", layout!("d:f"), textarea::Flags::None);
    let t = textarea.text();
    assert!(!t.contains('\t'), "TextArea should store no tab characters");
    assert!(t.contains("L1  A"), "first line: tab to column 4 (2 spaces)");
    assert!(t.contains("L2      B"), "second line: two tabs to column 8");
    assert!(t.contains("L3          C"), "third line: three tabs to column 12");
    assert!(t.ends_with('\n'), "stored text should end with newline");
}

#[test]
fn display_text_with_tabs_multiple_lines_line_count() {
    let textarea = TextArea::new("a\tb\nc\td\te\n\tf", layout!("d:f"), textarea::Flags::None);
    let t = textarea.text();
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), 3, "expected 3 lines");
    assert_eq!(lines[0], "a   b", "tab to column 4");
    assert_eq!(lines[1], "c   d   e", "tabs to 4 and 8");
    assert_eq!(lines[2], "    f", "tab at line start = 4 spaces");
}

// --- Unit tests for crash fixes (see CRASH_ANALYSIS.md in textarea.rs directory) ---

/// set_text("") must not panic (parse_text_in_lines else branch with line_count > 0).
#[test]
fn crash_fix_set_text_empty() {
    let mut textarea = TextArea::new("initial", layout!("d:f"), textarea::Flags::None);
    textarea.set_text("");
    let t = textarea.text();
    assert!(t.ends_with('\n'), "empty set_text should still end with newline");
}

/// set_cursor_position with line far out of bounds must not panic (get_absolute_position_xy clamps line).
#[test]
fn crash_fix_set_cursor_position_line_out_of_bounds() {
    let mut textarea = TextArea::new("a\nb\nc\n", layout!("d:f"), textarea::Flags::None);
    let ok = textarea.set_cursor_position(TextPosition::with_line_column(100, 0));
    assert!(ok, "set_cursor_position should succeed (clamped)");
    let _pos = textarea.cursor_position();
    assert!(!textarea.text().is_empty(), "state remains consistent");
}

/// set_cursor_position with line 0 and column out of bounds must not panic.
#[test]
fn crash_fix_set_cursor_position_column_out_of_bounds() {
    let mut textarea = TextArea::new("ab\n", layout!("d:f"), textarea::Flags::None);
    let ok = textarea.set_cursor_position(TextPosition::with_line_column(0, 999));
    assert!(ok, "set_cursor_position should succeed (clamped)");
}

/// remove_text that ends exactly at the end of a line must not panic and must leave consistent state.
#[test]
fn crash_fix_remove_text_selection_at_line_end() {
    let mut textarea = TextArea::new("abc\ndef\n", layout!("d:f"), textarea::Flags::None);
    textarea.remove_text(TextPosition::with_offset(0), 3);
    let t = textarea.text();
    assert_eq!(t, "\ndef\n", "first line content removed, newline and rest unchanged");
}

/// remove_text with selection ending at a line boundary (last line) must not panic and leave consistent state.
#[test]
fn crash_fix_remove_text_selection_at_last_line_end() {
    let mut textarea = TextArea::new("ab\ncd\n", layout!("d:f"), textarea::Flags::None);
    let len_before = textarea.text().len();
    textarea.remove_text(TextPosition::with_offset(3), 2);
    let t = textarea.text();
    assert!(t.ends_with('\n'), "text still ends with newline");
    assert_eq!(t.len(), len_before - 2, "exactly 2 bytes removed");
}

/// Mouse events on a very small (or zero-width) textarea must not panic (save_mouse_data saturating_sub).
#[test]
fn crash_fix_mouse_on_minimal_size_textarea() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x5058F7764C72DA17)
        Mouse.Click(0, 0, left)
        Screen.Paint('After Click - the same hash')
        Screen.Assert(0x5058F7764C72DA17)
    ";
    let textarea = TextArea::new("x\n", layout!("x:0,y:0,w:1,h:1"), textarea::Flags::None);
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Minimal", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_click_outside_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x1A541DA4FA3CA577)
        Mouse.Click(10, 5, left)
        Screen.Paint('Cursor at the end of the text')
        Screen.Assert(0x1F061AF79FD979F6)
        Cursor.Assert(16, 4)
    ";

    let mut ta = TextArea::new("", layout!("l:1,t:1,r:1,b:3"), textarea::Flags::ShowLineNumber);
    ta.set_text(r#"
    $a = ((1,(((2))),3))
            "#);    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Test", layout!("d:f"), window::Flags::None);
        w.add(ta);
        w.add(button!("Test,l:1,b:0,w:10"));
        w
    }).run().unwrap();

}

/// Deleting a selection that starts after multi-byte UTF-8 must place the cursor
/// on a character column, not a byte offset (remove_text_selection).
/// Without the fix, "éé" is 4 bytes so the cursor would land at column 4 instead of 2.
#[test]
fn delete_selection_after_multibyte_cursor_column() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right, 2)
        Keyboard.Press(Shift+Right, 5)
        Keyboard.Press(Backspace)
        Screen.Paint('After deleting hello')
        Cursor.Assert(3, 1)
        Screen.Assert(0x6E10362D92DE705B)
    ";

    let textarea = TextArea::new("ééhello", layout!("d:f"), textarea::Flags::None);
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("UTF-8 column", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

/// Same mix-up with CJK (3-byte) characters, deleted via Delete.
#[test]
fn delete_selection_after_cjk_cursor_column() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right, 2)
        Keyboard.Press(Shift+Right, 2)
        Keyboard.Press(Delete)
        Screen.Paint('After deleting xx')
        Cursor.Assert(3, 1)
        Screen.Assert(0x147C2B824033A0FF)
    ";

    let textarea = TextArea::new("你你xx", layout!("d:f"), textarea::Flags::None);
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("CJK column", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

/// Horizontal scroll past the window must skip by character columns, not byte offsets.
/// Each '你' is 3 UTF-8 bytes; treating row_offset as a byte index paints the wrong slice.
#[test]
fn paint_horizontal_scroll_multibyte_uses_char_columns() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right, 20)
        Screen.Paint('Scrolled past window over CJK')
        Cursor.Assert(18, 1)
        Screen.Assert(0x9D9531C91F91044)
    ";

    let text_print = "你".repeat(40);
    let textarea = TextArea::new(&text_print, layout!("d:f"), textarea::Flags::None);
    App::new().size(Size::new(20, 8)).debug_script(script).window(|| {
        let mut w = Window::new("CJK scroll", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn mouse_wheel_scrolls_text() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Right, 6)
        // the first line is already visible
        Mouse.Scroll(5, 3, up, 1)
        Screen.Paint('Cursor at the end of Line 1')
        Screen.Assert(0xFCECC41FB9B48B8D)
        Cursor.Assert(7, 1)

        // Line 1 leaves the view and the next line is shorter
        Mouse.Scroll(5, 3, down, 1)
        Screen.Paint('Cursor at the end of B')
        Screen.Assert(0x3B4D85D47C6EF169)
        Cursor.Assert(2, 1)

        // the text is inserted where the cursor is
        Keyboard.Press(X)
        Screen.Paint('B is now Bx')
        Screen.Assert(0xC676F3EC92CAB4C1)
        Cursor.Assert(3, 1)

        // the cursor stays on the same character while it is visible
        Keyboard.Press(Down, 2)
        Cursor.Assert(3, 3)
        Mouse.Scroll(5, 3, down, 1)
        Screen.Paint('Line 3 is the first visible line')
        Screen.Assert(0xA2EA3316B8CCC4A8)
        Cursor.Assert(3, 2)

        // left and right are ignored
        Mouse.Scroll(5, 3, left, 1)
        Mouse.Scroll(5, 3, right, 1)
        Screen.Paint('Nothing changed')
        Screen.Assert(0xA2EA3316B8CCC4A8)
        Cursor.Assert(3, 2)

        // stops when the last line is visible
        Mouse.Scroll(5, 3, down, 1)
        Mouse.Scroll(5, 3, down, 1)
        Mouse.Scroll(5, 3, down, 1)
        Screen.Paint('Line 11 is the last visible line')
        Screen.Assert(0xC2CC862D954F9CE3)
        Cursor.Assert(3, 1)

        // Line 11 leaves the view
        Keyboard.Press(Down, 7)
        Cursor.Assert(3, 8)
        Mouse.Scroll(5, 3, up, 1)
        Screen.Paint('Line 10 is the last visible line')
        Screen.Assert(0xA2EA3316B8CCC4A8)
        Cursor.Assert(3, 8)
    ";

    let text_print = "Line 1\nB\nLine 3\nLine 4\nLine 5\nLine 6\nLine 7\nLine 8\nLine 9\nLine 10\nLine 11";
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ScrollBars);
    App::new().size(Size::new(30, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Wheel", layout!("d:f"), window::Flags::Sizeable);
        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn mouse_wheel_keeps_selection_in_readonly_text() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Shift+Right, 4)
        Screen.Paint('Line is selected')
        Screen.Assert(0x6C2805A15B38F3D7)
        Mouse.Scroll(5, 3, down, 1)
        Screen.Paint('Selected text is not visible')
        Screen.Assert(0x9B0CF92A3E46CB5F)
        Mouse.Scroll(5, 3, up, 1)
        Screen.Paint('Line is still selected')
        Screen.Assert(0x6C2805A15B38F3D7)
    ";

    let text_print = "Line 1\nLine 2\nLine 3\nLine 4\nLine 5\nLine 6\nLine 7\nLine 8\nLine 9";
    let textarea = TextArea::new(text_print, layout!("d:f"), textarea::Flags::ReadOnly | textarea::Flags::ShowLineNumber);
    App::new().size(Size::new(30, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Wheel", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}

#[test]
fn mouse_wheel_does_nothing_if_text_fits() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')
        Screen.Assert(0xE29EA74CD51BC8DC)
        Mouse.Scroll(5, 3, down, 1)
        Mouse.Scroll(5, 3, up, 1)
        Screen.Paint('Nothing changed')
        Screen.Assert(0xE29EA74CD51BC8DC)
        Cursor.Assert(1, 1)
    ";

    let textarea = TextArea::new("Line 1\nLine 2", layout!("d:f"), textarea::Flags::None);
    App::new().size(Size::new(30, 10)).debug_script(script).window(|| {
        let mut w = Window::new("Wheel", layout!("d:f"), window::Flags::None);
        w.add(textarea);
        w
    }).run().unwrap();
}
