use super::super::SystemEvent;
use crate::backend::{utils::{AnsiFlags, AnsiFormatter}, Backend, RestoreReason, TerminalRestorer};
use super::ncursesapi::lib::ncurses_wcwidth;
use super::ncursesapi::externs::*;
use crate::backend::ncurses::ncursesapi::input::Input;
use std::io::Write;
use std::sync::mpsc::Sender;

use crate::graphics::*;
use crate::system::Error;
use crate::backend::SystemEventReader;

use super::ncursesapi;
use copypasta::ClipboardContext;
use copypasta::ClipboardProvider;

#[cfg(target_family = "unix")]
use ncursesapi::constants::mmask_t;

#[cfg(target_family = "unix")]
pub struct NcursesTerminal {
    size: Size,
    win: WINDOW,
    restorer: Option<Box<dyn TerminalRestorer>>,
}

struct NcursesTerminalRestorer;

impl TerminalRestorer for NcursesTerminalRestorer {
    fn restore(self: Box<Self>, reason: RestoreReason) {
        // Read the size before endwin. endwin restores the tty modes saved by initscr
        // (raw, noecho, nonl, keypad). ANSI is written after that, in cooked mode.
        let panic_row = if reason == RestoreReason::Panic {
            let mut rows = 0;
            let mut cols = 0;
            ncursesapi::lib::ncurses_getmaxyx(ncursesapi::lib::ncurses_stdscr(), &mut rows, &mut cols);
            Some(rows.saturating_sub(1))
        } else {
            None
        };
        ncursesapi::lib::ncurses_endwin();
        let mut ansi = AnsiFormatter::new(64, AnsiFlags::None);
        if reason == RestoreReason::Normal {
            ansi.reset_screen();
        }
        ansi.disable_mouse_events();
        if let Some(row) = panic_row {
            // Last visible row. The newline below scrolls the panic text under the desktop.
            ansi.set_cursor_position(0, row);
        }
        ansi.show_cursor();
        ansi.execute();
        if reason == RestoreReason::Panic {
            println!();
        }
    }
}

#[cfg(target_family = "unix")]
impl NcursesTerminal {
    pub(crate) fn new(_builder: &crate::system::InternalBuilder, sender: Sender<SystemEvent>) -> Result<Self, Error> {
        ncursesapi::lib::ncurses_endwin();
        ncursesapi::lib::setlocale(ncursesapi::structs::LcCategory::all, "").unwrap();
        let win = ncursesapi::lib::ncurses_initscr();
        ncursesapi::lib::ncurses_start_color();
        ncursesapi::lib::ncurses_use_default_colors();

        ncursesapi::lib::ncurses_nodelay(win, false);
        ncursesapi::lib::ncurses_keypad(win, true);
        ncursesapi::lib::ncurses_cbreak();
        ncursesapi::lib::ncurses_noecho();
        ncursesapi::lib::ncurses_nonl();
        ncursesapi::lib::ncurses_raw();
        ncursesapi::lib::ncurses_meta(win, true);
        ncursesapi::lib::ncurses_mousemask(
            (ncursesapi::constants::ALL_MOUSE_EVENTS as mmask_t | ncursesapi::constants::REPORT_MOUSE_POSITION as mmask_t) as mmask_t,
            None,
        );
        println!("\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1006h");
        ncursesapi::lib::ncurses_mouseinterval(0);
        ncursesapi::lib::ncurses_set_escdelay(0);

        // set color paires
        for f in 0i16..=15i16 {
            for b in 0i16..=15i16 {
                ncursesapi::lib::ncurses_init_pair(
                    b * 16 + f,
                    NcursesTerminal::color_index(Color::from_value(f as i32).unwrap()),
                    NcursesTerminal::color_index(Color::from_value(b as i32).unwrap()),
                );
            }
        }

        // get the size
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        ncursesapi::lib::ncurses_getmaxyx(win, &mut y, &mut x);

        let mut term = NcursesTerminal {
            size: Size::new(x as u32, y as u32),
            win,
            restorer: None,
        };

        // Start the event thread
        Input::new().start(sender);
        term.restorer = Some(Box::new(NcursesTerminalRestorer));

        Ok(term)
    }

    #[inline(always)]
    #[cfg(target_family = "unix")]
    fn color_index(color: Color) -> i16 {
        match color {
            Color::Black => 0,
            Color::DarkRed => 1,
            Color::DarkGreen => 2,
            Color::Olive => 3,
            Color::DarkBlue => 4,
            Color::Magenta => 5,
            Color::Teal => 6,
            Color::Silver => 7,
            Color::Gray => 8,
            Color::Red => 9,
            Color::Green => 10,
            Color::Yellow => 11,
            Color::Blue => 12,
            Color::Pink => 13,
            Color::Aqua => 14,
            Color::White => 15,
            Color::Transparent => 0,
            #[cfg(feature = "TRUE_COLORS")]
            Color::RGB(r, g, b) => {
                let mut index = 0;
                if r > 64 {
                    index |= 0b100;
                }
                if g > 64 {
                    index |= 0b010;
                }
                if b > 64 {
                    index |= 0b001;
                }
                // 192 (0xc0) should remain like this so that we obtain th Silver
                if r >= 196 || g >= 196 || b >= 196 {
                    index |= 0b1000;
                }
                index
            }
        }
    }
}

#[cfg(target_family = "unix")]
impl Backend for NcursesTerminal {
    fn update_screen(&mut self, surface: &Surface) {
        let mut x = 0;
        let mut y = 0;
        let w: i32 = surface.size.width as i32;
        let mut utf8_buf: [u8; 8] = [0; 8];
        let mut skip_chars = 0;

        for ch in surface.chars.iter() {
            if skip_chars > 0 {
                skip_chars -= 1;
            } else {
                let fc = ch.foreground.as_color_index() as i16;
                let bc = ch.background.as_color_index() as i16;
                let idx = fc + bc * 16;
                ncursesapi::lib::ncurses_wattron(self.win, ncursesapi::lib::ncurses_COLOR_PAIR(idx));

                if ch.flags.contains(CharFlags::Underline) {
                    ncursesapi::lib::ncurses_wattron(self.win, ncursesapi::constants::A_UNDERLINE);
                }

                if ch.flags.contains(CharFlags::Bold) {
                    ncursesapi::lib::ncurses_wattron(self.win, ncursesapi::constants::A_BOLD);
                }

                let _ = ncursesapi::lib::ncurses_mvaddstr(y, x, ch.code.encode_utf8(&mut utf8_buf));

                let cw = ncurses_wcwidth(ch.code).max(1) - 1;
                skip_chars += cw;
            }

            x += 1;
            if x >= w {
                x = 0;
                y += 1;
            }
        }

        if surface.cursor.is_visible() {
            ncursesapi::lib::ncurses_curs_set(ncursesapi::structs::CURSOR_VISIBILITY::CURSOR_VISIBLE);
            ncursesapi::lib::ncurses_wmove(self.win, surface.cursor.y as i32, surface.cursor.x as i32);
        } else {
            ncursesapi::lib::ncurses_curs_set(ncursesapi::structs::CURSOR_VISIBILITY::CURSOR_INVISIBLE);
        }

        ncursesapi::lib::ncurses_wrefresh(self.win);

        let mut sixels = String::new();
        surface.for_each_visible_sixel(|region, data| {
            sixels.push_str(&format!("\x1b[{};{}H", region.y + 1, region.x + 1));
            sixels.push_str(data);
        });
        if !sixels.is_empty() {
            // DECSC/DECRC keep the cursor and attributes where ncurses believes they are
            let mut stdout = std::io::stdout();
            let _ = write!(stdout, "\x1b7{sixels}\x1b8");
            let _ = stdout.flush();
        }
    }

    fn on_resize(&mut self, new_size: Size) {
        self.size = new_size;
    }

    fn size(&self) -> Size {
        self.size
    }

    fn cell_size(&self) -> CellSize {
        crate::backend::termios::get_cell_size()
    }

    fn clipboard_text(&self) -> Option<String> {
        let mut ctx: ClipboardContext = ClipboardContext::new().ok()?;
        ctx.get_contents().ok()
    }

    fn set_clipboard_text(&mut self, text: &str) {
        let mut ctx: ClipboardContext = ClipboardContext::new().unwrap();
        ctx.set_contents(text.to_owned()).unwrap();
    }

    fn has_clipboard_text(&self) -> bool {
        let mut ctx: ClipboardContext = ClipboardContext::new().unwrap();
        ctx.get_contents().is_ok()
    }

    fn is_single_threaded(&self) -> bool {
        false
    }

    fn take_restorer(&mut self) -> Option<Box<dyn TerminalRestorer>> {
        self.restorer.take()
    }
}
