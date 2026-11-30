use std::collections::VecDeque;

use crate::graphics::Point;
use crate::system::SystemEvent;
use crate::input::KeyModifier;

use super::{
    check_cursor_command::CheckCursorCommand, 
    screen_assert_command::ScreenAssertCommand, 
    clipboard_clear_command::ClipboardClearCommand, 
    clipboard_settext_command::ClipboardSetTextCommand, 
    clipboard_assert_command::ClipboardAssertCommand,
    command_parser::{CommandParser, ParserError}, 
    error_disable_command::ErrorDisableCommand, 
    key_press_command::KeyboardPressCommand, 
    keytypetext_command::KeyboardTypeTextCommand, 
    mouse_click_command::MouseClickCommand, 
    mouse_doubleclick_command::MouseDoubleClickCommand, 
    mouse_drag_command::MouseDragCommand, 
    mouse_press_command::MousePressCommand, 
    mouse_move_command::MouseMoveCommand, 
    mouse_release_command::MouseReleaseCommand, 
    mouse_scroll_command::MouseScrollCommand, 
    paint_command::PaintCommand, 
    paint_enable_command::PaintEnableCommand, 
    resize_command::ResizeCommand,
    keymodifier_command::KeyModifierCommand,
    disable_checks_command::DisableChecks,
    force_repaint_command::ForceRepaint,
};

pub(super) enum Command {
    MousePress(MousePressCommand),
    MouseRelease(MouseReleaseCommand),
    MouseClick(MouseClickCommand),
    MouseDoubleClick(MouseDoubleClickCommand),
    MouseMove(MouseMoveCommand),
    MouseDrag(MouseDragCommand),
    MouseScroll(MouseScrollCommand),
    Paint(PaintCommand),
    PaintEnable(PaintEnableCommand),
    ErrorDisable(ErrorDisableCommand),
    ScreenAssert(ScreenAssertCommand),
    CheckCursor(CheckCursorCommand),
    Resize(ResizeCommand),
    KeyboardPress(KeyboardPressCommand),
    KeyboardModifier(KeyModifierCommand),
    KeyboardTypeText(KeyboardTypeTextCommand),
    ClipboardSetText(ClipboardSetTextCommand),
    ClipboardClear(ClipboardClearCommand),
    ClipboardAssert(ClipboardAssertCommand),
    DisableChecks(DisableChecks),
    ForceRepaint(ForceRepaint),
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
            "Paint" => {
                let variant = PaintCommand::new(&cp)?;
                Ok(Command::Paint(variant))
            }
            "Paint.Enable" => {
                let variant = PaintEnableCommand::new(&cp)?;
                Ok(Command::PaintEnable(variant))
            }
            "DisableChecks" => {
                let variant = DisableChecks::new(&cp)?;
                Ok(Command::DisableChecks(variant))
            }
            "ForceRepaint" => {
                let variant = ForceRepaint::new(&cp)?;
                Ok(Command::ForceRepaint(variant))
            }
            "Screen.Assert" => {
                let variant = ScreenAssertCommand::new(&cp)?;
                Ok(Command::ScreenAssert(variant))
            }
            "CheckCursor" => {
                let variant = CheckCursorCommand::new(&cp)?;
                Ok(Command::CheckCursor(variant))
            }          
            "Error.Disable" => {
                let variant = ErrorDisableCommand::new(&cp)?;
                Ok(Command::ErrorDisable(variant))
            }
            "Resize" => {
                let variant = ResizeCommand::new(&cp)?;
                Ok(Command::Resize(variant))
            }
            "Keyboard.Press" => {
                let variant = KeyboardPressCommand::new(&cp)?;
                Ok(Command::KeyboardPress(variant))
            }
            "Keyboard.TypeText" => {
                let variant = KeyboardTypeTextCommand::new(&cp)?;
                Ok(Command::KeyboardTypeText(variant))
            }
            "Key.Modifier" => {
                let variant = KeyModifierCommand::new(&cp)?;
                Ok(Command::KeyboardModifier(variant))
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
            Command::Resize(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardPress(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardTypeText(cmd) => cmd.generate_event(sys_events),
            Command::KeyboardModifier(cmd) => cmd.generate_event(sys_events, key_modifier_state),
            Command::Paint(_) => {}
            Command::PaintEnable(_) => {}
            Command::DisableChecks(_) => {}
            Command::ForceRepaint(_) => {}
            Command::ErrorDisable(_) => {}
            Command::ScreenAssert(_) => {}
            Command::CheckCursor(_) => {},
            Command::ClipboardAssert(_) => {},
            Command::ClipboardSetText(_) => {},
            Command::ClipboardClear(_) => {},
            
        }
    }
    pub(super) fn get_paint_command_title(&self) -> Option<String> {
        match self {
            Command::Paint(cmd) => Some(String::from(cmd.get_title())),
            _ => None,
        }
    }
}
