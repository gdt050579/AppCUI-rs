use super::super::utils::win32;
use super::super::SystemEventReader;
use super::super::Backend;
use super::input::Input;
use crate::backend::TerminalRestorer;
use crate::backend::utils::win32::constants::*;
use crate::backend::utils::win32::structs::*;
use crate::graphics::*;
use crate::system::Error;
use crate::system::SystemEvent;
use crate::utils::IsWideChar;
use std::sync::mpsc::Sender;

pub struct WindowsConsoleTerminal {
    console: win32::Console,
    restorer: Option<Box<dyn TerminalRestorer>>,
    chars: Vec<CHAR_INFO>,
}

/// Copies a row of the surface into `out` and returns how many `CHAR_INFO` cells it uses.
///
/// A character above `0xFFFF` is stored as a surrogate pair, and the console always draws a pair over two cells.
/// That is one more than the character has on the surface. The extra cell replaces:
/// - for a wide character (most emojis), the next cell. The character covers it, as in the other backends;
/// - for a one-cell character (such as `𝐀`), a blank cell that can be removed without joining two words: one that
///   follows the pair or another blank. Until that blank, the characters are moved to the right.
///
/// The returned value is larger than `row.len()` if the row has no cell left to replace.
pub(super) fn copy_row(row: &[Character], out: &mut [CHAR_INFO]) -> usize {
    let mut pos = 0;
    let mut covered = 0; // cells covered by a wide character
    let mut shifted = 0; // blank cells to remove because of one-cell characters
    let mut after_blank = false; // the last cell looks empty
    for ch in row {
        let mut attr = 0;
        if ch.foreground != Color::Transparent {
            attr = ch.foreground.as_color_index() as u16;
        }
        if ch.background != Color::Transparent {
            attr |= (ch.background.as_color_index() as u16) << 4;
        }
        if ch.flags.contains(CharFlags::Underline) {
            attr |= COMMON_LVB_UNDERSCORE;
        }

        let code = match ch.code as u32 {
            0 => 32,
            code @ 0x0001..=0xD7FF => code as u16,
            code @ 0x10000..=0x10FFFF => {
                // surrogate pair
                let v = code - 0x10000;
                let high = (v / 0x400 + 0xD800) as u16;
                let low = (v % 0x400 + 0xDC00) as u16;
                out[pos] = CHAR_INFO { code: high, attr };
                out[pos + 1] = CHAR_INFO { code: low, attr };
                pos += 2;
                if ch.code.is_wide_char() {
                    covered += 1;
                    after_blank = false;
                } else {
                    shifted += 1;
                    after_blank = true; // the glyph is drawn in the first cell of the pair
                }
                continue;
            }
            // unknown character --> use '?'
            _ => b'?' as u16,
        };
        if covered > 0 {
            covered -= 1;
        } else if (shifted > 0) && (code == 32) && after_blank {
            shifted -= 1;
        } else {
            out[pos] = CHAR_INFO { code, attr };
            pos += 1;
            after_blank = code == 32;
        }
    }
    pos
}

impl WindowsConsoleTerminal {
    // if size is present -> resize
    // if colors are present --> recolor
    // if font is present --> apply font & size

    pub(crate) fn new(builder: &crate::system::InternalBuilder, sender: Sender<SystemEvent>) -> Result<Self, Error> {
        let (console, restorer) = win32::Console::new(builder, false)?;
        let input_console = console.clone();
        let mut term = WindowsConsoleTerminal {
            console,
            restorer: Some(Box::new(restorer)),
            chars: Vec::with_capacity(1024),
        };
        // println!("Start region: {:?}",term.visible_region);
        term.chars.resize(
            (term.console.size().width as usize) * (term.console.size().height as usize) * 2,
            CHAR_INFO { code: 32, attr: 0 },
        );
        // start the event thread
        Input::new(input_console).start(sender);
        // all good - start the sender thread
        Ok(term)
    }
}

impl Backend for WindowsConsoleTerminal {
    fn is_single_threaded(&self) -> bool {
        false
    }
    fn on_resize(&mut self, new_size: Size) {
        let w = new_size.width as usize;
        let h = new_size.height as usize;
        self.chars.resize(w * h * 2, CHAR_INFO { code: 32, attr: 0 });
        self.console.on_resize(new_size);
    }
    fn take_restorer(&mut self) -> Option<Box<dyn TerminalRestorer>> {
        self.restorer.take()
    }
    fn update_screen(&mut self, surface: &Surface) {
        // println!("Update the screen: capacity: {}, size: {:?}, region: {:?}, surface_size: {:?}",self.chars.len(),self.size,self.visible_region,surface.size);
        // safety check --> surface size should be the same as self.width/height size
        if surface.size != self.console.size() {
            panic!("Invalid size !!!");
        }
        // check if allocated space si twice the size (to account for surrogates)
        if self.chars.len() != (self.console.size().width as usize) * (self.console.size().height as usize) * 2 {
            panic!("Invalid size for CHAR_INFO buffer !!!");
        }

        // copy surface into CHAR_INFO, one row at a time
        let mut pos = 0;
        let mut y = 0;
        let mut start_y = 0;
        let w = surface.size.width as usize;
        for row in surface.chars.chunks(w) {
            let used = copy_row(row, &mut self.chars[pos..]);
            pos += used;
            y += 1;
            if used > w {
                // the row is longer than the screen --> write the rows collected so far (the console ignores
                // what is after the right margin) and start the next row from the beginning of the buffer
                let sz = COORD { x: w as i16, y: y - start_y };
                let vis_region = SMALL_RECT {
                    left: self.console.visible_region().left,
                    top: self.console.visible_region().top + start_y,
                    right: self.console.visible_region().right,
                    bottom: self.console.visible_region().top + y - 1,
                };
                unsafe {
                    win32::api::WriteConsoleOutputW(self.console.stdout(), self.chars.as_ptr(), sz, COORD { x: 0, y: 0 }, &vis_region);
                }
                pos = 0;
                start_y = y;
            }
        }
        if start_y == 0 {
            // no surrogates --> write the entire buffer
            let sz = COORD {
                x: self.console.size().width as i16,
                y: self.console.size().height as i16,
            };
            unsafe {
                win32::api::WriteConsoleOutputW(
                    self.console.stdout(),
                    self.chars.as_ptr(),
                    sz,
                    COORD { x: 0, y: 0 },
                    &self.console.visible_region(),
                );
            }
        } else if start_y < y {
            let sz = COORD { x: w as i16, y: y - start_y };
            let vis_region = SMALL_RECT {
                left: self.console.visible_region().left,
                top: self.console.visible_region().top + start_y,
                right: self.console.visible_region().right,
                bottom: self.console.visible_region().top + y - 1,
            };
            unsafe {
                win32::api::WriteConsoleOutputW(self.console.stdout(), self.chars.as_ptr(), sz, COORD { x: 0, y: 0 }, &vis_region);
            }
        }
        // update the cursor
        if surface.cursor.is_visible() {
            let pos = COORD {
                x: (surface.cursor.x as i16) + self.console.visible_region().left,
                y: (surface.cursor.y as i16) + self.console.visible_region().top,
            };
            let info = CONSOLE_CURSOR_INFO { size: 10, visible: TRUE };
            unsafe {
                win32::api::SetConsoleCursorPosition(self.console.stdout(), pos);
                win32::api::SetConsoleCursorInfo(self.console.stdout(), &info);
            }
        } else {
            let info = CONSOLE_CURSOR_INFO { size: 10, visible: FALSE };
            unsafe {
                win32::api::SetConsoleCursorInfo(self.console.stdout(), &info);
            }
        }
    }
    #[inline(always)]
    fn size(&self) -> Size {
        self.console.size()
    }

    fn clipboard_text(&self) -> Option<String> {
        win32::Clipboard::text()
    }

    fn set_clipboard_text(&mut self, text: &str) {
        win32::Clipboard::set_text(text);
    }

    fn has_clipboard_text(&self) -> bool {
        win32::Clipboard::has_text()
    }
}
