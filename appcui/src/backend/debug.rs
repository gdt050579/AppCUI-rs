mod implementation;
mod command_parser;
mod mouse_press_command;
mod mouse_release_command;
mod mouse_click_command;
mod mouse_doubleclick_command;
mod mouse_move_command;
mod mouse_drag_command;
mod mouse_scroll_command;
mod paint_command;
mod force_repaint_command;
mod paint_enable_command;
mod disable_checks_command;
mod error_disable_command;
mod screen_assert_command;
mod check_cursor_command;
mod clipboard_assert_command;
mod resize_command;
mod key_press_command;
mod keytypetext_command;
mod keymodifier_command;
mod clipboard_clear_command;
mod clipboard_settext_command;
mod command;

#[cfg(test)]
mod tests;

pub (crate) use self::implementation::DebugTerminal;