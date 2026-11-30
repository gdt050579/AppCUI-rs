use std::collections::VecDeque;

use crate::graphics::Point;
use crate::system::SystemEvent;
use crate::input::KeyModifier;

use super::{
    terminal_commands::TerminalResizeCommand,
    cursor_commands::CursorAssertCommand, 
    screen_commands::ScreenAssertCommand, 
    screen_commands::ScreenPaintCommand,
    screen_commands::ScreenRepaintCommand,
    clipboard_commands::ClipboardClearCommand, 
    clipboard_commands::ClipboardSetTextCommand, 
    clipboard_commands::ClipboardAssertCommand,
    keyboard_commands::KeyboardPressCommand, 
    keyboard_commands::KeyboardTypeTextCommand, 
    keyboard_commands::KeyboardSetModifiersCommand,
    mouse_commands::MouseClickCommand, 
    mouse_commands::MouseDoubleClickCommand, 
    mouse_commands::MouseDragCommand, 
    mouse_commands::MousePressCommand, 
    mouse_commands::MouseMoveCommand, 
    mouse_commands::MouseReleaseCommand, 
    mouse_commands::MouseScrollCommand, 
    
    command_parser::{CommandParser, ParserError}, 
    error_disable_command::ErrorDisableCommand, 
    paint_enable_command::PaintEnableCommand, 
    disable_checks_command::DisableChecks,
};

pub(super) enum Command {
    MousePress(MousePressCommand),
    MouseRelease(MouseReleaseCommand),
    MouseClick(MouseClickCommand),
    MouseDoubleClick(MouseDoubleClickCommand),
    MouseMove(MouseMoveCommand),
    MouseDrag(MouseDragCommand),
    MouseScroll(MouseScrollCommand),
    ScreenPaint(ScreenPaintCommand),
    ScreenAssert(ScreenAssertCommand),
    ScreenRepaint(ScreenRepaintCommand),
    CursorAssert(CursorAssertCommand),
    TerminalResize(TerminalResizeCommand),
    KeyboardPress(KeyboardPressCommand),
    KeyboardSetModifiers(KeyboardSetModifiersCommand),
    KeyboardTypeText(KeyboardTypeTextCommand),
    ClipboardSetText(ClipboardSetTextCommand),
    ClipboardClear(ClipboardClearCommand),
    ClipboardAssert(ClipboardAssertCommand),

    PaintEnable(PaintEnableCommand),
    ErrorDisable(ErrorDisableCommand),
    DisableChecks(DisableChecks),
}
impl Command {
    pub(super) fn new(text: &str) -> Result<Command, ParserError> {
        let cp = CommandParser::new(text)?;
        match cp.get_command() {
            "Mouse.Press" => {
                let variant = MousePressCommand::new(&cp)?;
                Ok(Command::MousePress(variant))
            }
            "Mouse.Release" => {
                let variant = MouseReleaseCommand::new(&cp)?;
                Ok(Command::MouseRelease(variant))
            }
            "Mouse.Click" => {
                let variant = MouseClickCommand::new(&cp)?;
                Ok(Command::MouseClick(variant))
            }
            "Mouse.DoubleClick" => {
                let variant = MouseDoubleClickCommand::new(&cp)?;
                Ok(Command::MouseDoubleClick(variant))
            }
            "Mouse.Move" => {
                let variant = MouseMoveCommand::new(&cp)?;
                Ok(Command::MouseMove(variant))
            }
            "Mouse.Drag" => {
                let variant = MouseDragCommand::new(&cp)?;
                Ok(Command::MouseDrag(variant))
            }
            "Mouse.Scroll" => {
                let variant = MouseScrollCommand::new(&cp)?;
                Ok(Command::MouseScroll(variant))
            }
            "Screen.Paint" => {
                let variant = ScreenPaintCommand::new(&cp)?;
                Ok(Command::ScreenPaint(variant))
            }
            "Screen.Repaint" => {
                let variant = ScreenRepaintCommand::new(&cp)?;
                Ok(Command::ScreenRepaint(variant))
            }
            "Screen.Assert" => {
                let variant = ScreenAssertCommand::new(&cp)?;
                Ok(Command::ScreenAssert(variant))
            }            
            "Paint.Enable" => {
                let variant = PaintEnableCommand::new(&cp)?;
                Ok(Command::PaintEnable(variant))
            }
            "DisableChecks" => {
                let variant = DisableChecks::new(&cp)?;
                Ok(Command::DisableChecks(variant))
            }
            "Cursor.Assert" => {
                let variant = CursorAssertCommand::new(&cp)?;
                Ok(Command::CursorAssert(variant))
            }          
            "Error.Disable" => {
                let variant = ErrorDisableCommand::new(&cp)?;
                Ok(Command::ErrorDisable(variant))
            }
            "Terminal.Resize" => {
                let variant = TerminalResizeCommand::new(&cp)?;
                Ok(Command::TerminalResize(variant))
            }
            "Keyboard.Press" => {
                let variant = KeyboardPressCommand::new(&cp)?;
                Ok(Command::KeyboardPress(variant))
            }
            "Keyboard.TypeText" => {
                let variant = KeyboardTypeTextCommand::new(&cp)?;
                Ok(Command::KeyboardTypeText(variant))
            }
            "Keyboard.SetModifiers" => {
                let variant = KeyboardSetModifiersCommand::new(&cp)?;
                Ok(Command::KeyboardSetModifiers(variant))
            }
            "Clipboard.SetText" => {
                let variant = ClipboardSetTextCommand::new(&cp)?;
                Ok(Command::ClipboardSetText(variant))
            }
            "Clipboard.Clear" => {
                let variant = ClipboardClearCommand::new(&cp)?;
                Ok(Command::ClipboardClear(variant))
            }
            "Clipboard.Assert" => {
                let variant = ClipboardAssertCommand::new(&cp)?;
                Ok(Command::ClipboardAssert(variant))
            }              
            _ => {
                let mut s = String::from("Invalid/Unknwon command: ");
                s += cp.get_command();
                Err(ParserError::new(&s))
            }
        }
    }
    pub(super) fn generate_event(&self, mouse_pos: Point, key_modifier_state: KeyModifier, sys_events: &mut VecDeque<SystemEvent>) {
        match self {
            Command::MousePress(cmd) => cmd.generate_event(mouse_pos, sys_events),
            Command::MouseRelease(cmd) => cmd.generate_event(mouse_pos, sys_events),
            Command::MouseClick(cmd) => cmd.generate_event(mouse_pos, sys_events),
            Command::MouseDoubleClick(cmd) => cmd.generate_event(mouse_pos, sys_events),
            Command::MouseMove(cmd) => cmd.generate_event(sys_events),
            Command::MouseDrag(cmd) => cmd.generate_event(sys_events),
            Command::MouseScroll(cmd) => cmd.generate_event(mouse_pos, sys_events),
            Command::TerminalResize(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardPress(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardTypeText(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardSetModifiers(cmd) => cmd.generate_event(sys_events, key_modifier_state),
            Command::ScreenPaint(_) => {}
            Command::PaintEnable(_) => {}
            Command::DisableChecks(_) => {}
            Command::ScreenRepaint(_) => {}
            Command::ErrorDisable(_) => {}
            Command::ScreenAssert(_) => {}
            Command::CursorAssert(_) => {},
            Command::ClipboardAssert(_) => {},
            Command::ClipboardSetText(_) => {},
            Command::ClipboardClear(_) => {},
            
        }
    }
    pub(super) fn get_paint_command_title(&self) -> Option<String> {
        match self {
            Command::ScreenPaint(cmd) => Some(String::from(cmd.get_title())),
            _ => None,
        }
    }
}
