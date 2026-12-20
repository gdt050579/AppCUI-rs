use crate::backend::debug::clipboard_commands::ClipboardAssertCommand;
use crate::backend::debug::clipboard_commands::ClipboardClearCommand;
use crate::backend::debug::clipboard_commands::ClipboardSetTextCommand;
use crate::backend::debug::cursor_commands::CursorAssertCommand;
use crate::backend::debug::screen_commands::ScreenAssertCommand;
use crate::backend::debug::screen_commands::ScreenPaintCommand;
use crate::backend::debug::screen_commands::ScreenRepaintCommand;
use crate::backend::debug::keyboard_commands::KeyboardSetModifiersCommand;
use crate::backend::debug::keyboard_commands::KeyboardPressCommand;
use crate::backend::debug::keyboard_commands::KeyboardTypeTextCommand;
use crate::backend::debug::mouse_commands::MouseClickCommand;
use crate::backend::debug::mouse_commands::MouseDoubleClickCommand;
use crate::backend::debug::mouse_commands::MouseDragCommand;
use crate::backend::debug::mouse_commands::MousePressCommand;
use crate::backend::debug::mouse_commands::MouseMoveCommand;
use crate::backend::debug::mouse_commands::MouseReleaseCommand;
use crate::backend::debug::mouse_commands::MouseScrollCommand;

use super::command_parser::CommandParser;
use super::{AssertPolicy, ScreenOutputFormat, Settings};
use super::terminal_commands::TerminalResizeCommand;

#[test]
fn check_command_parser_simple() {
    let cp = CommandParser::new("run(1,2)").unwrap();
    assert_eq!(cp.get_command(), "run");
    assert_eq!(cp.get_params_count(), 2);
    assert_eq!(cp.get_param(0), Some("1"));
    assert_eq!(cp.get_param(1), Some("2"));
}
#[test]
fn check_command_parser_spaced() {
    let cp = CommandParser::new("  run     (    1  ,   left  ,   -200   )    ").unwrap();
    assert_eq!(cp.get_command(), "run");
    assert_eq!(cp.get_params_count(), 3);
    assert_eq!(cp.get_param(0), Some("1"));
    assert_eq!(cp.get_param(1), Some("left"));
    assert_eq!(cp.get_param(2), Some("-200"));
}
#[test]
fn check_command_parser_string() {
    let cp =
        CommandParser::new("  run     (    'some string '  ,   left  ,   -200   )    ").unwrap();
    assert_eq!(cp.get_command(), "run");
    assert_eq!(cp.get_params_count(), 3);
    assert_eq!(cp.get_param(0), Some("some string "));
    assert_eq!(cp.get_param(1), Some("left"));
    assert_eq!(cp.get_param(2), Some("-200"));
}

#[test]
fn check_command_parser_string_with_unescape() {
    let cp = CommandParser::new("test('123\\n123','123\\t123')").unwrap();
    assert_eq!(cp.get_command(), "test");
    assert_eq!(cp.get_params_count(), 2);
    assert_eq!(cp.get_string(0), Some(String::from("123\n123")));
    assert_eq!(cp.get_string(1), Some(String::from("123\t123")));
}

#[test]
fn test_command_only() {
    let command = "help";
    let parser = CommandParser::new(command).unwrap();
    assert_eq!(parser.get_command(), "help");
    assert_eq!(parser.get_params_count(), 0);
    assert_eq!(parser.get_param(0), None);
    assert_eq!(parser.get_param(1), None);
    assert_eq!(parser.get_param(2), None);
}

#[test]
fn test_single_param() {
    let command = "set(value)";
    let parser = CommandParser::new(command).unwrap();
    assert_eq!(parser.get_command(), "set");
    assert_eq!(parser.get_params_count(), 1);
    assert_eq!(parser.get_param(0), Some("value"));
    assert_eq!(parser.get_param(1), None);
    assert_eq!(parser.get_param(2), None);
}

#[test]
fn test_multiple_params() {
    let command = "create(user,\"John ,Smith\",30)";
    let parser = CommandParser::new(command).unwrap();
    assert_eq!(parser.get_command(), "create");
    assert_eq!(parser.get_params_count(), 3);
    assert_eq!(parser.get_param(0), Some("user"));
    assert_eq!(parser.get_param(1), Some("John ,Smith"));
    assert_eq!(parser.get_param(2), Some("30"));
}

#[test]
fn test_too_many_params() {
    let command = "update(id,name,age,location,size)";
    let parser = CommandParser::new(command);
    assert!(parser.is_err());
    assert_eq!(
        parser.unwrap_err().get_error(),
        "Too many parameters (max allowed is 4)"
    );
}

#[test]
fn test_missing_command() {
    let command = "";
    let parser = CommandParser::new(command);
    assert!(parser.is_err());
    assert_eq!(parser.unwrap_err().get_error(), "Expecting a valid command (not an empty line)");
}

#[test]
fn test_missing_param() {
    let command = "create(user)";
    let parser = CommandParser::new(command).unwrap();
    assert_eq!(parser.get_command(), "create");
    assert_eq!(parser.get_params_count(), 1);
    assert_eq!(parser.get_param(0), Some("user"));
    assert_eq!(parser.get_param(1), None);
    assert_eq!(parser.get_param(2), None);
}

#[test]
fn test_invalid_syntax() {
    let command = "update(, id)";
    let parser = CommandParser::new(command);
    assert!(parser.is_err());
    assert_eq!(
        parser.unwrap_err().get_error(),
        "Expecting a word but found ',' separator !"
    );
}

#[test]
fn test_invalid_character() {
    let command = "create( #user)";
    let parser = CommandParser::new(command);
    assert!(parser.is_err());
    assert_eq!(parser.unwrap_err().get_error(), "Invalid character (expecting a word)");
}

#[test]
fn test_invalid_string() {
    let command = "create (user, \"John Smith)";
    let parser = CommandParser::new(command);
    assert!(parser.is_err());
    assert_eq!(
        parser.unwrap_err().get_error(),
        "Invalid string (no ending '\"' character found)"
    );
}


#[test]
fn check_command_parser_bool_params() {
    let cp = CommandParser::new("  validate(1,true,false)").unwrap();
    assert_eq!(cp.get_command(), "validate");
    assert_eq!(cp.get_params_count(), 3);
    assert_eq!(cp.get_bool(0), None);
    assert_eq!(cp.get_bool(1), Some(true));
    assert_eq!(cp.get_bool(2), Some(false));
}

#[test]
fn check_command_parser_i32_params() {
    let cp = CommandParser::new("  validate(123,-1276,false)").unwrap();
    assert_eq!(cp.get_command(), "validate");
    assert_eq!(cp.get_params_count(), 3);
    assert_eq!(cp.get_i32(0), Some(123));
    assert_eq!(cp.get_i32(1), Some(-1276));
    assert_eq!(cp.get_i32(2), None);
}

#[test]
fn check_resize_errors() {
    // invalid number of parameters
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(1)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(1,2,3)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize()").unwrap()).is_err());
    // invalid numeric values
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(w,10)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(10,h)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(w,h)").unwrap()).is_err());
    //  invalid ranges
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(3,10)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(4,10)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(10001,10)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(10,3)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(10,4)").unwrap()).is_err());
    assert!(TerminalResizeCommand::new(&CommandParser::new("Terminal.Resize(10,10001)").unwrap()).is_err());
}

#[test]
fn check_mouse_wheel_errors() {
    // invalid number of parameters
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(1)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(1,2)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(1,2,3)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(x,0,left,1)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(0,y,up,1)").unwrap()).is_err());
    // invalid direction
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(0,0,blablbbla,1)").unwrap()).is_err());
    //  invalid time value
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(0,0,down,blablabla)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(-10,-10,right,-5)").unwrap()).is_err());
    assert!(MouseScrollCommand::new(&CommandParser::new("Mouse.Scroll(10,10,left,0)").unwrap()).is_err());
}

#[test]
fn check_mouse_release_errors() {
    // invalid number of parameters
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release    (1)").unwrap()).is_err());
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(1,2)").unwrap()).is_err());
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(1,2,3,4)").unwrap()).is_err());
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(x,0,left)").unwrap()).is_err());
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(0,y,right)").unwrap()).is_err());
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(x,y,center)").unwrap()).is_err());
    // invalid button
    assert!(MouseReleaseCommand::new(&CommandParser::new("Mouse.Release(0,0,blablbbla)").unwrap()).is_err());
}

#[test]
fn check_mouse_move_errors() {
    // invalid number of parameters
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move(1)").unwrap()).is_err());
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move(1,2,3)").unwrap()).is_err());
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move(1,2,3,4)").unwrap()).is_err());
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move(x,0)").unwrap()).is_err());
    assert!(MouseMoveCommand::new(&CommandParser::new("Mouse.Move(0,y)").unwrap()).is_err());
}


#[test]
fn check_mouse_hold_errors() {
    // invalid number of parameters
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(1)").unwrap()).is_err());
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(1,2)").unwrap()).is_err());
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(1,2,3,4)").unwrap()).is_err());
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press()").unwrap()).is_err());
    // invalid numeric values
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(x,0,left)").unwrap()).is_err());
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(0,y,right)").unwrap()).is_err());
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(x,y,center)").unwrap()).is_err());
    // invalid button
    assert!(MousePressCommand::new(&CommandParser::new("Mouse.Press(0,0,blablbbla)").unwrap()).is_err());
}

#[test]
fn check_mouse_doubleclicked_errors() {
    // invalid number of parameters
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(1)").unwrap()).is_err());
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(1,2)").unwrap()).is_err());
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(1,2,3,4)").unwrap()).is_err());
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(x,0,left)").unwrap()).is_err());
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(0,y,right)").unwrap()).is_err());
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(x,y,center)").unwrap()).is_err());
    // invalid button
    assert!(MouseDoubleClickCommand::new(&CommandParser::new("Mouse.DoubleClick(0,0,blablbbla)").unwrap()).is_err());
}

#[test]
fn check_mouse_click_errors() {
    // invalid number of parameters
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(1)").unwrap()).is_err());
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(1,2)").unwrap()).is_err());
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(1,2,3,4)").unwrap()).is_err());
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(x,0,left)").unwrap()).is_err());
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(0,y,right)").unwrap()).is_err());
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(x,y,center)").unwrap()).is_err());
    // invalid button
    assert!(MouseClickCommand::new(&CommandParser::new("Mouse.Clck(0,0,blablbbla)").unwrap()).is_err());
}

#[test]
fn check_mouse_drag_errors() {
    // invalid number of parameters
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(1)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(1,2)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(1,2,3)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag()").unwrap()).is_err());
    // invalid numeric values
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(x1,0,0,0)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(0,y1,0,0)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(0,0,x2,0)").unwrap()).is_err());
    assert!(MouseDragCommand::new(&CommandParser::new("Mouse.Drag(0,0,0,y2)").unwrap()).is_err());
}

#[test]
fn check_key_type_text_errors() {
    // invalid number of parameters
    assert!(KeyboardTypeTextCommand::new(&CommandParser::new("Keyboard.TypeText(1,2,3,4)").unwrap()).is_err());
    assert!(KeyboardTypeTextCommand::new(&CommandParser::new("Keyboard.TypeText(1,2)").unwrap()).is_err());
    assert!(KeyboardTypeTextCommand::new(&CommandParser::new("Keyboard.TypeText(1,2,3)").unwrap()).is_err());
    assert!(KeyboardTypeTextCommand::new(&CommandParser::new("Keyboard.TypeText()").unwrap()).is_err());
}

#[test]
fn check_key_pressed_errors() {
    // invalid number of parameters
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press(1,2,3,4)").unwrap()).is_err());
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press(1,2,3)").unwrap()).is_err());
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press()").unwrap()).is_err());
    // ivalid key
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press(blablabla)").unwrap()).is_err());
    // invalid number of times
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press(Enter,blablabla)").unwrap()).is_err());
    assert!(KeyboardPressCommand::new(&CommandParser::new("Keyboard.Press(Enter,0)").unwrap()).is_err());
}

#[test]
fn check_key_modifier_errors() {
    // invalid number of parameters
    assert!(KeyboardSetModifiersCommand::new(&CommandParser::new("Keyboard.SetModifiers(1,2,3,4)").unwrap()).is_err());
    assert!(KeyboardSetModifiersCommand::new(&CommandParser::new("Keyboard.SetModifiers(1,2,3)").unwrap()).is_err());
    assert!(KeyboardSetModifiersCommand::new(&CommandParser::new("Keyboard.SetModifiers(1,2)").unwrap()).is_err());
    assert!(KeyboardSetModifiersCommand::new(&CommandParser::new("Keyboard.SetModifiers()").unwrap()).is_err());
    // ivalid modifiers
    assert!(KeyboardSetModifiersCommand::new(&CommandParser::new("Keyboard.SetModifiers(blablabla)").unwrap()).is_err());
}

#[test]
fn check_clipboard_settext_errors() {
    // invalid number of parameters
    assert!(ClipboardSetTextCommand::new(&CommandParser::new("Clipboard.SetText(1,2,3,4)").unwrap()).is_err());
    assert!(ClipboardSetTextCommand::new(&CommandParser::new("Clipboard.SetText(1,2,3)").unwrap()).is_err());
    assert!(ClipboardSetTextCommand::new(&CommandParser::new("Clipboard.SetText(1,2)").unwrap()).is_err());
    assert!(ClipboardSetTextCommand::new(&CommandParser::new("Clipboard.SetText()").unwrap()).is_err());
}

#[test]
fn check_clipboard_clear_errors() {
    // invalid number of parameters
    assert!(ClipboardClearCommand::new(&CommandParser::new("Clipboard.Clear(1,2,3,4)").unwrap()).is_err());
    assert!(ClipboardClearCommand::new(&CommandParser::new("Clipboard.Clear(1,2,3)").unwrap()).is_err());
    assert!(ClipboardClearCommand::new(&CommandParser::new("Clipboard.Clear(1,2)").unwrap()).is_err());
    assert!(ClipboardClearCommand::new(&CommandParser::new("Clipboard.Clear(1)").unwrap()).is_err());
    assert!(ClipboardClearCommand::new(&CommandParser::new("Clipboard.Clear()").unwrap()).is_ok());
}

#[test]
fn check_clipboard_assert_errors() {
    // invalid number of parameters
    assert!(ClipboardAssertCommand::new(&CommandParser::new("Clipboard.Assert(1,2,3,4)").unwrap()).is_err());
    assert!(ClipboardAssertCommand::new(&CommandParser::new("Clipboard.Assert(1,2,3)").unwrap()).is_err());
    assert!(ClipboardAssertCommand::new(&CommandParser::new("Clipboard.Assert(1,2)").unwrap()).is_err());
    assert!(ClipboardAssertCommand::new(&CommandParser::new("Clipboard.Assert()").unwrap()).is_err());
}

#[test]
fn check_screen_assert_errors() {
    // invalid number of parameters
    assert!(ScreenAssertCommand::new(&CommandParser::new("Screen.Assert(1,2,3,4)").unwrap()).is_err());
    assert!(ScreenAssertCommand::new(&CommandParser::new("Screen.Assert(1,2,3)").unwrap()).is_err());
    assert!(ScreenAssertCommand::new(&CommandParser::new("Screen.Assert(1,2)").unwrap()).is_err());
    assert!(ScreenAssertCommand::new(&CommandParser::new("Screen.Assert()").unwrap()).is_err());
    // ivalid hash value
    assert!(ScreenAssertCommand::new(&CommandParser::new("Screen.Assert(blablabla)").unwrap()).is_err());
}

#[test]
fn check_cursor_assert_errors() {
    // invalid number of parameters
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert(1,2,3,4)").unwrap()).is_err());
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert(1,2,3)").unwrap()).is_err());
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert()").unwrap()).is_err());
    // invalid one-parameter value (should be hidden or false)
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert(blablabla)").unwrap()).is_err());
    // invalid position values (integers)
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert(x,0)").unwrap()).is_err());
    assert!(CursorAssertCommand::new(&CommandParser::new("Cursor.Assert(0,y)").unwrap()).is_err());
}

#[test]
fn check_command_parser_bool_params_case_insensitive() {
    let cp = CommandParser::new("validate(TRUE,False,tRuE,FALSE)").unwrap();
    assert_eq!(cp.get_bool(0), Some(true));
    assert_eq!(cp.get_bool(1), Some(false));
    assert_eq!(cp.get_bool(2), Some(true));
    assert_eq!(cp.get_bool(3), Some(false));
}

#[test]
fn check_command_parser_bool_params_invalid() {
    let cp = CommandParser::new("validate(yes,tru,0,truee)").unwrap();
    assert_eq!(cp.get_bool(0), None);
    assert_eq!(cp.get_bool(1), None);
    assert_eq!(cp.get_bool(2), None);
    assert_eq!(cp.get_bool(3), None);
    // out of range
    assert_eq!(cp.get_bool(4), None);
}

#[test]
fn check_command_parser_mouse_button_case_insensitive() {
    use crate::input::MouseButton;
    let cp = CommandParser::new("click(left,Left,LEFT,lEfT)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_mouse_button(i), Some(MouseButton::Left));
    }
    let cp = CommandParser::new("click(right,Right,RIGHT,rIgHt)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_mouse_button(i), Some(MouseButton::Right));
    }
    let cp = CommandParser::new("click(center,Center,CENTER,cEnTeR)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_mouse_button(i), Some(MouseButton::Center));
    }
}

#[test]
fn check_command_parser_mouse_button_invalid() {
    let cp = CommandParser::new("click(middle,lef,leftt,none)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_mouse_button(i), None);
    }
    // out of range
    assert_eq!(cp.get_mouse_button(4), None);
}

#[test]
fn check_command_parser_scroll_direction_case_insensitive() {
    use crate::input::MouseWheelDirection;
    let cp = CommandParser::new("scroll(up,Up,UP,uP)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_scroll_direction(i), Some(MouseWheelDirection::Up));
    }
    let cp = CommandParser::new("scroll(down,Down,DOWN,dOwN)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_scroll_direction(i), Some(MouseWheelDirection::Down));
    }
    let cp = CommandParser::new("scroll(left,Left,LEFT,lEfT)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_scroll_direction(i), Some(MouseWheelDirection::Left));
    }
    let cp = CommandParser::new("scroll(right,Right,RIGHT,rIgHt)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_scroll_direction(i), Some(MouseWheelDirection::Right));
    }
}

#[test]
fn check_command_parser_scroll_direction_invalid() {
    let cp = CommandParser::new("scroll(center,upp,dow,none)").unwrap();
    for i in 0..4 {
        assert_eq!(cp.get_scroll_direction(i), None);
    }
    // out of range
    assert_eq!(cp.get_scroll_direction(4), None);
}

#[test]
fn check_mouse_commands_case_insensitive_params() {
    // the commands themselves should accept the case-insensitive buttons / directions
    let cp = CommandParser::new("Mouse.Click(10,5,LEFT)").unwrap();
    assert!(MouseClickCommand::new(&cp).is_ok());
    let cp = CommandParser::new("Mouse.Press(10,5,Right)").unwrap();
    assert!(MousePressCommand::new(&cp).is_ok());
    let cp = CommandParser::new("Mouse.Release(10,5,CeNtEr)").unwrap();
    assert!(MouseReleaseCommand::new(&cp).is_ok());
    let cp = CommandParser::new("Mouse.DoubleClick(10,5,Left)").unwrap();
    assert!(MouseDoubleClickCommand::new(&cp).is_ok());
    let cp = CommandParser::new("Mouse.Scroll(10,5,DOWN,3)").unwrap();
    assert!(MouseScrollCommand::new(&cp).is_ok());
    let cp = CommandParser::new("Mouse.Scroll(10,5,Up,3)").unwrap();
    assert!(MouseScrollCommand::new(&cp).is_ok());
    // invalid values are still rejected
    let cp = CommandParser::new("Mouse.Click(10,5,middle)").unwrap();
    assert!(MouseClickCommand::new(&cp).is_err());
    let cp = CommandParser::new("Mouse.Scroll(10,5,forward,3)").unwrap();
    assert!(MouseScrollCommand::new(&cp).is_err());
}


#[test]
fn check_screen_paint_errors() {
    // too many parameters
    assert!(ScreenPaintCommand::new(&CommandParser::new("Screen.Paint(1,2)").unwrap()).is_err());
    assert!(ScreenPaintCommand::new(&CommandParser::new("Screen.Paint(1,2,3,4)").unwrap()).is_err());
    // valid forms
    assert!(ScreenPaintCommand::new(&CommandParser::new("Screen.Paint()").unwrap()).is_ok());
    assert!(ScreenPaintCommand::new(&CommandParser::new("Screen.Paint('title')").unwrap()).is_ok());
}

#[test]
fn check_screen_repaint_errors() {
    assert!(ScreenRepaintCommand::new(&CommandParser::new("Screen.Repaint(1)").unwrap()).is_err());
    assert!(ScreenRepaintCommand::new(&CommandParser::new("Screen.Repaint(1,2)").unwrap()).is_err());
    assert!(ScreenRepaintCommand::new(&CommandParser::new("Screen.Repaint()").unwrap()).is_ok());
}


// ---------------------------------------------------------------------------
// settings block ( { key = value, ... } )
// ---------------------------------------------------------------------------

fn settings_error(text: &str) -> String {
    match Settings::new(text) {
        Ok(_) => panic!("Expecting an error for settings: {text:?}"),
        Err(e) => e.get_error().to_string(),
    }
}

#[test]
fn check_settings_defaults_without_block() {
    for text in ["", "   \n\t ", "Screen.Paint()", "\n    Screen.Paint('x')\n    Screen.Assert(0x1)", "// comment\n{ screen.visible = false }"] {
        let s = Settings::new(text).unwrap();
        assert!(s.screen_visible);
        assert_eq!(s.screen_output_format, ScreenOutputFormat::Ansi);
        assert_eq!(s.assert_policy, AssertPolicy::Panic);
        assert_eq!(s.settings_section_end_index, 0);
    }
}

#[test]
fn check_settings_empty_block() {
    let text = "  { }\nScreen.Paint()";
    let s = Settings::new(text).unwrap();
    assert!(s.screen_visible);
    assert_eq!(s.screen_output_format, ScreenOutputFormat::Ansi);
    assert_eq!(s.assert_policy, AssertPolicy::Panic);
    assert_eq!(s.settings_section_end_index, text.find('}').unwrap() + 1);
    let s = Settings::new("{}").unwrap();
    assert_eq!(s.settings_section_end_index, 2);
}

#[test]
fn check_settings_screen_visible() {
    assert!(!Settings::new("{ screen.visible = false }").unwrap().screen_visible);
    assert!(Settings::new("{ screen.visible = true }").unwrap().screen_visible);
}

#[test]
fn check_settings_screen_output() {
    assert_eq!(Settings::new("{ screen.output = ansi }").unwrap().screen_output_format, ScreenOutputFormat::Ansi);
    assert_eq!(Settings::new("{ screen.output = text }").unwrap().screen_output_format, ScreenOutputFormat::Text);
}

#[test]
fn check_settings_assert_policy() {
    assert_eq!(Settings::new("{ assert.policy = panic }").unwrap().assert_policy, AssertPolicy::Panic);
    assert_eq!(Settings::new("{ assert.policy = print }").unwrap().assert_policy, AssertPolicy::Print);
    assert_eq!(Settings::new("{ assert.policy = ignore }").unwrap().assert_policy, AssertPolicy::Ignore);
}

#[test]
fn check_settings_values_are_case_insensitive() {
    let s = Settings::new("{ screen.visible = FALSE, screen.output = Text, assert.policy = IGNORE }").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.screen_output_format, ScreenOutputFormat::Text);
    assert_eq!(s.assert_policy, AssertPolicy::Ignore);
}

#[test]
fn check_settings_separators() {
    // commas only
    let s = Settings::new("{ screen.visible = false, screen.output = text, assert.policy = print }").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.screen_output_format, ScreenOutputFormat::Text);
    assert_eq!(s.assert_policy, AssertPolicy::Print);
    // new lines only
    let s = Settings::new("{\n    screen.visible = false\n    screen.output = text\n    assert.policy = print\n}").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.screen_output_format, ScreenOutputFormat::Text);
    assert_eq!(s.assert_policy, AssertPolicy::Print);
    // commas and new lines
    let s = Settings::new("{\n    screen.visible = false,\n    screen.output = text,\n    assert.policy = print,\n}").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.screen_output_format, ScreenOutputFormat::Text);
    assert_eq!(s.assert_policy, AssertPolicy::Print);
    // windows line endings
    let s = Settings::new("{\r\n    screen.visible = false\r\n    assert.policy = ignore\r\n}\r\n").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.assert_policy, AssertPolicy::Ignore);
}

#[test]
fn check_settings_trailing_comma_and_spaces() {
    let s = Settings::new("{ screen.visible = false, }").unwrap();
    assert!(!s.screen_visible);
    // spaces and tabs before a new line must not be a problem
    let s = Settings::new("{\n\tscreen.visible = false   \t\n   assert.policy = print  \n}").unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.assert_policy, AssertPolicy::Print);
}

#[test]
fn check_settings_comments_and_blank_lines() {
    let text = "
        {
            // a comment line
            screen.visible = false   // comment after a value

            # another comment
            ; and another one
            assert.policy = print
            //assert.policy = ignore
        }
        Screen.Paint()
    ";
    let s = Settings::new(text).unwrap();
    assert!(!s.screen_visible);
    assert_eq!(s.assert_policy, AssertPolicy::Print);
    assert!(text[s.settings_section_end_index..].trim_start().starts_with("Screen.Paint()"));
}

#[test]
fn check_settings_end_index() {
    let text = "{ screen.visible = false }\nScreen.Paint()\nScreen.Assert(0x1)";
    let s = Settings::new(text).unwrap();
    assert_eq!(&text[s.settings_section_end_index..], "\nScreen.Paint()\nScreen.Assert(0x1)");
    // leading white-spaces are allowed before the block
    let text = "\n\t  { assert.policy = print }\nScreen.Paint()";
    let s = Settings::new(text).unwrap();
    assert_eq!(&text[s.settings_section_end_index..], "\nScreen.Paint()");
}

#[test]
fn check_settings_unknown_key() {
    assert!(settings_error("{ screen.hidden = true }").contains("Invalid settings key"));
    assert!(settings_error("{ paint = false }").contains("Invalid settings key"));
    assert!(settings_error("{ screen.visible = true, assert = print }").contains("Invalid settings key"));
}

#[test]
fn check_settings_invalid_values() {
    assert!(settings_error("{ screen.visible = yes }").contains("screen.visible"));
    assert!(settings_error("{ screen.visible = 1 }").contains("screen.visible"));
    assert!(settings_error("{ screen.output = html }").contains("screen.output"));
    assert!(settings_error("{ assert.policy = fail }").contains("assert.policy"));
    assert!(settings_error("{ assert.policy = off }").contains("assert.policy"));
}

#[test]
fn check_settings_syntax_errors() {
    // block not closed
    assert!(settings_error("{ screen.visible = false").contains("not closed"));
    // a command inside the block (the block was not closed before the commands)
    assert!(settings_error("{\n  screen.visible = false\n  Screen.Paint()").contains("equal sign"));
    // missing parts
    assert!(settings_error("{ screen.visible true }").contains("equal sign"));
    assert!(settings_error("{ screen.visible = }").contains("unexpectedly"));
    assert!(settings_error("{ screen.visible =\n true }").contains("Expected a value"));
    assert!(settings_error("{ = true }").contains("Expected a key name"));
    assert!(settings_error("{ screen.visible }").contains("unexpectedly"));
    assert!(settings_error("{ screen.visible\n= true }").contains("equal sign"));
    // two entries without a separator
    assert!(settings_error("{ screen.visible = false assert.policy = print }").contains("separator"));
    // doubled braces (a format! escape used in a plain string)
    assert!(settings_error("{{ screen.visible = false }}").contains("Expected a key name"));
}

#[test]
fn check_timer_tick() {
    use super::timer_commands::TimerTickCommand;
    let cmd = TimerTickCommand::new(&CommandParser::new("Timer.Tick(1)").unwrap()).unwrap();
    assert_eq!(cmd.get_count(), 1);
    let cmd = TimerTickCommand::new(&CommandParser::new("Timer.Tick(30)").unwrap()).unwrap();
    assert_eq!(cmd.get_count(), 30);
    let cmd = TimerTickCommand::new(&CommandParser::new("Timer.Tick(100000)").unwrap()).unwrap();
    assert_eq!(cmd.get_count(), 100000);
}

#[test]
fn check_timer_tick_errors() {
    use super::timer_commands::TimerTickCommand;
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick()").unwrap()).is_err());
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick(1,2)").unwrap()).is_err());
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick(n)").unwrap()).is_err());
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick(0)").unwrap()).is_err());
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick(-1)").unwrap()).is_err());
    assert!(TimerTickCommand::new(&CommandParser::new("Timer.Tick(100001)").unwrap()).is_err());
}

#[test]
fn check_timer_assert_parsing() {
    use super::timer_commands::TimerAssertCommand;
    for ok in [
        "Timer.Assert(running, 0)",
        "Timer.Assert(paused, 5)",
        "Timer.Assert(stopped, 255)",
        "Timer.Assert(running, all)",
        "Timer.Assert(Paused, ALL)",
    ] {
        assert!(TimerAssertCommand::new(&CommandParser::new(ok).unwrap()).is_ok(), "{ok}");
    }
    for err in [
        "Timer.Assert()",
        "Timer.Assert(running)",
        "Timer.Assert(running, 0, 1)",
        "Timer.Assert(ready, 0)",
        "Timer.Assert(run, 0)",
        "Timer.Assert(running, -1)",
        "Timer.Assert(running, 256)",
        "Timer.Assert(running, any)",
    ] {
        assert!(TimerAssertCommand::new(&CommandParser::new(err).unwrap()).is_err(), "{err}");
    }
}

#[test]
fn check_timer_assert_rules() {
    use super::timer_commands::TimerAssertCommand;
    use crate::system::{TimerSlotStatus, TimerStatus};
    let check = |cmd: &str, timers: &[TimerSlotStatus]| TimerAssertCommand::new(&CommandParser::new(cmd).unwrap()).unwrap().check(timers);
    let timer = |slot, status, tick| TimerSlotStatus {
        slot,
        status,
        tick,
        control: Some(3),
    };
    let two = [timer(0, TimerStatus::Running, 12), timer(2, TimerStatus::Paused, 4)];

    // one slot
    assert!(check("Timer.Assert(running, 0)", &two).is_ok());
    assert!(check("Timer.Assert(paused, 2)", &two).is_ok());
    assert!(check("Timer.Assert(stopped, 1)", &two).is_ok(), "an empty slot counts as stopped");
    assert_eq!(
        check("Timer.Assert(paused, 0)", &two).unwrap_err(),
        "Timer.Assert(paused, 0) failed: slot 0 is running. Timers: slot 0 = running, tick 12, control 3; slot 2 = paused, tick 4, control 3"
    );
    assert!(check("Timer.Assert(running, 1)", &two).unwrap_err().starts_with("Timer.Assert(running, 1) failed: slot 1 is empty."));
    assert!(check("Timer.Assert(stopped, 0)", &two).is_err());

    // all
    assert!(check("Timer.Assert(running, all)", &[timer(0, TimerStatus::Running, 1), timer(1, TimerStatus::Running, 1)]).is_ok());
    assert!(check("Timer.Assert(running, all)", &two)
        .unwrap_err()
        .starts_with("Timer.Assert(running, all) failed: slot 2 is paused."));
    assert!(check("Timer.Assert(paused, all)", &[timer(0, TimerStatus::Ready, 0)])
        .unwrap_err()
        .starts_with("Timer.Assert(paused, all) failed: slot 0 is ready."), "a timer that was never started counts");
    assert_eq!(
        check("Timer.Assert(paused, all)", &[]).unwrap_err(),
        "Timer.Assert(paused, all) failed: there is no timer. Timers: none"
    );
    assert!(check("Timer.Assert(stopped, all)", &[]).is_ok(), "no timer at all means every timer is stopped");
    assert!(check("Timer.Assert(stopped, all)", &[timer(4, TimerStatus::Stopped, 9)]).is_ok());

    // a timer whose control is not registered yet
    let pending = [TimerSlotStatus {
        slot: 1,
        status: TimerStatus::Ready,
        tick: 0,
        control: None,
    }];
    assert!(check("Timer.Assert(running, 1)", &pending).unwrap_err().ends_with("slot 1 = ready, tick 0, no control yet"));
}
