use crate::backend::{ColorPalette, Palette};
use crate::graphics::{CharFlags, Color, Point, Surface};
use crate::utils::IsWideChar;
use std::io::Write;
use EnumBitFlags::EnumBitFlags;

#[derive(Copy, Clone)]
struct AnsiPaletteEntry {
    buf: [u8; 11],
    len: u8,
}
impl AnsiPaletteEntry {
    #[inline(always)]
    fn as_str(&self) -> &str {
        unsafe { std::str::from_utf8_unchecked(&self.buf[..self.len as usize]) }
    }
    fn new(txt: &str) -> Self {
        let len = txt.len().min(11);
        let mut buf: [u8; 11] = [0; 11];
        buf[..len].copy_from_slice(&txt.as_bytes()[..len]);
        Self { buf, len: len as u8 }
    }
    fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        let mut buf: [u8; 11] = [0; 11];
        let v = [r, g, b];
        let mut pos = 0;
        for (index, c) in v.iter().enumerate() {
            let mut value = *c;
            if value > 99 {
                buf[pos] = b'0' + (value / 100);
                value %= 100;
                pos += 1;
                buf[pos] = b'0' + (value / 10);
                value %= 10;
                pos += 1;
            } else if value > 9 {
                buf[pos] = b'0' + (value / 10);
                value %= 10;
                pos += 1;
            }
            buf[pos] = b'0' + value;
            pos += 1;
            if index < 2 {
                buf[pos] = b';';
                pos += 1;
            }
        }
        // "255;255;255" fills all 11 bytes, so there is no room for a trailing NUL.
        Self { buf, len: pos as u8 }
    }
}
#[EnumBitFlags]
pub(crate) enum AnsiFlags {
    Use16ColorSchema = 1,
}

pub(crate) struct AnsiFormatter {
    text: String,
    flags: AnsiFlags,
    palette: [AnsiPaletteEntry; 16],
}

impl AnsiFormatter {
    const APPCUI_TO_ANSI: [u8; 16] = [0, 4, 2, 6, 1, 5, 3, 7, 8, 12, 10, 14, 9, 13, 11, 15];
    pub(crate) fn new(capacity: usize, flags: AnsiFlags) -> Self {
        Self {
            text: String::with_capacity(capacity),
            flags,
            palette: [
                // Black
                AnsiPaletteEntry::new("0;0;0"),
                // DarkBlue
                AnsiPaletteEntry::new("0;0;128"),
                // DarkGreen
                AnsiPaletteEntry::new("0;128;0"),
                // Teal
                AnsiPaletteEntry::new("0;128;128"),
                // DarkRed
                AnsiPaletteEntry::new("128;0;0"),
                // Magenta
                AnsiPaletteEntry::new("128;0;128"),
                // Olive
                AnsiPaletteEntry::new("128;128;0"),
                // Silver
                AnsiPaletteEntry::new("196;196;196"),
                // Gray
                AnsiPaletteEntry::new("128;128;128"),
                // Blue
                AnsiPaletteEntry::new("0;0;255"),
                // Green
                AnsiPaletteEntry::new("0;255;0"),
                // Aqua
                AnsiPaletteEntry::new("0;255;255"),
                // Red
                AnsiPaletteEntry::new("255;0;0"),
                // Pink
                AnsiPaletteEntry::new("255;0;255"),
                // Yellow
                AnsiPaletteEntry::new("255;255;0"),
                // White
                AnsiPaletteEntry::new("255;255;255"),
            ],
        }
    }
    #[inline(always)]
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
    pub(crate) fn clear(&mut self) {
        self.text.clear();
    }
    #[allow(dead_code)]
    pub(crate) fn move_to_next_line(&mut self) {
        self.text.push('\n');
    }
    pub(crate) fn write_char(&mut self, ch: char) {
        if ch < ' ' {
            self.text.push(' ');
        } else {
            self.text.push(ch);
        }
    }
    pub(crate) fn write_string(&mut self, s: &str) {
        self.text.push_str(s);
    }

    #[cfg_attr(windows, allow(dead_code))]
    pub(crate) fn enable_mouse_events(&mut self) {
        self.text.push_str("\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1006h");
    }

    #[cfg_attr(windows, allow(dead_code))]
    pub(crate) fn disable_mouse_events(&mut self) {
        self.text.push_str("\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l");
    }

    #[inline(always)]
    pub(crate) fn reset_screen(&mut self) {
        self.text.push_str("\x1b[0m\x1b[2J\x1b[3J\x1b[H");
    }

    #[inline(always)]
    pub(crate) fn set_palette(&mut self, palette: Palette) {
        match palette {
            Palette::Terminal => {}
            Palette::BuiltIn => self.set_color_palette(ColorPalette::built_in()),
            Palette::Custom(colors) => self.set_color_palette(colors),
        }
    }
    fn set_color_palette(&mut self, palette: ColorPalette) {
        if self.flags.contains_one(AnsiFlags::Use16ColorSchema) {
            let mut buffer: [u8; 10] = [0, 0, b'/', 0, 0, b'/', 0, 0, 0x1b, b'\\'];
            let hex = "0123456789abcdef".as_bytes();
            for (i, color) in palette.colors.iter().enumerate() {
                let idx = Self::APPCUI_TO_ANSI[i];
                self.text.push_str("\x1b]4;");
                self.write_number(idx as i32);
                self.text.push_str(";rgb:");
                buffer[0] = hex[(color.0 / 16) as usize];
                buffer[1] = hex[(color.0 % 16) as usize];
                buffer[3] = hex[(color.1 / 16) as usize];
                buffer[4] = hex[(color.1 % 16) as usize];
                buffer[6] = hex[(color.2 / 16) as usize];
                buffer[7] = hex[(color.2 % 16) as usize];
                self.text.push_str(unsafe { std::str::from_utf8_unchecked(&buffer) });
            }
        } else {
            for (i, color) in palette.colors.iter().enumerate() {
                self.palette[i] = AnsiPaletteEntry::from_rgb(color.0, color.1, color.2);
            }
        }
    }
    pub(crate) fn reset_palette(&mut self) {
        for slot in 0..16 {
            self.text.push_str("\x1b]104;");
            self.write_number(slot);
            self.text.push_str("\x1b\\");
        }
        self.text.push_str("\x1b]104\x1b\\");
    }

    #[inline(always)]
    pub(crate) fn set_foreground_color(&mut self, color: Color) {
        if self.flags.contains_one(AnsiFlags::Use16ColorSchema) {
            self.write_forenground_color_from_scheme(color);
        } else {
            self.text.push_str("\x1b[38;2;");
            self.write_color_as_rgb(color);
            self.text.push('m');
        }
    }
    #[inline(always)]
    pub(crate) fn set_background_color(&mut self, color: Color) {
        if self.flags.contains_one(AnsiFlags::Use16ColorSchema) {
            self.write_background_color_from_scheme(color);
        } else {
            self.text.push_str("\x1b[48;2;");
            self.write_color_as_rgb(color);
            self.text.push('m');
        }
    }
    #[inline(always)]
    pub(crate) fn set_color(&mut self, foreground: Color, background: Color) {
        self.set_foreground_color(foreground);
        self.set_background_color(background);
    }
    pub(crate) fn reset_color(&mut self) {
        self.text.push_str("\x1b[0m");
    }
    pub(crate) fn set_cursor_position(&mut self, x: i32, y: i32) {
        // x,y are 0-based, ANSI cursor position is 1-based
        self.text.push_str("\x1b[");
        self.write_number(y + 1);
        self.text.push(';');
        self.write_number(x + 1);
        self.text.push('H');
    }
    pub(crate) fn update_char_flags(&mut self, flags: CharFlags, old_flags: CharFlags) {
        macro_rules! update_ansi_flag {
            ($flag:ident, $set_value:expr, $reset_value:expr) => {
                if flags.contains_one(CharFlags::$flag) {
                    if !old_flags.contains_one(CharFlags::$flag) {
                        self.text.push_str($set_value);
                    }
                } else {
                    if old_flags.contains_one(CharFlags::$flag) {
                        self.text.push_str($reset_value);
                    }
                }
            };
        }

        update_ansi_flag!(Bold, "\x1b[1m", "\x1b[22m");
        update_ansi_flag!(Italic, "\x1b[3m", "\x1b[23m");
        update_ansi_flag!(Underline, "\x1b[4m", "\x1b[24m");
        update_ansi_flag!(StrikeThrough, "\x1b[9m", "\x1b[29m");
        update_ansi_flag!(DoubleUnderline, "\x1b[21m", "\x1b[24m");
        update_ansi_flag!(DottedUnderline, "\x1b[4:4m", "\x1b[24m");
        update_ansi_flag!(CurlyUnderline, "\x1b[4:3m", "\x1b[24m");
    }
    pub(crate) fn set_char_flags(&mut self, flags: CharFlags) {
        macro_rules! set_ansi_flag {
            ($flag:ident, $set_value:expr, $reset_value:expr) => {
                if flags.contains_one(CharFlags::$flag) {
                    self.text.push_str($set_value);
                } else {
                    self.text.push_str($reset_value);
                }
            };
        }
        set_ansi_flag!(Bold, "\x1b[1m", "\x1b[22m");
        set_ansi_flag!(Italic, "\x1b[3m", "\x1b[23m");
        set_ansi_flag!(Underline, "\x1b[4m", "\x1b[24m");
        set_ansi_flag!(StrikeThrough, "\x1b[9m", "\x1b[29m");
        set_ansi_flag!(DoubleUnderline, "\x1b[21m", "\x1b[24m");
        set_ansi_flag!(DottedUnderline, "\x1b[4:4m", "\x1b[24m");
        set_ansi_flag!(CurlyUnderline, "\x1b[4:3m", "\x1b[24m");
    }
    pub(crate) fn hide_cursor(&mut self) {
        self.text.push_str("\x1b[?25l");
    }
    pub(crate) fn show_cursor(&mut self) {
        self.text.push_str("\x1b[?25h");
    }

    pub(crate) fn render(&mut self, surface: &Surface, offset: Point) {
        // draw characters using ANSI formatter
        self.clear();
        self.reset_color();
        self.hide_cursor();
        let mut x = 0;
        let mut y = 0;
        let w = surface.size.width;
        let h = surface.size.height;
        let start_y = offset.y;
        let mut f = None;
        let mut b = None;
        let mut c_flags = CharFlags::None;
        let chars = &surface.chars;
        while y < h {
            self.set_cursor_position(0, y as i32 + start_y);
            let ofs = y * w;
            while x < w {
                let ch = &chars[(ofs + x) as usize];
                if Some(ch.foreground) != f {
                    self.set_foreground_color(ch.foreground);
                    f = Some(ch.foreground);
                }
                if Some(ch.background) != b {
                    self.set_background_color(ch.background);
                    b = Some(ch.background);
                }
                if ch.flags != c_flags {
                    self.update_char_flags(ch.flags, c_flags);
                    c_flags = ch.flags;
                }
                if ch.code.is_wide_char() {
                    // 1. write two spaces
                    self.write_string("  ");
                    // 2. reposition the cursor
                    self.set_cursor_position(x as i32, y as i32 + start_y);
                    // 3. write the character
                    self.write_char(ch.code);
                    // 4. skip next position and reposition the cursor
                    x += 2;
                    self.set_cursor_position(x as i32, y as i32 + start_y);
                } else {
                    self.write_char(ch.code);
                    x += 1;
                }
            }
            y += 1;
            x = 0;
        }

        self.render_sixel_regions(surface, offset);

        // update the cursor
        if surface.cursor.is_visible() {
            self.set_cursor_position(surface.cursor.x as i32 + offset.x, surface.cursor.y as i32 + offset.y);
            self.show_cursor();
        } else {
            self.hide_cursor();
        }
    }

    fn render_sixel_regions(&mut self, surface: &Surface, offset: Point) {
        surface.for_each_visible_sixel(|region, data| {
            self.set_cursor_position(region.x + offset.x, region.y + offset.y);
            self.text.push_str(data);
        });
    }

    #[inline(always)]
    fn write_forenground_color_from_scheme(&mut self, color: Color) {
        match color {
            Color::Black => self.text.push_str("\x1b[30m"),
            Color::DarkBlue => self.text.push_str("\x1b[34m"),
            Color::DarkGreen => self.text.push_str("\x1b[32m"),
            Color::Teal => self.text.push_str("\x1b[36m"),
            Color::DarkRed => self.text.push_str("\x1b[31m"),
            Color::Magenta => self.text.push_str("\x1b[35m"),
            Color::Olive => self.text.push_str("\x1b[33m"),
            Color::Silver => self.text.push_str("\x1b[37m"),
            Color::Gray => self.text.push_str("\x1b[90m"),
            Color::Blue => self.text.push_str("\x1b[94m"),
            Color::Green => self.text.push_str("\x1b[92m"),
            Color::Aqua => self.text.push_str("\x1b[96m"),
            Color::Red => self.text.push_str("\x1b[91m"),
            Color::Pink => self.text.push_str("\x1b[95m"),
            Color::Yellow => self.text.push_str("\x1b[93m"),
            Color::White => self.text.push_str("\x1b[97m"),
            Color::Transparent => {}
            #[cfg(feature = "TRUE_COLORS")]
            Color::RGB(r, g, b) => {
                self.text.push_str("\x1b[38;2;");
                self.write_number(r as i32);
                self.text.push(';');
                self.write_number(g as i32);
                self.text.push(';');
                self.write_number(b as i32);
                self.text.push('m');
            }
        }
    }

    #[inline(always)]
    fn write_background_color_from_scheme(&mut self, color: Color) {
        match color {
            Color::Black => self.text.push_str("\x1b[40m"),
            Color::DarkBlue => self.text.push_str("\x1b[44m"),
            Color::DarkGreen => self.text.push_str("\x1b[42m"),
            Color::Teal => self.text.push_str("\x1b[46m"),
            Color::DarkRed => self.text.push_str("\x1b[41m"),
            Color::Magenta => self.text.push_str("\x1b[45m"),
            Color::Olive => self.text.push_str("\x1b[43m"),
            Color::Silver => self.text.push_str("\x1b[47m"),
            Color::Gray => self.text.push_str("\x1b[100m"),
            Color::Blue => self.text.push_str("\x1b[104m"),
            Color::Green => self.text.push_str("\x1b[102m"),
            Color::Aqua => self.text.push_str("\x1b[106m"),
            Color::Red => self.text.push_str("\x1b[101m"),
            Color::Pink => self.text.push_str("\x1b[105m"),
            Color::Yellow => self.text.push_str("\x1b[103m"),
            Color::White => self.text.push_str("\x1b[107m"),
            Color::Transparent => {}
            #[cfg(feature = "TRUE_COLORS")]
            Color::RGB(r, g, b) => {
                self.text.push_str("\x1b[48;2;");
                self.write_number(r as i32);
                self.text.push(';');
                self.write_number(g as i32);
                self.text.push(';');
                self.write_number(b as i32);
                self.text.push('m');
            }
        }
    }

    #[inline(always)]
    fn write_color_as_rgb(&mut self, color: Color) {
        match color {
            Color::Black
            | Color::DarkRed
            | Color::DarkGreen
            | Color::Olive
            | Color::DarkBlue
            | Color::Magenta
            | Color::Teal
            | Color::Silver
            | Color::Gray
            | Color::Red
            | Color::Green
            | Color::Yellow
            | Color::Blue
            | Color::Pink
            | Color::Aqua
            | Color::White => self.text.push_str(self.palette[color.as_color_index() as usize].as_str()),
            Color::Transparent => self.text.push_str("0;0;0"),
            #[cfg(feature = "TRUE_COLORS")]
            Color::RGB(r, g, b) => {
                self.write_number(r as i32);
                self.text.push(';');
                self.write_number(g as i32);
                self.text.push(';');
                self.write_number(b as i32);
            }
        }
    }
    fn write_number(&mut self, n: i32) {
        let mut n = n;
        if n < 0 {
            self.text.push('-');
            n = -n;
        }
        let mut buffer = [0u8; 16];
        let mut i = 15;
        loop {
            buffer[i] = (n % 10) as u8 + b'0';
            n /= 10;
            if n == 0 {
                break;
            }
            i -= 1;
        }
        let txt = unsafe { std::str::from_utf8_unchecked(&buffer[i..]) };
        self.text.push_str(txt);
    }

    pub(crate) fn execute(&mut self) {
        // write to stdout
        let _ = std::io::stdout().write_all(self.text.as_bytes());
        let _ = std::io::stdout().flush();
        // clear the text
        self.text.clear();
    }
}
