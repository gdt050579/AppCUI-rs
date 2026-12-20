use std::collections::VecDeque;

use super::super::Backend;
use super::super::Surface;
use super::command::Command;
use super::{AssertPolicy, ScreenOutputFormat, Settings};
use crate::backend::utils::AnsiFlags;
use crate::backend::utils::AnsiFormatter;
use crate::graphics::CellSize;
use crate::graphics::Color;
use crate::graphics::Point;
use crate::graphics::Size;
use crate::input::KeyModifier;
use crate::prelude::CharFlags;
use crate::system::Error;
use crate::system::ErrorKind;
use crate::system::SystemEvent;
use crate::system::{PaintMethods, RuntimeManager, TimerMethods};

pub(crate) struct DebugTerminal {
    size: Size,
    ansi_buffer: AnsiFormatter,
    commands: VecDeque<Command>,
    sys_events: VecDeque<SystemEvent>,
    paint: bool,
    paint_title: String,
    hash_to_test: Option<u64>,
    cursor_point_to_check: Option<Point>,
    mouse_pos: Point,
    keymodifier_state: KeyModifier,
    clipboard_text: String,
    settings: Settings,
    pending_timer_ticks: u32,
    timer_slot: usize,
}
impl DebugTerminal {
    fn build_commands(script: &str) -> VecDeque<Command> {
        let mut v: VecDeque<Command> = VecDeque::with_capacity(16);
        for line in script.lines() {
            // skip empty lines
            let trim_line = line.trim();
            if (trim_line.is_empty()) || (trim_line.starts_with(';')) || (trim_line.starts_with('#')) || (trim_line.starts_with("//")) {
                continue;
            }
            match Command::new(line.trim()) {
                Ok(cmd) => v.push_back(cmd),
                Err(err) => {
                    println!("{}", err.as_string());
                    panic!()
                }
            }
        }
        v
    }
    pub(crate) fn new(builder: &crate::system::InternalBuilder) -> Result<Self, Error> {
        let mut w = builder.size.map(|s| s.width).unwrap_or(80);
        let mut h = builder.size.map(|s| s.height).unwrap_or(40);
        w = w.clamp(10, 1000);
        h = h.clamp(10, 1000);
        let script = builder.debug_script.as_ref().unwrap().as_str();
        let settings = match Settings::new(script) {
            Ok(settings) => settings,
            Err(err) => return Err(Error::new(ErrorKind::InitializationFailure, err.as_string())),
        };
        let script = &script[settings.settings_section_end_index..];
        let commands = DebugTerminal::build_commands(script);
        Ok(DebugTerminal {
            size: Size::new(w, h),
            ansi_buffer: AnsiFormatter::new(
                (w * h) as usize,
                if builder.use_rgb_for_palette {
                    AnsiFlags::None
                } else {
                    AnsiFlags::Use16ColorSchema
                },
            ),
            commands,
            sys_events: VecDeque::with_capacity(8),
            paint: false,
            paint_title: String::new(),
            hash_to_test: None,
            cursor_point_to_check: None,
            mouse_pos: Point::new(0, 0),
            keymodifier_state: KeyModifier::None,
            clipboard_text: String::new(),
            settings,
            pending_timer_ticks: 0,
            timer_slot: 0,
        })
    }

    fn compute_surface_hash(surface: &Surface) -> u64 {
        // use FNV algorithm ==> https://en.wikipedia.org/wiki/Fowler%E2%80%93Noll%E2%80%93Vo_hash_function
        let mut hash = 0xcbf29ce484222325u64;
        let mut buf = [0u8; 8];
        for ch in &surface.chars {
            buf[0] = ((ch.code as u32) & 0xFF) as u8;
            buf[1] = (((ch.code as u32) >> 8) & 0xFF) as u8;
            buf[2] = (((ch.code as u32) >> 16) & 0xFF) as u8;
            buf[3] = (((ch.code as u32) >> 24) & 0xFF) as u8;
            buf[4] = ch.foreground.as_color_index();
            buf[5] = ch.background.as_color_index();
            buf[6] = ((ch.flags.get_value() >> 8) & 0xFF) as u8;
            buf[7] = (ch.flags.get_value() & 0xFF) as u8;
            for b in buf {
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
            }
            if let Some((r, g, b)) = ch.foreground.as_rgb() {
                hash ^= r as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
                hash ^= g as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
            }
            if let Some((r, g, b)) = ch.background.as_rgb() {
                hash ^= r as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
                hash ^= g as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x00000100000001B3u64);
            }
        }
        hash
    }
    #[inline(always)]
    fn surface_to_cursor(&self, surface: &Surface) -> Point {
        if !surface.cursor.is_visible() {
            Point::new(-1, -1)
        } else {
            Point::new(surface.cursor.x as i32, surface.cursor.y as i32)
        }
    }
    fn raise_assert_error(&self, message: &str) {
        match self.settings.assert_policy {
            AssertPolicy::Panic => panic!("{}", message),
            AssertPolicy::Print => {
                if self.settings.screen_output_format == ScreenOutputFormat::Ansi {
                    println!("\x1b[91;40m[Error] {message}\x1b[0m");
                } else {
                    println!("[Error] {message}");
                }
            }
            AssertPolicy::Ignore => {}
        }
    }
    fn print_screen(&mut self, surface: &Surface, hash: u64) {
        let use_colors = self.settings.screen_output_format == ScreenOutputFormat::Ansi;
        println!();
        self.ansi_buffer.clear();
        // firt border
        for _ in 0..=6 + self.size.width {
            self.ansi_buffer.write_char('=');
        }
        println!("+{}+", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        // name
        self.ansi_buffer.write_string("| Name  : ");
        if use_colors {
            self.ansi_buffer.set_color(Color::Yellow, Color::Black);
        }
        self.ansi_buffer.write_string(&self.paint_title);
        while self.ansi_buffer.text().len() < (self.size.width + 16) as usize {
            self.ansi_buffer.write_char(' ');
        }
        if use_colors {
            self.ansi_buffer.reset_color();
        }
        println!("{}", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        // hash
        self.ansi_buffer.write_string("| Hash  : ");
        if use_colors {
            self.ansi_buffer.set_color(Color::Yellow, Color::Black);
        }
        self.ansi_buffer.write_string(format!("0x{hash:X}").as_str());
        while self.ansi_buffer.text().len() < (self.size.width + 16) as usize {
            self.ansi_buffer.write_char(' ');
        }
        if use_colors {
            self.ansi_buffer.reset_color();
        }
        println!("{}", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        // cursor
        let cursor = self.surface_to_cursor(surface);
        self.ansi_buffer.write_string("| Cursor: ");
        if use_colors {
            self.ansi_buffer.set_color(Color::Yellow, Color::Black);
        }
        if !surface.cursor.is_visible() {
            self.ansi_buffer.write_string("Hidden");
        } else {
            self.ansi_buffer.write_string(format!("{},{}", cursor.x, cursor.y).as_str());
        }
        while self.ansi_buffer.text().len() < (self.size.width + 16) as usize {
            self.ansi_buffer.write_char(' ');
        }
        if use_colors {
            self.ansi_buffer.reset_color();
        }
        println!("{}", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        // separator line
        self.ansi_buffer.write_char('|');
        for _ in 0..=6 + self.size.width {
            self.ansi_buffer.write_char('-');
        }
        self.ansi_buffer.write_char('|');
        println!("{}", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        // second digit
        self.ansi_buffer.write_string("|    | ");
        for i in 0..self.size.width {
            let digit = ((i % 100) / 10) as u8;
            if use_colors {
                if (i as i32) == self.mouse_pos.x {
                    self.ansi_buffer.set_color(Color::White, Color::Red);
                } else {
                    self.ansi_buffer.reset_color();
                }
            }
            if digit == 0 {
                self.ansi_buffer.write_char(' ');
            } else {
                self.ansi_buffer.write_char((48u8 + digit) as char);
            }
        }
        if use_colors {
            println!("{}\x1b[0m |", self.ansi_buffer.text());
        } else {
            println!("{} |", self.ansi_buffer.text());
        }
        self.ansi_buffer.clear();

        // last digit
        self.ansi_buffer.write_string("|    | ");
        for i in 0..self.size.width {
            if use_colors {
                if (i as i32) == self.mouse_pos.x {
                    self.ansi_buffer.set_color(Color::White, Color::Red);
                } else {
                    self.ansi_buffer.reset_color();
                }
            }
            self.ansi_buffer.write_char((48u8 + ((i % 10) as u8)) as char);
        }
        if use_colors {
            println!("{}\x1b[0m |", self.ansi_buffer.text());
        } else {
            println!("{} |", self.ansi_buffer.text());
        }
        self.ansi_buffer.clear();

        // separator line
        self.ansi_buffer.write_char('|');
        for _ in 0..=6 + self.size.width {
            self.ansi_buffer.write_char('-');
        }
        self.ansi_buffer.write_char('|');
        println!("{}", self.ansi_buffer.text());
        self.ansi_buffer.clear();

        let mut x = 0u32;
        let mut y = 0u32;
        for ch in &surface.chars {
            if use_colors {
                let mut fore = ch.foreground;
                let mut back = ch.background;
                if (x as i32 == cursor.x) && (y as i32 == cursor.y) {
                    fore = ch.background;
                    back = ch.foreground;
                }
                self.ansi_buffer.set_color(fore, back);
                self.ansi_buffer.set_char_flags(ch.flags);
            }
            if ch.code <= ' ' {
                self.ansi_buffer.write_char(' ');
            } else {
                self.ansi_buffer.write_char(ch.code);
            }
            if use_colors {
                self.ansi_buffer.reset_color();
                self.ansi_buffer.set_char_flags(CharFlags::None);
            }
            x += 1;
            if x == self.size.width {
                if (y as i32) == self.mouse_pos.y {
                    if use_colors {
                        println!("|\x1b[97m\x1b[41m{:>3} \x1b[0m| {} |", y, self.ansi_buffer.text());
                    } else {
                        println!("|{:>3} | {} |", y, self.ansi_buffer.text());
                    }
                } else {
                    println!("|{:>3} | {} |", y, self.ansi_buffer.text());
                }
                self.ansi_buffer.clear();
                x = 0;
                y += 1;
            }
        }
        // separator line
        self.ansi_buffer.write_char('|');
        for _ in 0..=6 + self.size.width {
            self.ansi_buffer.write_char('-');
        }
        self.ansi_buffer.write_char('|');
        println!("{}", self.ansi_buffer.text());
    }
    fn check_screen(&mut self, surface: &Surface) -> u64 {
        // check screen hash
        let surface_hash = DebugTerminal::compute_surface_hash(surface);
        if let Some(hash_to_test) = self.hash_to_test {
            // no need to paint --> just a check hash command
            self.paint = false;
            if hash_to_test != surface_hash {
                self.raise_assert_error(format!("Invalid hash: (expecting: 0x{hash_to_test:X} but found 0x{surface_hash:X})").as_str());
            }
        }

        // check cursor position
        let cursor = self.surface_to_cursor(surface);
        if let Some(point) = self.cursor_point_to_check {
            if point != cursor {
                let cursor_pos = format!("({},{})", cursor.x, cursor.y);
                let cursor_repr = if cursor.x < 0 { "Hidden" } else { cursor_pos.as_str() };
                let point_pos = format!("({},{})", point.x, point.y);
                let point_repr = if point.x < 0 { "Hidden" } else { point_pos.as_str() };
                self.raise_assert_error(
                    format!("Invalid cursor position. Expecting the cursor to be {point_repr}, but found {cursor_repr}").as_str(),
                );
            }
        }

        // return the surface hash
        surface_hash
    }
}
impl Backend for DebugTerminal {
    fn is_single_threaded(&self) -> bool {
        true
    }

    fn update_screen(&mut self, surface: &Surface) {
        let mut surface_hash: Option<u64> = None;
        if self.settings.assert_policy != AssertPolicy::Ignore {
            surface_hash = Some(self.check_screen(surface));
            self.hash_to_test = None;
            self.cursor_point_to_check = None;
        }
        // only paint if requested
        if self.paint {
            self.paint = false;
            // if the hash was not computed (assertions are ignored) --> compute it now, so that the printed hash is always correct
            let hash = surface_hash.unwrap_or_else(|| DebugTerminal::compute_surface_hash(surface));
            self.print_screen(surface, hash);
        }
    }

    fn size(&self) -> Size {
        self.size
    }

    fn cell_size(&self) -> CellSize {
        CellSize::default()
    }

    fn query_system_event(&mut self) -> Option<SystemEvent> {
        // if there is any event in the que --> return that event
        if let Some(event) = self.sys_events.pop_front() {
            match event {
                SystemEvent::Resize(new_size) => {
                    self.size.width = new_size.width;
                    self.size.height = new_size.height;
                }
                SystemEvent::MouseButtonDown(evnt) => {
                    self.mouse_pos.x = evnt.x;
                    self.mouse_pos.y = evnt.y;
                }
                SystemEvent::MouseButtonUp(evnt) => {
                    self.mouse_pos.x = evnt.x;
                    self.mouse_pos.y = evnt.y;
                }
                SystemEvent::MouseDoubleClick(evnt) => {
                    self.mouse_pos.x = evnt.x;
                    self.mouse_pos.y = evnt.y;
                }
                SystemEvent::MouseMove(evnt) => {
                    self.mouse_pos.x = evnt.x;
                    self.mouse_pos.y = evnt.y;
                }
                SystemEvent::MouseWheel(evnt) => {
                    self.mouse_pos.x = evnt.x;
                    self.mouse_pos.y = evnt.y;
                }
                SystemEvent::KeyModifierChanged(evnt) => {
                    self.keymodifier_state = evnt.new_state;
                }
                _ => {}
            }
            return Some(event);
        }
        // if a Timer.Tick(n) command is still running --> deliver the next tick of the current round
        // (one timer at a time: the runtime processes the resulting events before asking the backend again)
        if self.pending_timer_ticks > 0 {
            match RuntimeManager::get().simulate_timer_tick(self.timer_slot) {
                Some(next_slot) => self.timer_slot = next_slot,
                None => {
                    // round finished --> the next one starts from the first slot
                    self.timer_slot = 0;
                    self.pending_timer_ticks -= 1;
                }
            }
            return None;
        }
        // if no events are in the event queue --> check if a command is present
        if let Some(cmd) = self.commands.pop_front() {
            cmd.generate_event(self.mouse_pos, self.keymodifier_state, &mut self.sys_events);
            // check for paint command
            if self.settings.screen_visible {
                if let Some(title) = cmd.get_paint_command_title() {
                    self.paint_title = title;
                    RuntimeManager::get().request_repaint();
                    self.paint = true;
                    return None;
                }
            }
            match cmd {
                Command::MousePress(_)
                | Command::MouseRelease(_)
                | Command::MouseClick(_)
                | Command::MouseDoubleClick(_)
                | Command::MouseMove(_)
                | Command::MouseDrag(_)
                | Command::MouseScroll(_)
                | Command::ScreenPaint(_)
                | Command::TerminalResize(_)
                | Command::KeyboardPress(_)
                | Command::KeyboardSetModifiers(_)
                | Command::KeyboardTypeText(_) => {
                    return None;
                }
                Command::ScreenRepaint(_) => {
                    RuntimeManager::get().request_repaint();
                    return None;
                }
                Command::ScreenAssert(obj) => {
                    self.paint = false; // I don't want to paint anything --> just store the hash
                    self.hash_to_test = Some(obj.get_hash()); // next time I paint --> I will check it
                    RuntimeManager::get().request_repaint();
                    return None;
                }
                Command::CursorAssert(obj) => {
                    self.paint = false; // I don't want to paint anything --> just store the hash
                    self.cursor_point_to_check = Some(obj.get_point()); // next time I paint --> I will check it
                    RuntimeManager::get().request_repaint();
                    return None;
                }

                Command::ClipboardSetText(obj) => {
                    self.set_clipboard_text(obj.get_text());
                    return None;
                }
                Command::ClipboardClear(_) => {
                    self.set_clipboard_text("");
                    return None;
                }
                Command::TimerTick(obj) => {
                    self.pending_timer_ticks = obj.get_count();
                    return None;
                }
                Command::TimerAssert(obj) => {
                    let timers = RuntimeManager::get().get_timer_manager().status_list();
                    if let Err(message) = obj.check(&timers) {
                        self.raise_assert_error(&message);
                    }
                    return None;
                }
                Command::ClipboardAssert(obj) => {
                    if obj.get_text() != self.clipboard_text {
                        self.raise_assert_error(
                            format!(
                                "Invalid clipboard text: (expecting: '{}' but found '{}')",
                                obj.get_text(),
                                self.clipboard_text
                            )
                            .as_str(),
                        );
                    }
                    return None;
                }
            }
        }

        // if nothing else works, close the app (script has finished)
        Some(SystemEvent::AppClose)
    }

    fn clipboard_text(&self) -> Option<String> {
        if self.clipboard_text.is_empty() {
            None
        } else {
            Some(self.clipboard_text.clone())
        }
    }

    fn set_clipboard_text(&mut self, text: &str) {
        self.clipboard_text.clear();
        self.clipboard_text.push_str(text);
    }

    fn has_clipboard_text(&self) -> bool {
        !self.clipboard_text.is_empty()
    }

    fn on_resize(&mut self, new_size: Size) {
        self.size = new_size;
    }
}
