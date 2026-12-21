use std::str::FromStr;

use appcui_proc_macro::*;

use crate::graphics::BOX_JUNCTION;
use crate::graphics::CharVariant;
use crate::graphics::text_format::TextFormatBuilder;
use crate::graphics::Point;
use crate::graphics::Rect;
use crate::graphics::Size;
use crate::graphics::WrapType;
use crate::prelude::SpecialChar;

use super::CharAttribute;
use super::CharFlags;
use super::Character;
use super::Color;
use super::LineCap;
use super::LineType;
use super::PolyLineFormat;
use super::PolyLineFormatBuilder;
use super::Sprite;
use super::Surface;
use super::SurfaceTester;
use super::TextAlignment;

#[test]
fn check_clear() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('x', Color::White, Color::Black, CharFlags::None));
    //s.print();
    assert_eq!(s.compute_hash(), 0x19B0E1632DAE6325);
}
#[test]
fn check_clear_with_clipping() {
    let mut s = SurfaceTester::new(40, 10);
    s.clear(Character::new('x', Color::White, Color::Black, CharFlags::None));
    //s.print();
    assert_eq!(s.compute_hash(), 0xD82E620861132325);
    s.set_clip(2, 2, 10, 6);
    s.clear(Character::with_char(' '));
    //s.print();
    assert_eq!(s.compute_hash(), 0x4556A89C009CADFD);
    s.set_clip(8, 4, 20, 9);
    s.clear(Character::with_char('.'));
    //s.print();
    assert_eq!(s.compute_hash(), 0xC0F23672210DB085);
    s.reset_clip();
    s.clear(Character::with_char('+'));
    //s.print();
    assert_eq!(s.compute_hash(), 0x6D177D1CC0356225);
}
#[test]
fn check_fill_rect() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.fill_rect(Rect::new(2, 2, 4, 4), Character::new('@', Color::Aqua, Color::Red, CharFlags::Bold));
    //s.print();
    assert_eq!(s.compute_hash(), 0x9E357B7ADEDEB720);
    s.fill_rect(Rect::with_size(4, 1, 10, 2), Character::with_char('X'));
    //s.print();
    assert_eq!(s.compute_hash(), 0xD897421A927A1A1);
}
#[test]
fn check_fill_rect_with() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    let filled = Character::new('#', Color::Aqua, Color::Red, CharFlags::Bold);
    let background = Character::new('.', Color::White, Color::Black, CharFlags::None);
    s.fill_rect_with(Rect::new(2, 1, 5, 3), |p| {
        if (p.x + p.y) % 2 == 0 {
            Some(filled)
        } else {
            None
        }
    });
    for y in 1..=3 {
        for x in 2..=5 {
            let expected = if (x + y) % 2 == 0 { filled } else { background };
            assert_eq!(*s.char(x, y).unwrap(), expected);
        }
    }
    assert_eq!(s.char(1, 1).unwrap().code, '.');
    assert_eq!(s.char(6, 1).unwrap().code, '.');
    assert_eq!(s.char(2, 0).unwrap().code, '.');
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x8EBF2BA63F9B5C21);
}
#[test]
fn check_fill_rect_with_clip_and_origin() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.set_clip(3, 1, 6, 3);
    s.fill_rect_with(Rect::new(0, 0, 10, 4), |p| {
        Some(Character::new(
            if p.x == 4 { 'X' } else { 'O' },
            Color::Yellow,
            Color::Blue,
            CharFlags::None,
        ))
    });
    assert_eq!(cell_code(&s, 2, 1), '.');
    assert_eq!(cell_code(&s, 3, 1), 'O');
    assert_eq!(cell_code(&s, 4, 1), 'X');
    assert_eq!(cell_code(&s, 6, 1), 'O');
    assert_eq!(cell_code(&s, 7, 1), '.');
    assert_eq!(cell_code(&s, 4, 0), '.');
    assert_eq!(cell_code(&s, 4, 4), '.');

    s.reset_clip();
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.set_origin(2, 1);
    s.fill_rect_with(Rect::new(0, 0, 2, 0), |p| {
        Some(Character::with_char(char::from_digit(p.x as u32, 10).unwrap()))
    });
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 2, 1), '0');
    assert_eq!(cell_code(&s, 3, 1), '1');
    assert_eq!(cell_code(&s, 4, 1), '2');
    assert_eq!(cell_code(&s, 2, 0), '.');
}
#[test]
fn check_transform_rect() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.fill_rect(
        Rect::new(2, 1, 6, 3),
        Character::new('X', Color::Yellow, Color::Blue, CharFlags::None),
    );
    s.transform_rect(Rect::new(2, 1, 6, 3), |ch, p| {
        if p.x % 2 == 0 {
            Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
        } else {
            None
        }
    });
    for y in 1..=3 {
        for x in 2..=6 {
            let c = s.char(x, y).unwrap();
            assert_eq!(c.code, 'X');
            assert_eq!(c.background, Color::Blue);
            if x % 2 == 0 {
                assert_eq!(c.foreground, Color::Red);
            } else {
                assert_eq!(c.foreground, Color::Yellow);
            }
        }
    }
    assert_eq!(s.char(1, 1).unwrap().code, '.');
    assert_eq!(s.char(1, 1).unwrap().foreground, Color::White);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x3FCAC4C5107CF9E3);
}
#[test]
fn check_transform_rect_clip_and_origin() {
    let mut s = SurfaceTester::new(20, 5);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.fill_rect(
        Rect::new(0, 0, 19, 4),
        Character::new('A', Color::Yellow, Color::Black, CharFlags::None),
    );
    s.set_clip(3, 1, 6, 3);
    s.transform_rect(Rect::new(0, 0, 19, 4), |ch, p| {
        if p.x == 4 {
            Some(Character::new('X', Color::Red, ch.background, ch.flags))
        } else {
            Some(Character::new('O', Color::Aqua, ch.background, ch.flags))
        }
    });
    assert_eq!(cell_code(&s, 2, 1), 'A');
    assert_eq!(cell_code(&s, 3, 1), 'O');
    assert_eq!(cell_code(&s, 4, 1), 'X');
    assert_eq!(cell_code(&s, 6, 1), 'O');
    assert_eq!(cell_code(&s, 7, 1), 'A');
    assert_eq!(cell_code(&s, 4, 0), 'A');
    assert_eq!(cell_code(&s, 4, 4), 'A');
    s.reset_clip();
    assert_eq!(s.char(2, 1).unwrap().foreground, Color::Yellow);
    assert_eq!(s.char(3, 1).unwrap().foreground, Color::Aqua);
    assert_eq!(s.char(4, 1).unwrap().foreground, Color::Red);

    s.reset_origin();
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.fill_rect(
        Rect::new(2, 1, 4, 1),
        Character::new('A', Color::White, Color::Black, CharFlags::None),
    );
    s.set_origin(2, 1);
    s.transform_rect(Rect::new(0, 0, 2, 0), |ch, p| {
        Some(Character::new(
            char::from_digit(p.x as u32, 10).unwrap(),
            ch.foreground,
            ch.background,
            ch.flags,
        ))
    });
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 2, 1), '0');
    assert_eq!(cell_code(&s, 3, 1), '1');
    assert_eq!(cell_code(&s, 4, 1), '2');
}
#[test]
fn check_draw_rect() {
    let mut s = SurfaceTester::new(40, 10);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_rect(
        Rect::new(2, 2, 10, 4),
        LineType::Single,
        CharAttribute::with_color(Color::Yellow, Color::Blue),
    );
    s.draw_rect(
        Rect::new(12, 1, 18, 5),
        LineType::Double,
        CharAttribute::with_color(Color::White, Color::Green),
    );
    s.draw_rect(
        Rect::new(20, 0, 28, 3),
        LineType::SingleThick,
        CharAttribute::with_color(Color::Aqua, Color::Black),
    );
    s.draw_rect(
        Rect::new(29, 0, 39, 3),
        LineType::Border,
        CharAttribute::with_color(Color::Aqua, Color::Black),
    );
    s.draw_rect(
        Rect::new(20, 4, 30, 8),
        LineType::Ascii,
        CharAttribute::with_color(Color::Green, Color::White),
    );
    s.draw_rect(
        Rect::new(31, 4, 38, 8),
        LineType::AsciiRound,
        CharAttribute::with_color(Color::Green, Color::White),
    );
    s.draw_rect(
        Rect::new(1, 6, 17, 9),
        LineType::SingleRound,
        CharAttribute::with_color(Color::Green, Color::White),
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0xD99DB2F59085FE71);
}

#[test]
fn check_draw_rect_braille() {
    let mut s = SurfaceTester::new(40, 10);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_rect(
        Rect::new(2, 2, 20, 8),
        LineType::Braille,
        CharAttribute::with_color(Color::Yellow, Color::Blue),
    );
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x5672A3C9856D9381);
}

#[test]
fn check_draw_rect_with_size() {
    let mut s = SurfaceTester::new(40, 10);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_rect(Rect::with_size(1, 1, 20, 5), LineType::Double, CharAttribute::default());
    //s.print();
    assert_eq!(s.compute_hash(), 0xB2DEA1E9B27FD8B1);
}

#[test]
fn check_draw_vertical_line() {
    let mut s = SurfaceTester::new(15, 7);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_vertical_line(1, 1, 5, LineType::Single, CharAttribute::default());
    s.draw_vertical_line(3, 1, 5, LineType::Double, CharAttribute::default());
    s.draw_vertical_line(5, 1, 5, LineType::SingleThick, CharAttribute::default());
    s.draw_vertical_line(7, 1, 5, LineType::Border, CharAttribute::default());
    s.draw_vertical_line(9, 1, 5, LineType::Ascii, CharAttribute::default());
    s.draw_vertical_line(11, 1, 5, LineType::AsciiRound, CharAttribute::default());
    s.draw_vertical_line(13, 1, 5, LineType::SingleRound, CharAttribute::default());
    //s.print();
    assert_eq!(s.compute_hash(), 0xBA48710BD060DFAB);
}

#[test]
fn check_draw_vertical_line_with_size() {
    let mut s = SurfaceTester::new(15, 7);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_vertical_line_with_size(1, 1, 5, LineType::Single, CharAttribute::default());
    s.draw_vertical_line_with_size(3, 1, 5, LineType::Double, CharAttribute::default());
    s.draw_vertical_line_with_size(5, 1, 5, LineType::SingleThick, CharAttribute::default());
    s.draw_vertical_line_with_size(7, 1, 5, LineType::Border, CharAttribute::default());
    s.draw_vertical_line_with_size(9, 1, 5, LineType::Ascii, CharAttribute::default());
    s.draw_vertical_line_with_size(11, 1, 5, LineType::AsciiRound, CharAttribute::default());
    s.draw_vertical_line_with_size(13, 1, 5, LineType::SingleRound, CharAttribute::default());
    //s.print();
    assert_eq!(s.compute_hash(), 0xBA48710BD060DFAB);
}

#[test]
fn check_draw_horizontal_line() {
    let mut s = SurfaceTester::new(20, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_horizontal_line(1, 1, 15, LineType::Single, CharAttribute::default());
    s.draw_horizontal_line(1, 3, 15, LineType::Double, CharAttribute::default());
    s.draw_horizontal_line(1, 5, 15, LineType::SingleThick, CharAttribute::default());
    s.draw_horizontal_line(1, 7, 15, LineType::Border, CharAttribute::default());
    s.draw_horizontal_line(1, 9, 15, LineType::Ascii, CharAttribute::default());
    s.draw_horizontal_line(1, 11, 15, LineType::AsciiRound, CharAttribute::default());
    s.draw_horizontal_line(1, 13, 15, LineType::SingleRound, CharAttribute::default());
    //s.print();
    assert_eq!(s.compute_hash(), 0xC8627A5B784CE327);
}

#[test]
fn check_draw_horizontal_line_with_size() {
    let mut s = SurfaceTester::new(20, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    s.draw_horizontal_line_with_size(1, 1, 15, LineType::Single, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 3, 15, LineType::Double, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 5, 15, LineType::SingleThick, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 7, 15, LineType::Border, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 9, 15, LineType::Ascii, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 11, 15, LineType::AsciiRound, CharAttribute::default());
    s.draw_horizontal_line_with_size(1, 13, 15, LineType::SingleRound, CharAttribute::default());
    //s.print();
    assert_eq!(s.compute_hash(), 0xC8627A5B784CE327);
}

#[test]
fn check_cursor() {
    let mut s = SurfaceTester::new(20, 15);
    s.set_cursor(10, 5);
    assert!((s.cursor.x == 10) && (s.cursor.y == 5));
    assert!(s.cursor.is_visible());
    s.hide_cursor();
    assert!(!s.cursor.is_visible());
    s.set_origin(3, 3);
    s.set_cursor(2, 2);
    assert!((s.cursor.x == 5) && (s.cursor.y == 5));
    s.set_cursor(-2, -2);
    assert!((s.cursor.x == 1) && (s.cursor.y == 1));
    s.set_clip(3, 3, 6, 6);
    s.set_cursor(-2, -2);
    assert!(!s.cursor.is_visible());
    s.set_cursor(4, 4);
    assert!(!s.cursor.is_visible());
    s.set_cursor(2, 2);
    assert!((s.cursor.x == 5) && (s.cursor.y == 5));
    assert!(s.cursor.is_visible());
}

#[test]
fn check_draw_surface() {
    let mut s = SurfaceTester::new(20, 15);
    let mut s2 = Surface::new(8, 6);
    s2.clear(Character::new('X', Color::Yellow, Color::Black, CharFlags::None));
    s2.draw_rect(
        Rect::new(0, 0, 7, 5),
        LineType::Double,
        CharAttribute::with_color(Color::White, Color::DarkRed),
    );
    s.draw_surface(2, 2, &s2);
    //s.print();
    assert_eq!(s.compute_hash(), 0x22F426820E128C0D);
    s.draw_surface(-2, -2, &s2);
    //s.print();
    assert_eq!(s.compute_hash(), 0x6D7FD783EB0FC3F0);
    s.clear(Character::with_char('.'));
    s.set_clip(3, 3, 5, 5);
    s.set_origin(3, 3);
    s.draw_surface(0, 0, &s2);
    //s.print();
    assert_eq!(s.compute_hash(), 0x3C4BAE452177CAE0);
    s.draw_surface(-5, -3, &s2);
    //s.print();
    assert_eq!(s.compute_hash(), 0xA18677AAC315ACE5);
    s.reset_clip();
    s.draw_surface(-5, -3, &s2);
    //s.print();
    assert_eq!(s.compute_hash(), 0x3E6031703919C392);
}

#[test]
fn check_draw_surface_with_transform() {
    let mut s = SurfaceTester::new(20, 15);
    let mut s2 = Surface::new(8, 6);
    s2.clear(Character::new('X', Color::Yellow, Color::Black, CharFlags::None));
    s2.draw_rect(
        Rect::new(0, 0, 7, 5),
        LineType::Double,
        CharAttribute::with_color(Color::White, Color::DarkRed),
    );
    s.draw_surface_with_transform(2, 2, &s2, |ch, _| {
        Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
    });
    let interior = s.char(3, 3).unwrap();
    assert_eq!(interior.code, 'X');
    assert_eq!(interior.foreground, Color::Red);
    let border = s.char(2, 2).unwrap();
    assert_eq!(border.foreground, Color::Red);
    assert_eq!(border.background, Color::DarkRed);
    //s.print();
    assert_eq!(s.compute_hash(), 0x1ABE84AFD5C8F01D);
    s.draw_surface_with_transform(-2, -2, &s2, |ch, _| {
        Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
    });
    //s.print();
    //s.print();
    assert_eq!(s.compute_hash(), 0x2BF1E4AC5E721A90);
    s.clear(Character::with_char('.'));
    s.set_clip(3, 3, 5, 5);
    s.set_origin(3, 3);
    s.draw_surface_with_transform(0, 0, &s2, |ch, _| {
        Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
    });
    assert_eq!(cell_code(&s, 2, 2), '.');
    assert_eq!(cell_code(&s, 3, 3), s2.char(0, 0).unwrap().code);
    assert_eq!(s.char(0, 0).unwrap().foreground, Color::Red);
    //s.print();
    assert_eq!(s.compute_hash(), 0x40B1E4E52FF3B910);
    s.draw_surface_with_transform(-5, -3, &s2, |ch, _| {
        Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
    });
    //s.print();
    assert_eq!(s.compute_hash(), 0x1EC7D35E07AB3735);
    s.reset_clip();
    s.draw_surface_with_transform(-5, -3, &s2, |ch, _| {
        Some(Character::new(ch.code, Color::Red, ch.background, ch.flags))
    });
    //s.print();
    assert_eq!(s.compute_hash(), 0x853D1EBF50CB7A77);
}

#[test]
fn check_draw_surface_with_transform_skip_and_source_point() {
    let mut dest = SurfaceTester::new(10, 5);
    dest.clear(Character::with_char('.'));
    let mut src = Surface::new(3, 2);
    src.clear(Character::new('A', Color::Yellow, Color::Black, CharFlags::None));

    dest.draw_surface_with_transform(5, 2, &src, |_, p| {
        Some(Character::with_char(char::from_digit((p.x + p.y * 3) as u32, 10).unwrap()))
    });
    assert_eq!(cell_code(&dest, 5, 2), '0');
    assert_eq!(cell_code(&dest, 6, 2), '1');
    assert_eq!(cell_code(&dest, 7, 2), '2');
    assert_eq!(cell_code(&dest, 5, 3), '3');
    assert_eq!(cell_code(&dest, 6, 3), '4');
    assert_eq!(cell_code(&dest, 7, 3), '5');
    assert_eq!(cell_code(&dest, 4, 2), '.');

    dest.clear(Character::with_char('.'));
    dest.draw_surface_with_transform(1, 1, &src, |ch, p| {
        if p.x == 0 || p.y == 0 {
            None
        } else {
            Some(Character::new('B', ch.foreground, ch.background, ch.flags))
        }
    });
    assert_eq!(cell_code(&dest, 1, 1), '.');
    assert_eq!(cell_code(&dest, 2, 1), '.');
    assert_eq!(cell_code(&dest, 3, 1), '.');
    assert_eq!(cell_code(&dest, 1, 2), '.');
    assert_eq!(cell_code(&dest, 2, 2), 'B');
    assert_eq!(cell_code(&dest, 3, 2), 'B');
    assert_eq!(*dest.char(2, 2).unwrap(), Character::new('B', Color::Yellow, Color::Black, CharFlags::None));

    let before = dest.compute_hash();
    dest.set_clip(5, 0, 4, 2);
    dest.draw_surface_with_transform(1, 1, &src, |ch, _| Some(ch));
    dest.reset_clip();
    assert_eq!(dest.compute_hash(), before);
}

#[test]
fn check_colors() {
    let mut s = SurfaceTester::new(40, 5);
    s.write_char(1, 1, Character::new('A', Color::White, Color::Red, CharFlags::None));
    s.write_char(2, 1, Character::new('A', Color::Red, Color::Black, CharFlags::None));
    s.write_char(3, 1, Character::new('B', Color::Yellow, Color::Blue, CharFlags::None));
    s.write_char(4, 1, Character::new('B', Color::Blue, Color::Yellow, CharFlags::None));
    s.write_char(5, 1, Character::new('C', Color::Yellow, Color::DarkBlue, CharFlags::None));
    s.write_char(6, 1, Character::new('B', Color::Black, Color::Magenta, CharFlags::None));
    s.fill_rect(
        Rect::new(10, 1, 30, 3),
        Character::new(' ', Color::Yellow, Color::DarkBlue, CharFlags::None),
    );
    s.draw_rect(
        Rect::new(10, 1, 30, 3),
        LineType::Double,
        CharAttribute::with_color(Color::White, Color::DarkBlue),
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0xF47F25A9A2342269);
}

#[test]
fn check_write_chars_with_clip() {
    let mut s = SurfaceTester::new(40, 10);
    s.clear(Character::with_char('.'));
    s.set_clip(5, 1, 7, 1);
    s.clear(Character::with_char('X'));
    // 3 X-es should be drawn (for column 5,6 and 7)
    assert_eq!(s.compute_hash(), 0x8A59C7F9CC510193);
    // 1 - not shown, 2 not shown, - outside the clip
    // 3 shown (column 5), 4 shown (column 6), 5 shown (column 7), 
    // the rest a renot shown - outside the clip
    s.write_chars(3, 1, &chars_from_str("1234567890"));
    // s.print(false);
    assert_eq!(s.compute_hash(), 0xB284C0F2A6405F79);
}

#[test]
fn check_write_string_single_line() {
    let mut s = SurfaceTester::new(40, 10);
    s.write_string(1, 1, "text", CharAttribute::with_color(Color::White, Color::DarkRed), false);
    s.set_clip(6, 1, 10, 1);
    s.set_origin(6, 1);
    s.write_string(0, 0, "A longer text", CharAttribute::with_color(Color::White, Color::DarkRed), false);
    s.reset_clip();
    s.write_string(0, 2, "A longer text", CharAttribute::with_color(Color::White, Color::DarkBlue), false);
    s.set_clip(6, 4, 10, 4);
    s.set_origin(6, 4);
    s.write_string(-2, 0, "A longer text", CharAttribute::with_color(Color::White, Color::Magenta), false);
    //s.print();
    assert_eq!(s.compute_hash(), 0x8D311DA4D1D1666E);
}

#[test]
fn check_write_string_multi_line() {
    let mut s = SurfaceTester::new(40, 10);
    s.write_string(
        1,
        1,
        "Hello, world\nThis is a multi-line\nString",
        CharAttribute::with_color(Color::White, Color::DarkRed),
        true,
    );
    s.set_clip(10, 3, 20, 4);
    s.write_string(
        9,
        3,
        "Hello, world\nThis is a multi-line\nString",
        CharAttribute::with_color(Color::White, Color::DarkGreen),
        true,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0xFD638AC7F26D347A);
}

fn chars_from_str(s: &str) -> Vec<Character> {
    s.chars().map(Character::with_char).collect::<Vec<_>>()
}
fn cell_code(surface: &SurfaceTester, x: u32, y: u32) -> char {
    let w = surface.size().width as usize;
    surface.chars[(x as usize) + (y as usize) * w].code
}

#[test]
fn check_write_chars_clip_not_visible_noop() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    let before = s.compute_hash();
    s.set_clip(5, 0, 4, 2); // invisible clip (left > right)
    s.write_chars(0, 0, &chars_from_str("ABCDE"));
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_write_chars_y_outside_clip_noop() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    let before = s.compute_hash();
    s.write_chars(0, -1, &chars_from_str("ABCDE"));
    s.write_chars(0, 3, &chars_from_str("ABCDE"));
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_write_chars_left_after_clip_right_noop() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    let before = s.compute_hash();
    s.write_chars(10, 1, &chars_from_str("A"));
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_write_chars_right_before_clip_left_noop() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    s.set_clip(3, 0, 9, 2);
    let before = s.compute_hash();
    s.write_chars(-5, 1, &chars_from_str("AB"));
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_write_chars_partial_left_clipping() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    s.set_clip(3, 0, 9, 2);
    s.write_chars(1, 1, &chars_from_str("ABCDE")); // left=1, right=6 -> draws from C at x=3..5
    assert_eq!(cell_code(&s, 2, 1), '.');
    assert_eq!(cell_code(&s, 3, 1), 'C');
    assert_eq!(cell_code(&s, 4, 1), 'D');
    assert_eq!(cell_code(&s, 5, 1), 'E');
    assert_eq!(cell_code(&s, 6, 1), '.');
}

#[test]
fn check_write_chars_partial_right_clipping() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    s.set_clip(3, 0, 9, 2);
    s.write_chars(7, 1, &chars_from_str("ABCDE")); // left=7, right=12 -> draws A,B at x=7..8
    assert_eq!(cell_code(&s, 6, 1), '.');
    assert_eq!(cell_code(&s, 7, 1), 'A');
    assert_eq!(cell_code(&s, 8, 1), 'B');
    assert_eq!(cell_code(&s, 9, 1), 'C');
}

#[test]
fn check_write_chars_with_origin_offset() {
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    s.set_origin(2, 1);
    s.write_chars(0, 0, &chars_from_str("XYZ"));
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 2, 1), 'X');
    assert_eq!(cell_code(&s, 3, 1), 'Y');
    assert_eq!(cell_code(&s, 4, 1), 'Z');
}

#[test]
fn check_write_chars_at_clip_right_edge_draws_nothing() {
    // `write_chars` computes `end_x = min(clip.right, right)` where `clip.right` is inclusive in other APIs.
    // When `left == clip.right` and `len == 1`, this results in `start_x >= end_x` -> no draw.
    let mut s = SurfaceTester::new(10, 3);
    s.clear(Character::with_char('.'));
    let before = s.compute_hash();
    s.write_chars(9, 1, &chars_from_str("A"));
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_resize() {
    let mut s = SurfaceTester::new(40, 10);
    s.write_string(
        1,
        1,
        "Hello, world\nThis is a multi-line\nString",
        CharAttribute::with_color(Color::White, Color::DarkRed),
        true,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0xB015E3D08D4D238B);
    s.resize(Size::new(20, 5));
    assert_eq!(s.size(), Size::new(20, 5));
    s.write_string(
        1,
        1,
        "Hello, world\nThis is a multi-line\nString",
        CharAttribute::with_color(Color::White, Color::DarkRed),
        true,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0x5CA6952034D223D2);
    s.resize(Size::new(100, 30));
    s.write_string(
        1,
        1,
        "Hello, world\nThis is a multi-line\nString",
        CharAttribute::with_color(Color::White, Color::DarkRed),
        true,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0x9891C34A4738FD0B);
}

#[test]
fn check_write_text_single_line_simple() {
    let mut s = SurfaceTester::new(60, 7);
    s.draw_vertical_line(30, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    let format = TextFormatBuilder::new()
        .position(30, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .build();
    s.write_text("Left Align at 30", &format);
    let format = TextFormatBuilder::new()
        .position(30, 3)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkGreen))
        .align(TextAlignment::Center)
        .build();
    s.write_text("Centered! at 30", &format);
    let format = TextFormatBuilder::new()
        .position(30, 5)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkBlue))
        .align(TextAlignment::Right)
        .build();
    s.write_text("Right align ends at 30", &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x8DFA95B692742714);
}

#[test]
fn check_write_text_single_line_width() {
    let mut s = SurfaceTester::new(60, 7);
    s.draw_vertical_line(30, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    let format = TextFormatBuilder::new()
        .position(30, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::SingleLineWrap(6))
        .build();
    s.write_text("123456xxxxxxx", &format);
    let format = TextFormatBuilder::new()
        .position(30, 3)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkGreen))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::SingleLineWrap(6))
        .build();
    s.write_text("----123456----", &format);
    let format = TextFormatBuilder::new()
        .position(30, 5)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkBlue))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::SingleLineWrap(6))
        .build();
    s.write_text("--------------------123456", &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0xC503745C2440B5F6);
}
#[test]
fn check_write_text_single_line_hot_key() {
    let mut s = SurfaceTester::new(60, 7);
    s.draw_vertical_line(30, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));

    let format = TextFormatBuilder::new()
        .position(30, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .hotkey(CharAttribute::with_color(Color::Black, Color::Yellow), 4)
        .build();
    s.write_text("HotKey is 'E'", &format);
    let format = TextFormatBuilder::new()
        .position(30, 3)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkGreen))
        .align(TextAlignment::Center)
        .hotkey(CharAttribute::with_color(Color::Black, Color::Yellow), 0)
        .build();
    s.write_text("Centered (hotkey='C')", &format);
    let format = TextFormatBuilder::new()
        .position(30, 5)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkBlue))
        .align(TextAlignment::Right)
        .hotkey(CharAttribute::with_color(Color::Black, Color::Yellow), 20)
        .build();
    s.write_text("Right align ends at 30", &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x19AE9890D9B9E3AF);
}

#[test]
fn check_write_text_multi_line_no_wrap() {
    let mut s = SurfaceTester::new(80, 7);
    s.draw_vertical_line(2, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(40, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(78, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    //let mut format = TextFormat::multi_line(2, 1, CharAttribute::with_color(Color::Yellow, Color::DarkRed), TextAlignment::Left);
    let mut format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::MultiLine)
        .build();
    s.write_text("This is a\nmulti-line text\nwith 4 lines\nall left-aligned !", &format);
    format.set_align(TextAlignment::Center);
    format.set_position(40, 1);
    s.write_text("This is a\nmulti-line text\nwith 5 lines\n\nall centered !", &format);
    format.set_align(TextAlignment::Right);
    format.set_position(78, 1);
    s.write_text("This is a\nmulti-line text\n\nwith 6 lines\n\nall alligned to the right", &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x5CA9237E8FF59BAF);
}

#[test]
fn check_write_text_multi_line_no_wrap_hot_key() {
    let mut s = SurfaceTester::new(80, 7);
    s.draw_vertical_line(2, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(40, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(78, 0, 7, LineType::Double, CharAttribute::with_fore_color(Color::White));
    let format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkBlue))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::MultiLine)
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 11)
        .build();
    s.write_text(
        "This is a\nmulti-line text\nwith 5 lines\nall left-aligned !\nand with hot key 'u'",
        &format,
    );
    let format = TextFormatBuilder::new()
        .position(40, 1)
        .attribute(CharAttribute::with_color(Color::White, Color::Gray))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::MultiLine)
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 26)
        .build();
    s.write_text(
        "This is a\nmulti-line text\nwith 5 lines\nall centered at y=40\nand with hot key 'w'",
        &format,
    );
    let format = TextFormatBuilder::new()
        .position(78, 1)
        .attribute(CharAttribute::with_color(Color::White, Color::DarkGreen))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::MultiLine)
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 75)
        .build();
    s.write_text(
        "This is a\nmulti-line text\nwith 6 lines\naligned to right\n\nand with hot key 'x'",
        &format,
    );

    //s.print();
    assert_eq!(s.compute_hash(), 0xCED1C065F1F2053B);
}

#[test]
fn check_write_text_multi_line_character_wrap() {
    let mut s = SurfaceTester::new(80, 10);
    let txt = "This is a line that will be wrapped on multiple lines on a given character width";
    s.draw_vertical_line(2, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(40, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(78, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));

    let format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::CharacterWrap(10))
        .build();

    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(40, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::CharacterWrap(30))
        .build();

    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(78, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::CharacterWrap(7))
        .build();

    s.write_text(txt, &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x5C5090CB807A653);
}

#[test]
fn check_write_text_multi_line_character_wrap_new_lines() {
    let mut s = SurfaceTester::new(80, 10);
    let txt = "This is a line\nthat will be wrapped on multiple lines\non a\ngiven character width";
    s.draw_vertical_line(2, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(40, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(78, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    let format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::CharacterWrap(10))
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(40, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::CharacterWrap(30))
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(78, 1)
        .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkRed))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::CharacterWrap(7))
        .build();
    s.write_text(txt, &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0xB7A3A6A4DED903CC);
}

#[test]
fn check_write_text_multi_line_character_wrap_new_lines_hotkey() {
    let mut s = SurfaceTester::new(80, 10);
    s.draw_vertical_line(2, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(40, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    s.draw_vertical_line(78, 0, 10, LineType::Double, CharAttribute::with_fore_color(Color::White));
    let format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::CharacterWrap(10))
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 17)
        .build();
    s.write_text("This is a line\nthat will be wrapped on multiple lines\n\nHot key is 'a'", &format);

    let format = TextFormatBuilder::new()
        .position(40, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::CharacterWrap(30))
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 28)
        .build();
    s.write_text("This is a line\nthat will be wrapped on multiple lines\n\nHot key is 'w'", &format);

    let format = TextFormatBuilder::new()
        .position(78, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::CharacterWrap(15))
        .hotkey(CharAttribute::with_color(Color::Yellow, Color::DarkRed), 67)
        .build();
    s.write_text("This is a line\nthat will be wrapped on multiple lines\n\nHot key is 'x'", &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x3CE81721E1BB64FA);
}

fn print_word_wrapped(txt: &str, width: u32, height: u32, hotkey_pos: usize) -> SurfaceTester {
    let mut s = SurfaceTester::new(width, height);
    s.write_string(0, 0, "Hotkey is: ", CharAttribute::with_color(Color::Yellow, Color::Red), false);
    let ch = txt.chars().nth(hotkey_pos).unwrap();
    s.write_char(12, 0, Character::new(ch, Color::White, Color::DarkBlue, CharFlags::None));

    let mut print = |x: i32, w: u16| {
        let format = TextFormatBuilder::new()
            .position(x, 1)
            .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
            .align(TextAlignment::Left)
            .wrap_type(WrapType::WordWrap(w))
            .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), hotkey_pos as u32)
            .build();
        s.write_text(txt, &format);
    };

    print(2, 10);
    print(14, 11);
    print(27, 12);
    print(41, 13);
    print(56, 14);
    print(72, 6);
    print(80, 3);
    print(85, 1);

    s
}
#[test]
fn check_write_text_multi_line_word_wrap_1() {
    let s = print_word_wrapped(
        "This is     a line that       will be wrapped    on multiple lines on a given long-character width",
        90,
        20,
        16,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0x4F03DE6BBFE0E049);
}
#[test]
fn check_write_text_multi_line_word_wrap_2() {
    let s = print_word_wrapped("+abc+ 123456789   1+2+3+4+5+6+7+8 abc123=+-*123abc", 90, 20, 12);
    //s.print();
    assert_eq!(s.compute_hash(), 0xB123507C204CAE78);
}
#[test]
fn check_write_text_multi_line_word_wrap_3() {
    let s = print_word_wrapped("Hello world, from\nRust\n\ncode\n 1. one\n 2. two\n 3. a really long line", 90, 20, 18);
    //s.print();
    assert_eq!(s.compute_hash(), 0x6FBCFB162D486AEE);
}

#[test]
fn check_write_text_multi_line_word_wrap_4() {
    let s = print_word_wrapped("Hello world, from\nRust\n\ncode\n 1. one\n 2. two\n 3. a really long line", 90, 20, 42);
    //s.print();
    assert_eq!(s.compute_hash(), 0x1C1D4F88EB2DFAEB);
}

#[test]
fn check_write_text_multi_line_word_wrap_aligned() {
    let txt = "This is     a line that       will be wrapped    on multiple lines on a given long-character width";
    let mut s = SurfaceTester::new(90, 15);
    s.write_string(0, 0, "Hotkey is: ", CharAttribute::with_color(Color::Yellow, Color::Red), false);
    let ch = txt.chars().nth(16).unwrap();
    s.write_char(12, 0, Character::new(ch, Color::White, Color::DarkBlue, CharFlags::None));

    let format = TextFormatBuilder::new()
        .position(2, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Left)
        .wrap_type(WrapType::WordWrap(12))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(45, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Center)
        .wrap_type(WrapType::WordWrap(20))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(88, 1)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .align(TextAlignment::Right)
        .wrap_type(WrapType::WordWrap(15))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0x70526C060A7E28C6);
}

#[test]
fn check_write_text_multi_line_word_wrap_aligned_v2() {
    let txt = "This is     a line that       will be wrapped    on multiple lines on a given long-character width";
    let mut s = SurfaceTester::new(100, 15);
    s.set_origin(2, 2);
    s.write_string(0, 0, "Hotkey is: ", CharAttribute::with_color(Color::Yellow, Color::Red), false);
    let ch = txt.chars().nth(16).unwrap();
    s.write_char(12, 0, Character::new(ch, Color::White, Color::DarkBlue, CharFlags::None));

    let format = TextFormatBuilder::new()
        .position(2, 1)
        .align(TextAlignment::Left)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .wrap_type(WrapType::WordWrap(12))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(45, 1)
        .align(TextAlignment::Center)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .wrap_type(WrapType::WordWrap(20))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    let format = TextFormatBuilder::new()
        .position(88, 1)
        .align(TextAlignment::Right)
        .attribute(CharAttribute::with_color(Color::Black, Color::Silver))
        .wrap_type(WrapType::WordWrap(15))
        .hotkey(CharAttribute::with_color(Color::White, Color::DarkGreen), 16)
        .build();
    s.write_text(txt, &format);

    //s.print();
    assert_eq!(s.compute_hash(), 0xB7682D58B284C726);
}

#[test]
fn check_point() {
    let p = Point::default();
    assert_eq!(p.x, 0);
    assert_eq!(p.y, 0);
    let p = Point::new(1, 2);
    assert_eq!(p.x, 1);
    assert_eq!(p.y, 2);
}

#[test]
fn check_rect_new() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 2);
    assert_eq!(r.right(), 3);
    assert_eq!(r.bottom(), 4);
    assert_eq!(r.width(), 3);
    assert_eq!(r.height(), 3);
    assert_eq!(r.center_x(), 2);
    assert_eq!(r.center_y(), 3);

    let r = Rect::new(3, 4, 1, 2);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 2);
    assert_eq!(r.right(), 3);
    assert_eq!(r.bottom(), 4);
    assert_eq!(r.width(), 3);
    assert_eq!(r.height(), 3);
    let r = Rect::new(1, 1, 1, 1);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 1);
    assert_eq!(r.right(), 1);
    assert_eq!(r.bottom(), 1);
    assert_eq!(r.width(), 1);
    assert_eq!(r.height(), 1);
    let r = Rect::new(1, 1, 9, 1);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 1);
    assert_eq!(r.right(), 9);
    assert_eq!(r.bottom(), 1);
    assert_eq!(r.width(), 9);
    assert_eq!(r.height(), 1);
}

#[test]
fn check_rect_with_size() {
    let r = Rect::with_size(1, 2, 5, 8);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 2);
    assert_eq!(r.right(), 5);
    assert_eq!(r.bottom(), 9);
    assert_eq!(r.width(), 5);
    assert_eq!(r.height(), 8);
    let r = Rect::with_size(1, 2, 0, 0);
    assert_eq!(r.left(), 1);
    assert_eq!(r.top(), 2);
    assert_eq!(r.right(), 1);
    assert_eq!(r.bottom(), 2);
    assert_eq!(r.width(), 1);
    assert_eq!(r.height(), 1);
}
#[test]
fn check_rect_with_alignment() {
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::TopLeft);
    assert_eq!(r.left(), 10);
    assert_eq!(r.top(), 10);
    assert_eq!(r.right(), 13);
    assert_eq!(r.bottom(), 15);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::Top);
    assert_eq!(r.left(), 8);
    assert_eq!(r.top(), 10);
    assert_eq!(r.right(), 11);
    assert_eq!(r.bottom(), 15);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::TopRight);
    assert_eq!(r.left(), 7);
    assert_eq!(r.top(), 10);
    assert_eq!(r.right(), 10);
    assert_eq!(r.bottom(), 15);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::Right);
    assert_eq!(r.left(), 7);
    assert_eq!(r.top(), 7);
    assert_eq!(r.right(), 10);
    assert_eq!(r.bottom(), 12);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::BottomRight);
    assert_eq!(r.left(), 7);
    assert_eq!(r.top(), 5);
    assert_eq!(r.right(), 10);
    assert_eq!(r.bottom(), 10);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::Bottom);
    assert_eq!(r.left(), 8);
    assert_eq!(r.top(), 5);
    assert_eq!(r.right(), 11);
    assert_eq!(r.bottom(), 10);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::BottomLeft);
    assert_eq!(r.left(), 10);
    assert_eq!(r.top(), 5);
    assert_eq!(r.right(), 13);
    assert_eq!(r.bottom(), 10);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::Left);
    assert_eq!(r.left(), 10);
    assert_eq!(r.top(), 7);
    assert_eq!(r.right(), 13);
    assert_eq!(r.bottom(), 12);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
    let r = Rect::with_alignment(10, 10, 4, 6, crate::graphics::rect::RectAlignment::Center);
    assert_eq!(r.left(), 8);
    assert_eq!(r.top(), 7);
    assert_eq!(r.right(), 11);
    assert_eq!(r.bottom(), 12);
    assert_eq!(r.width(), 4);
    assert_eq!(r.height(), 6);
}

#[test]
fn check_char_macro() {
    assert_eq!(char!("X,Red,Green"), Character::new('X', Color::Red, Color::Green, CharFlags::None));
    assert_eq!(char!("'+',white,pinK"), Character::new('+', Color::White, Color::Pink, CharFlags::None));
    assert_eq!(char!("A,g,r"), Character::new('A', Color::Green, Color::Red, CharFlags::None));
    assert_eq!(
        char!("'!',back=dr"),
        Character::new('!', Color::Transparent, Color::DarkRed, CharFlags::None)
    );
    assert_eq!(char!("'',fore=w"), Character::new(0, Color::White, Color::Transparent, CharFlags::None));
    assert_eq!(
        char!("char=X,fore=Olive,back=Aqua"),
        Character::new('X', Color::Olive, Color::Aqua, CharFlags::None)
    );
    assert_eq!(char!("B"), Character::new('B', Color::Transparent, Color::Transparent, CharFlags::None));
    assert_eq!(
        char!("B,attr=Bold"),
        Character::new('B', Color::Transparent, Color::Transparent, CharFlags::Bold)
    );
    assert_eq!(
        char!("X,attr=Italic+Bold"),
        Character::new('X', Color::Transparent, Color::Transparent, CharFlags::Bold | CharFlags::Italic)
    );
    assert_eq!(
        char!("Y,attr=[Italic,Underline]"),
        Character::new('Y', Color::Transparent, Color::Transparent, CharFlags::Underline | CharFlags::Italic)
    );
    assert_eq!(
        char!("code=41"),
        Character::new('A', Color::Transparent, Color::Transparent, CharFlags::None)
    );
    assert_eq!(char!("->"), Character::with_char(SpecialChar::ArrowRight));
    assert_eq!(char!("<->"), Character::with_char(SpecialChar::ArrowLeftRight));
    assert_eq!(char!("<-"), Character::with_char(SpecialChar::ArrowLeft));
    assert_eq!(char!("'=='"), Character::with_char(SpecialChar::BoxHorizontalDoubleLine));
    assert_eq!(char!("||"), Character::with_char(SpecialChar::BoxVerticalDoubleLine));
    assert_eq!(char!("|_"), Character::with_char(SpecialChar::BoxBottomLeftCornerSingleLine));
    assert_eq!(char!("_|"), Character::with_char(SpecialChar::BoxBottomRightCornerSingleLine));
}

#[cfg(feature = "TRUE_COLORS")]
#[test]
fn check_char_macro_true_colors() {
    assert_eq!(
        char!("X,#FF0000,#00FF00"),
        Character::new('X', Color::RGB(255, 0, 0), Color::RGB(0, 255, 0), CharFlags::None)
    );
    assert_eq!(
        char!("X,#F00,#0F0"),
        Character::new('X', Color::RGB(255, 0, 0), Color::RGB(0, 255, 0), CharFlags::None)
    );
    assert_eq!(
        char!("X,#abc,#ABC"),
        Character::new('X', Color::RGB(170, 187, 204), Color::RGB(170, 187, 204), CharFlags::None)
    );
    assert_eq!(
        char!("X,fore=#1A2B3C,back=#80FF00"),
        Character::new('X', Color::RGB(26, 43, 60), Color::RGB(128, 255, 0), CharFlags::None)
    );
    assert_eq!(
        char!("A,'rgb(255,128,0)',black"),
        Character::new('A', Color::RGB(255, 128, 0), Color::Black, CharFlags::None)
    );
    assert_eq!(
        char!("A,fore='RGB(10, 20, 30)',back='rgb( 1 , 2 , 3 )'"),
        Character::new('A', Color::RGB(10, 20, 30), Color::RGB(1, 2, 3), CharFlags::None)
    );
    assert_eq!(
        char!("B,#fff,'rgb(0,0,0)'"),
        Character::new('B', Color::RGB(255, 255, 255), Color::RGB(0, 0, 0), CharFlags::None)
    );
}

#[cfg(feature = "TRUE_COLORS")]
#[test]
fn check_charattr_macro_true_colors() {
    assert_eq!(
        charattr!("#FF8800,#112233"),
        CharAttribute::new(Color::RGB(255, 136, 0), Color::RGB(17, 34, 51), CharFlags::None)
    );
    assert_eq!(
        charattr!("#abc,#ABC"),
        CharAttribute::new(Color::RGB(170, 187, 204), Color::RGB(170, 187, 204), CharFlags::None)
    );
    assert_eq!(
        charattr!("'rgb(9,8,7)',#0F0"),
        CharAttribute::new(Color::RGB(9, 8, 7), Color::RGB(0, 255, 0), CharFlags::None)
    );
    assert_eq!(
        charattr!("fore='rgb(255, 0, 128)',back=#00F"),
        CharAttribute::new(Color::RGB(255, 0, 128), Color::RGB(0, 0, 255), CharFlags::None)
    );
}

#[test]
fn check_charattr_macro() {
    assert_eq!(charattr!("Red,Green"), CharAttribute::new(Color::Red, Color::Green, CharFlags::None));
    assert_eq!(charattr!("white,pinK"), CharAttribute::new(Color::White, Color::Pink, CharFlags::None));
    assert_eq!(charattr!("g,r"), CharAttribute::new(Color::Green, Color::Red, CharFlags::None));
    assert_eq!(charattr!("g"), CharAttribute::new(Color::Green, Color::Transparent, CharFlags::None));
    assert_eq!(
        charattr!("g,attr: Bold+Italic"),
        CharAttribute::new(Color::Green, Color::Transparent, CharFlags::Bold | CharFlags::Italic)
    );
    assert_eq!(
        charattr!("?,r,attr: Bold+Italic"),
        CharAttribute::new(Color::Transparent, Color::Red, CharFlags::Bold | CharFlags::Italic)
    );
    assert_eq!(
        charattr!("?,r,attr: Bold+Italic+StrikeThrough"),
        CharAttribute::new(
            Color::Transparent,
            Color::Red,
            CharFlags::Bold | CharFlags::Italic | CharFlags::StrikeThrough
        )
    );
    assert_eq!(
        charattr!("?,r,attr: Bold+DoubleUnderline+StrikeThrough"),
        CharAttribute::new(
            Color::Transparent,
            Color::Red,
            CharFlags::Bold | CharFlags::DoubleUnderline | CharFlags::StrikeThrough
        )
    );
    assert_eq!(
        charattr!("?,r,attr: Bold+CurlyUnderline+StrikeThrough"),
        CharAttribute::new(
            Color::Transparent,
            Color::Red,
            CharFlags::Bold | CharFlags::CurlyUnderline | CharFlags::StrikeThrough
        )
    );
    assert_eq!(
        charattr!("aqua,pink,attr: Bold+DottedUnderline+StrikeThrough"),
        CharAttribute::new(
            Color::Aqua,
            Color::Pink,
            CharFlags::Bold | CharFlags::DottedUnderline | CharFlags::StrikeThrough
        )
    );
}

#[test]
fn check_size_reduce_by() {
    let s = Size::new(100, 100);
    let s = s.reduce_by(10);
    assert_eq!(s, Size::new(90, 90));
    let s = s.reduce_by(91);
    assert_eq!(s, Size::new(0, 0));
}

#[test]
fn check_create_charattributi() {
    let a = CharAttribute::new(Color::Red, Color::Green, CharFlags::Bold);
    assert_eq!(a.foreground, Color::Red);
    assert_eq!(a.background, Color::Green);
    assert_eq!(a.flags, CharFlags::Bold);

    let a = CharAttribute::with_color(Color::Blue, Color::White);
    assert_eq!(a.foreground, Color::Blue);
    assert_eq!(a.background, Color::White);
    assert_eq!(a.flags, CharFlags::None);

    let a = CharAttribute::with_fore_color(Color::Pink);
    assert_eq!(a.foreground, Color::Pink);
    assert_eq!(a.background, Color::Transparent);
    assert_eq!(a.flags, CharFlags::None);

    let a = CharAttribute::with_back_color(Color::DarkRed);
    assert_eq!(a.foreground, Color::Transparent);
    assert_eq!(a.background, Color::DarkRed);
    assert_eq!(a.flags, CharFlags::None);
}

#[test]
fn check_surface_read_char() {
    let mut s = SurfaceTester::new(10, 10);
    s.write_char(3, 3, char!("A,Red,Green,flags: Bold"));
    s.write_char(30, 30, char!("A,Red,Green,flags: Bold"));
    let c = s.char(3, 3);
    assert!(c.is_some());
    let c = c.unwrap();
    assert_eq!(c.code, 'A');
    assert_eq!(c.foreground, Color::Red);
    assert_eq!(c.background, Color::Green);
    assert_eq!(c.flags, CharFlags::Bold);

    assert_eq!(s.char(11, 11), None);
}

#[test]
fn check_fill_vertical_line_with_size() {
    let mut s = SurfaceTester::new(10, 10);
    s.fill_vertical_line_with_size(1, 1, 5, char!("A,Red,Green"));
    s.fill_vertical_line_with_size(3, 3, 5, char!("B,Red,Green"));
    s.fill_vertical_line_with_size(5, 5, 5, char!("C,Red,Green"));
    s.fill_vertical_line_with_size(7, 7, 5, char!("D,Red,Green"));
    s.fill_vertical_line_with_size(0, 0, 0, char!("E,Red,Green"));
    //s.print();
    assert_eq!(s.compute_hash(), 0xEACCDD8CC9B5BDE9);
}

#[test]
fn check_write_ascii_multi_line() {
    let mut s = SurfaceTester::new(10, 10);
    s.write_ascii(
        1,
        1,
        b"Hello \nWorld!\nfrom\nRust",
        CharAttribute::with_color(Color::White, Color::Black),
        true,
    );
    //s.print();
    assert_eq!(s.compute_hash(), 0xDE250FB0D21B6412);
}

#[test]
fn check_serialization_to_buffer() {
    let mut s = Surface::new(5, 2);
    s.write_string(0, 0, "Hello", CharAttribute::with_color(Color::White, Color::DarkRed), false);
    s.write_string(0, 1, "World", CharAttribute::new(Color::Green, Color::DarkRed, CharFlags::Bold), false);
    let mut buffer = Vec::new();
    s.serialize_to_buffer(&mut buffer);
    const RESULT: [u8; 92] = [
        // Magic
        83, 82, 70, // Version
        1,  // Width and Height
        5, 0, 0, 0, 2, 0, 0, 0, // Character data
        72, 0, 0, 0, 0, 0, 15, 4, 101, 0, 0, 0, 0, 0, 15, 4, 108, 0, 0, 0, 0, 0, 15, 4, 108, 0, 0, 0, 0, 0, 15, 4, 111, 0, 0, 0, 0, 0, 15, 4, 87, 0,
        0, 0, 1, 0, 10, 4, 111, 0, 0, 0, 1, 0, 10, 4, 114, 0, 0, 0, 1, 0, 10, 4, 108, 0, 0, 0, 1, 0, 10, 4, 100, 0, 0, 0, 1, 0, 10, 4,
    ];
    assert_eq!(buffer, RESULT);
}

#[test]
fn check_deserialization_from_buffer() {
    const BUFFER: [u8; 92] = [
        // Magic
        83, 82, 70, // Version
        1,  // Width and Height
        5, 0, 0, 0, 2, 0, 0, 0, // Character data
        72, 0, 0, 0, 0, 0, 15, 4, 101, 0, 0, 0, 0, 0, 15, 4, 108, 0, 0, 0, 0, 0, 15, 4, 108, 0, 0, 0, 0, 0, 15, 4, 111, 0, 0, 0, 0, 0, 15, 4, 87, 0,
        0, 0, 1, 0, 10, 4, 111, 0, 0, 0, 1, 0, 10, 4, 114, 0, 0, 0, 1, 0, 10, 4, 108, 0, 0, 0, 1, 0, 10, 4, 100, 0, 0, 0, 1, 0, 10, 4,
    ];
    let s = Surface::from_buffer(&BUFFER).unwrap();
    assert_eq!(*s.char(0, 0).unwrap(), char!("H,w,dr"));
    assert_eq!(*s.char(1, 0).unwrap(), char!("e,w,dr"));
    assert_eq!(*s.char(2, 0).unwrap(), char!("l,w,dr"));
    assert_eq!(*s.char(3, 0).unwrap(), char!("l,w,dr"));
    assert_eq!(*s.char(4, 0).unwrap(), char!("o,w,dr"));
    assert_eq!(*s.char(0, 1).unwrap(), char!("W,green,dr,flags: Bold"));
    assert_eq!(*s.char(1, 1).unwrap(), char!("o,green,dr,flags: Bold"));
    assert_eq!(*s.char(2, 1).unwrap(), char!("r,green,dr,flags: Bold"));
    assert_eq!(*s.char(3, 1).unwrap(), char!("l,green,dr,flags: Bold"));
    assert_eq!(*s.char(4, 1).unwrap(), char!("d,green,dr,flags: Bold"));
    assert_eq!(s.size(), Size::new(5, 2));
}

#[test]
fn check_deserialize_color() {
    assert_eq!(Surface::deserialize_color(&[0u8]), Some((Color::Black, 1)));
    assert_eq!(Surface::deserialize_color(&[1u8]), Some((Color::DarkBlue, 1)));
    assert_eq!(Surface::deserialize_color(&[2u8]), Some((Color::DarkGreen, 1)));
    assert_eq!(Surface::deserialize_color(&[3u8]), Some((Color::Teal, 1)));
    assert_eq!(Surface::deserialize_color(&[4u8]), Some((Color::DarkRed, 1)));
    assert_eq!(Surface::deserialize_color(&[5u8]), Some((Color::Magenta, 1)));
    assert_eq!(Surface::deserialize_color(&[6u8]), Some((Color::Olive, 1)));
    assert_eq!(Surface::deserialize_color(&[7u8]), Some((Color::Silver, 1)));
    assert_eq!(Surface::deserialize_color(&[8u8]), Some((Color::Gray, 1)));
    assert_eq!(Surface::deserialize_color(&[9u8]), Some((Color::Blue, 1)));
    assert_eq!(Surface::deserialize_color(&[10u8]), Some((Color::Green, 1)));
    assert_eq!(Surface::deserialize_color(&[11u8]), Some((Color::Aqua, 1)));
    assert_eq!(Surface::deserialize_color(&[12u8]), Some((Color::Red, 1)));
    assert_eq!(Surface::deserialize_color(&[13u8]), Some((Color::Pink, 1)));
    assert_eq!(Surface::deserialize_color(&[14u8]), Some((Color::Yellow, 1)));
    assert_eq!(Surface::deserialize_color(&[15u8]), Some((Color::White, 1)));
    assert_eq!(Surface::deserialize_color(&[16u8]), Some((Color::Transparent, 1)));

    let res = Surface::deserialize_color(&[17u8, 0, 1, 2]);
    assert!(res.is_some());
    assert!(res.unwrap().1 == 4);

    // not 4 elements
    assert!(Surface::deserialize_color(&[17u8]).is_none());

    let mut buf: [u8; 1] = [0];
    for i in 18..=255u8 {
        buf[0] = i;
        assert!(Surface::deserialize_color(&buf).is_none());
    }
}

#[test]
fn check_rect_contains() {
    let r = Rect::new(1, 2, 3, 4);
    assert!(r.contains(Point::new(1, 2)));
    assert!(r.contains(Point::new(2, 3)));
    assert!(r.contains(Point::new(3, 4)));
    assert!(r.contains(Point::new(1, 4)));
    assert!(r.contains(Point::new(3, 2)));
    assert!(!r.contains(Point::new(0, 2)));
    assert!(!r.contains(Point::new(4, 2)));
}

#[test]
fn check_rect_inflate_width() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.inflate_width(1, 1, 1, 1);
    assert_eq!(r, Rect::new(0, 1, 4, 5));
    let mut r = Rect::new(1, 2, 3, 4);
    r.inflate_width(-1, -1, -1, -1);
    assert_eq!(r, Rect::new(2, 3, 2, 3));
    r.inflate_width(-1, -1, -1, -1);
    assert_eq!(r, Rect::new(2, 3, 2, 3));
    r.inflate_width(-1, -1, -1, -1);
    assert_eq!(r, Rect::new(2, 3, 2, 3));
}

#[test]
fn check_rect_top_left() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.top_left(), Point::new(1, 2));
}

#[test]
fn check_rect_top_right() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.top_right(), Point::new(3, 2));
}

#[test]
fn check_rect_bottom_right() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.bottom_right(), Point::new(3, 4));
}

#[test]
fn check_rect_bottom_left() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.bottom_left(), Point::new(1, 4));
}

#[test]
fn check_rect_center() {
    let r = Rect::new(1, 1, 5, 5);
    assert_eq!(r.center(), Point::new(3, 3));
}

#[test]
fn check_rect_set_bottom() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.set_bottom(10, true);
    assert_eq!(r, Rect::new(1, 8, 3, 10));
    r.set_bottom(20, false);
    assert_eq!(r, Rect::new(1, 8, 3, 20));
    r.set_bottom(0, false);
    assert_eq!(r, Rect::new(1, 8, 3, 20)); // notthing happens
}

#[test]
fn check_rect_set_right() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.set_right(10, true);
    assert_eq!(r, Rect::new(8, 2, 10, 4));
    r.set_right(20, false);
    assert_eq!(r, Rect::new(8, 2, 20, 4));
    r.set_right(0, false);
    assert_eq!(r, Rect::new(8, 2, 20, 4)); // notthing happens
}

#[test]
fn check_rect_set_top() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.set_top(0, true);
    assert_eq!(r, Rect::new(1, 0, 3, 2));
    r.set_top(-5, false);
    assert_eq!(r, Rect::new(1, -5, 3, 2));
    r.set_top(10, false);
    assert_eq!(r, Rect::new(1, -5, 3, 2)); // notthing happens
}

#[test]
fn check_rect_set_left() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.set_left(0, true);
    assert_eq!(r, Rect::new(0, 2, 2, 4));
    r.set_left(-5, false);
    assert_eq!(r, Rect::new(-5, 2, 2, 4));
    r.set_left(10, false);
    assert_eq!(r, Rect::new(-5, 2, 2, 4)); // notthing happens
}

#[test]
fn check_rect_add_asign() {
    let mut r = Rect::new(1, 2, 3, 4);
    r += (10, 20);
    assert_eq!(r, Rect::new(11, 22, 13, 24));
}

#[test]
fn check_rect_add() {
    let r = Rect::new(1, 2, 3, 4);
    let r2 = r + (10, 20);
    assert_eq!(r2, Rect::new(11, 22, 13, 24));
}

#[test]
fn check_rect_translate() {
    let mut r = Rect::new(1, 2, 3, 4);
    r.translate(10, 20);
    assert_eq!(r, Rect::new(11, 22, 13, 24));
}

#[test]
fn check_rect_size() {
    let r = Rect::new(1, 2, 3, 4);
    assert_eq!(r.size(), Size::new(3, 3));
}

#[test]
fn check_rect_contains_rect() {
    let r1 = Rect::new(1, 2, 5, 6);
    let r2 = Rect::new(2, 3, 4, 5);
    let r3 = Rect::new(0, 0, 4, 5);
    assert!(r1.contains_rect(r2));
    assert!(!r1.contains_rect(r3));
}

#[test]
fn check_color_contrast() {
    assert_eq!(Color::Black.contrast_color(), Color::White);
    assert_eq!(Color::White.contrast_color(), Color::Black);
    assert_eq!(Color::Red.contrast_color(), Color::White);
    assert_eq!(Color::Green.contrast_color(), Color::Black);
    assert_eq!(Color::Blue.contrast_color(), Color::White);
    assert_eq!(Color::Yellow.contrast_color(), Color::Black);
    assert_eq!(Color::Magenta.contrast_color(), Color::White);
    assert_eq!(Color::Aqua.contrast_color(), Color::Black);
    assert_eq!(Color::Gray.contrast_color(), Color::White);
    assert_eq!(Color::Silver.contrast_color(), Color::Black);
    assert_eq!(Color::Transparent.contrast_color(), Color::Transparent);
    assert_eq!(Color::DarkRed.contrast_color(), Color::White);
    assert_eq!(Color::DarkGreen.contrast_color(), Color::White);
    assert_eq!(Color::DarkBlue.contrast_color(), Color::White);
    assert_eq!(Color::Transparent.contrast_color(), Color::Transparent);
    #[cfg(feature = "TRUE_COLORS")]
    {
        assert_eq!(Color::RGB(1, 1, 1).contrast_color(), Color::White);
        assert_eq!(Color::RGB(254, 254, 254).contrast_color(), Color::Black);
    }
}

#[test]
fn check_color_inverse() {
    assert_eq!(Color::Black.inverse_color(), Color::White);
    assert_eq!(Color::DarkBlue.inverse_color(), Color::Yellow);
    assert_eq!(Color::DarkGreen.inverse_color(), Color::Pink);
    assert_eq!(Color::Teal.inverse_color(), Color::Red);
    assert_eq!(Color::DarkRed.inverse_color(), Color::Aqua);
    assert_eq!(Color::Magenta.inverse_color(), Color::Green);
    assert_eq!(Color::Olive.inverse_color(), Color::Blue);
    assert_eq!(Color::Silver.inverse_color(), Color::Gray);
    assert_eq!(Color::Gray.inverse_color(), Color::Silver);
    assert_eq!(Color::Blue.inverse_color(), Color::Olive);
    assert_eq!(Color::Green.inverse_color(), Color::Magenta);
    assert_eq!(Color::Aqua.inverse_color(), Color::DarkRed);
    assert_eq!(Color::Red.inverse_color(), Color::Teal);
    assert_eq!(Color::Pink.inverse_color(), Color::DarkGreen);
    assert_eq!(Color::Yellow.inverse_color(), Color::DarkBlue);
    assert_eq!(Color::White.inverse_color(), Color::Black);
    assert_eq!(Color::Transparent.inverse_color(), Color::Transparent);
    #[cfg(feature = "TRUE_COLORS")]
    {
        assert_eq!(Color::RGB(1, 1, 1).inverse_color(), Color::RGB(254, 254, 254));
        assert_eq!(Color::RGB(254, 254, 254).inverse_color(), Color::RGB(1, 1, 1));
    }
}

#[test]
fn check_color_as_color_index() {
    assert_eq!(Color::Black.as_color_index(), 0);
    assert_eq!(Color::DarkBlue.as_color_index(), 1);
    assert_eq!(Color::DarkGreen.as_color_index(), 2);
    assert_eq!(Color::Teal.as_color_index(), 3);
    assert_eq!(Color::DarkRed.as_color_index(), 4);
    assert_eq!(Color::Magenta.as_color_index(), 5);
    assert_eq!(Color::Olive.as_color_index(), 6);
    assert_eq!(Color::Silver.as_color_index(), 7);
    assert_eq!(Color::Gray.as_color_index(), 8);
    assert_eq!(Color::Blue.as_color_index(), 9);
    assert_eq!(Color::Green.as_color_index(), 10);
    assert_eq!(Color::Aqua.as_color_index(), 11);
    assert_eq!(Color::Red.as_color_index(), 12);
    assert_eq!(Color::Pink.as_color_index(), 13);
    assert_eq!(Color::Yellow.as_color_index(), 14);
    assert_eq!(Color::White.as_color_index(), 15);
    assert_eq!(Color::Transparent.as_color_index(), 16);
    #[cfg(feature = "TRUE_COLORS")]
    {
        // Channels at 64 do not set a bit. 65 does. 195 stays dark. 196 sets the bright bit.
        assert_eq!(Color::RGB(0, 0, 0).as_color_index(), 0);
        assert_eq!(Color::RGB(64, 64, 64).as_color_index(), 0);
        assert_eq!(Color::RGB(65, 0, 0).as_color_index(), 0b0100);
        assert_eq!(Color::RGB(0, 65, 0).as_color_index(), 0b0010);
        assert_eq!(Color::RGB(0, 0, 65).as_color_index(), 0b0001);
        assert_eq!(Color::RGB(65, 65, 0).as_color_index(), 0b0110);
        assert_eq!(Color::RGB(65, 0, 65).as_color_index(), 0b0101);
        assert_eq!(Color::RGB(0, 65, 65).as_color_index(), 0b0011);
        assert_eq!(Color::RGB(65, 65, 65).as_color_index(), 0b0111);
        assert_eq!(Color::RGB(195, 195, 195).as_color_index(), 0b0111);
        assert_eq!(Color::RGB(196, 0, 0).as_color_index(), 0b1100);
        assert_eq!(Color::RGB(0, 196, 0).as_color_index(), 0b1010);
        assert_eq!(Color::RGB(0, 0, 196).as_color_index(), 0b1001);
        assert_eq!(Color::RGB(196, 196, 196).as_color_index(), 0b1111);
        assert_eq!(Color::RGB(255, 255, 255).as_color_index(), 0b1111);
    }
}

#[test]
fn check_color_to_rgb() {
    assert_eq!(Color::Black.to_rgb(), Some((0, 0, 0)));
    assert_eq!(Color::DarkBlue.to_rgb(), Some((0, 0, 128)));
    assert_eq!(Color::DarkGreen.to_rgb(), Some((0, 128, 0)));
    assert_eq!(Color::Teal.to_rgb(), Some((0, 128, 128)));
    assert_eq!(Color::DarkRed.to_rgb(), Some((128, 0, 0)));
    assert_eq!(Color::Magenta.to_rgb(), Some((128, 0, 128)));
    assert_eq!(Color::Olive.to_rgb(), Some((128, 128, 0)));
    assert_eq!(Color::Silver.to_rgb(), Some((192, 192, 192)));
    assert_eq!(Color::Gray.to_rgb(), Some((128, 128, 128)));
    assert_eq!(Color::Blue.to_rgb(), Some((0, 0, 255)));
    assert_eq!(Color::Green.to_rgb(), Some((0, 255, 0)));
    assert_eq!(Color::Aqua.to_rgb(), Some((0, 255, 255)));
    assert_eq!(Color::Red.to_rgb(), Some((255, 0, 0)));
    assert_eq!(Color::Pink.to_rgb(), Some((255, 0, 255)));
    assert_eq!(Color::Yellow.to_rgb(), Some((255, 255, 0)));
    assert_eq!(Color::White.to_rgb(), Some((255, 255, 255)));
    assert_eq!(Color::Transparent.to_rgb(), None);
    #[cfg(feature = "TRUE_COLORS")]
    {
        assert_eq!(Color::RGB(0, 0, 0).to_rgb(), Some((0, 0, 0)));
        assert_eq!(Color::RGB(255, 128, 0).to_rgb(), Some((255, 128, 0)));
        assert_eq!(Color::RGB(1, 2, 3).to_rgb(), Some((1, 2, 3)));
        assert_eq!(Color::RGB(255, 255, 255).to_rgb(), Some((255, 255, 255)));
    }
}

#[test]
fn check_color_as_rgb() {
    // Without TRUE_COLORS every color returns None. With it, only Color::RGB yields a triple.
    assert_eq!(Color::Black.as_rgb(), None);
    assert_eq!(Color::DarkBlue.as_rgb(), None);
    assert_eq!(Color::DarkGreen.as_rgb(), None);
    assert_eq!(Color::Teal.as_rgb(), None);
    assert_eq!(Color::DarkRed.as_rgb(), None);
    assert_eq!(Color::Magenta.as_rgb(), None);
    assert_eq!(Color::Olive.as_rgb(), None);
    assert_eq!(Color::Silver.as_rgb(), None);
    assert_eq!(Color::Gray.as_rgb(), None);
    assert_eq!(Color::Blue.as_rgb(), None);
    assert_eq!(Color::Green.as_rgb(), None);
    assert_eq!(Color::Aqua.as_rgb(), None);
    assert_eq!(Color::Red.as_rgb(), None);
    assert_eq!(Color::Pink.as_rgb(), None);
    assert_eq!(Color::Yellow.as_rgb(), None);
    assert_eq!(Color::White.as_rgb(), None);
    assert_eq!(Color::Transparent.as_rgb(), None);
    #[cfg(feature = "TRUE_COLORS")]
    {
        assert_eq!(Color::RGB(0, 0, 0).as_rgb(), Some((0, 0, 0)));
        assert_eq!(Color::RGB(255, 128, 0).as_rgb(), Some((255, 128, 0)));
        assert_eq!(Color::RGB(1, 2, 3).as_rgb(), Some((1, 2, 3)));
        assert_eq!(Color::RGB(255, 255, 255).as_rgb(), Some((255, 255, 255)));
    }
}

#[test]
fn check_draw_line_boxes() {
    let mut s = SurfaceTester::new(60, 25);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    let attr = charattr!("w,black");
    s.draw_line(1, 1, 20, 10, LineType::Single, attr);
    s.draw_line(22, 10, 42, 1, LineType::Double, attr);
    s.draw_line(20, 12, 1, 21, LineType::SingleRound, attr);
    s.draw_line(42, 21, 22, 12, LineType::SingleThick, attr);
    let ch_start = Character::with_color(Color::Yellow, Color::Red);
    let ch_end = Character::with_color(Color::Yellow, Color::Blue);
    s.write_char(1, 1, ch_start);
    s.write_char(20, 10, ch_end);
    s.write_char(22, 10, ch_start);
    s.write_char(42, 1, ch_end);
    s.write_char(20, 12, ch_start);
    s.write_char(1, 21, ch_end);
    s.write_char(42, 21, ch_start);
    s.write_char(22, 12, ch_end);

    s.draw_line(21, 1, 21, 22, LineType::Single, attr);
    s.draw_line(41, 11, 1, 11, LineType::Double, attr);
    s.write_char(21, 1, ch_start);
    s.write_char(21, 22, ch_end);
    s.write_char(41, 11, ch_start);
    s.write_char(1, 11, ch_end);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x2188169A7786E648);
}

#[test]
fn check_draw_line_blocks() {
    let mut s = SurfaceTester::new(60, 25);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    let attr = charattr!("w,black");
    s.draw_line(1, 1, 19, 9, LineType::Border, attr);
    s.draw_line(23, 9, 42, 1, LineType::Border, attr);
    s.draw_line(19, 13, 1, 21, LineType::Border, attr);
    s.draw_line(42, 21, 23, 13, LineType::Border, attr);
    let ch_start = Character::with_color(Color::Yellow, Color::Red);
    let ch_end = Character::with_color(Color::Yellow, Color::Blue);
    s.write_char(1, 1, ch_start);
    s.write_char(19, 9, ch_end);
    s.write_char(23, 9, ch_start);
    s.write_char(42, 1, ch_end);
    s.write_char(19, 13, ch_start);
    s.write_char(1, 21, ch_end);
    s.write_char(42, 21, ch_start);
    s.write_char(23, 13, ch_end);

    s.draw_line(21, 1, 21, 22, LineType::Border, attr);
    s.draw_line(41, 11, 1, 11, LineType::Border, attr);
    s.write_char(21, 1, ch_start);
    s.write_char(21, 22, ch_end);
    s.write_char(41, 11, ch_start);
    s.write_char(1, 11, ch_end);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x7C79142A4ED38F51);
}

#[test]
fn check_draw_line_braille() {
    let mut s = SurfaceTester::new(60, 25);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    let attr = charattr!("w,black");
    s.draw_line(1, 1, 20, 10, LineType::Braille, attr);
    s.draw_line(22, 10, 42, 1, LineType::Braille, attr);
    s.draw_line(20, 12, 1, 21, LineType::Braille, attr);
    s.draw_line(42, 21, 22, 12, LineType::Braille, attr);
    let ch_start = Character::with_color(Color::Yellow, Color::Red);
    let ch_end = Character::with_color(Color::Yellow, Color::Blue);
    s.write_char(1, 1, ch_start);
    s.write_char(20, 10, ch_end);
    s.write_char(22, 10, ch_start);
    s.write_char(42, 1, ch_end);
    s.write_char(20, 12, ch_start);
    s.write_char(1, 21, ch_end);
    s.write_char(42, 21, ch_start);
    s.write_char(22, 12, ch_end);

    s.draw_line(21, 1, 21, 22, LineType::Braille, attr);
    s.draw_line(41, 11, 1, 11, LineType::Braille, attr);
    s.write_char(21, 1, ch_start);
    s.write_char(21, 22, ch_end);
    s.write_char(41, 11, ch_start);
    s.write_char(1, 11, ch_end);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x6204FB4E8E698A89);
}

#[test]
fn check_draw_line_ascii() {
    let mut s = SurfaceTester::new(60, 25);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    let attr = charattr!("w,black");
    s.draw_line(1, 1, 20, 10, LineType::Ascii, attr);
    s.draw_line(22, 10, 42, 1, LineType::Ascii, attr);
    s.draw_line(20, 12, 1, 21, LineType::AsciiRound, attr);
    s.draw_line(42, 21, 22, 12, LineType::AsciiRound, attr);
    let ch_start = Character::with_color(Color::Yellow, Color::Red);
    let ch_end = Character::with_color(Color::Yellow, Color::Blue);
    s.write_char(1, 1, ch_start);
    s.write_char(20, 10, ch_end);
    s.write_char(22, 10, ch_start);
    s.write_char(42, 1, ch_end);
    s.write_char(20, 12, ch_start);
    s.write_char(1, 21, ch_end);
    s.write_char(42, 21, ch_start);
    s.write_char(22, 12, ch_end);

    s.draw_line(45, 1, 45 + 10, 1 + 10, LineType::Ascii, attr);
    s.draw_line(45 + 10, 12, 45, 12 + 10, LineType::AsciiRound, attr);

    s.draw_line(21, 1, 21, 22, LineType::Ascii, attr);
    s.draw_line(41, 11, 1, 11, LineType::AsciiRound, attr);
    s.write_char(21, 1, ch_start);
    s.write_char(21, 22, ch_end);
    s.write_char(41, 11, ch_start);
    s.write_char(1, 11, ch_end);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0xE598FF78A1290EE3);
}

#[test]
fn check_fill_line() {
    let mut s = SurfaceTester::new(60, 25);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    let ch = Character::new(SpecialChar::Block25, Color::White, Color::Black, CharFlags::None);
    s.fill_line(1, 1, 20, 10, ch);
    s.fill_line(22, 10, 42, 1, ch);
    s.fill_line(20, 12, 1, 21, ch);
    s.fill_line(42, 21, 22, 12, ch);
    let ch_start = Character::with_color(Color::Yellow, Color::Red);
    let ch_end = Character::with_color(Color::Yellow, Color::Blue);
    s.write_char(1, 1, ch_start);
    s.write_char(20, 10, ch_end);
    s.write_char(22, 10, ch_start);
    s.write_char(42, 1, ch_end);
    s.write_char(20, 12, ch_start);
    s.write_char(1, 21, ch_end);
    s.write_char(42, 21, ch_start);
    s.write_char(22, 12, ch_end);

    let ch = Character::new(SpecialChar::BlockCentered, Color::White, Color::Black, CharFlags::None);

    s.fill_line(21, 1, 21, 22, ch);
    s.fill_line(41, 11, 1, 11, ch);
    s.write_char(21, 1, ch_start);
    s.write_char(21, 22, ch_end);
    s.write_char(41, 11, ch_start);
    s.write_char(1, 11, ch_end);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x953846DA8B6047F5);
}

#[test]
fn check_draw_line_small_angle_horizontal() {
    let mut s = SurfaceTester::new(42, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    // horizontal
    s.draw_line(1, 1, 40, 2, LineType::Single, CharAttribute::default());
    s.draw_line(40, 3, 1, 4, LineType::Single, CharAttribute::default());
    s.draw_line(1, 10, 40, 9, LineType::Single, CharAttribute::default());
    s.draw_line(40, 11, 1, 12, LineType::Single, CharAttribute::default());
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xAB7ED1ACC5674F55);
}

#[test]
fn check_draw_line_small_angle_vertical() {
    let mut s = SurfaceTester::new(42, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    // vertical
    s.draw_line(1, 1, 2, 15, LineType::Single, CharAttribute::default());
    s.draw_line(3, 15, 4, 1, LineType::Single, CharAttribute::default());
    s.draw_line(10, 15, 9, 1, LineType::Single, CharAttribute::default());
    s.draw_line(20, 1, 19, 15, LineType::Single, CharAttribute::default());
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x574FC9BE130E402D);
}

#[test]
fn check_draw_line_diagonal() {
    let mut s = SurfaceTester::new(42, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    // vertical
    s.draw_line(1, 1, 15, 15, LineType::Single, CharAttribute::default());
    s.draw_line(20, 15, 6, 1, LineType::Single, CharAttribute::default());
    s.draw_line(22, 15, 36, 1, LineType::Single, CharAttribute::default());
    s.draw_line(40, 1, 26, 15, LineType::Single, CharAttribute::default());
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x6684ABF675F12691);
}

#[test]
fn check_draw_line_small_angle() {
    let mut s = SurfaceTester::new(42, 15);
    s.clear(Character::new(' ', Color::White, Color::Black, CharFlags::None));
    // horizontal
    s.draw_line(1, 1, 40, 2, LineType::Single, CharAttribute::default());
    s.draw_line(40, 3, 1, 4, LineType::Single, CharAttribute::default());
    // vertical
    s.draw_line(1, 5, 2, 15, LineType::Single, CharAttribute::default());
    s.draw_line(5, 5, 4, 15, LineType::Single, CharAttribute::default());
    // diagonal (small - 2 chars)
    s.draw_line(8, 7, 9, 8, LineType::Single, CharAttribute::default());
    s.draw_line(8, 12, 9, 11, LineType::Single, CharAttribute::default());
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xF13389F6E5923425);
}

#[test]
fn check_size_from_str() {
    assert_eq!(Size::from_str("10x20"), Ok(Size::new(10, 20)));
    assert_eq!(Size::from_str("5x7"), Ok(Size::new(5, 7)));
    assert_eq!(Size::from_str("100x200"), Ok(Size::new(100, 200)));
    assert_eq!(Size::from_str("15X25"), Ok(Size::new(15, 25)));
    assert_eq!(Size::from_str("3X9"), Ok(Size::new(3, 9)));
    assert_eq!(Size::from_str("500X600"), Ok(Size::new(500, 600)));
    assert_eq!(Size::from_str("8,12"), Ok(Size::new(8, 12)));
    assert_eq!(Size::from_str("25,30"), Ok(Size::new(25, 30)));
    assert_eq!(Size::from_str("999,888"), Ok(Size::new(999, 888)));
    assert_eq!(Size::from_str("   10x20   "), Ok(Size::new(10, 20)));
    assert_eq!(Size::from_str("   10x20"), Ok(Size::new(10, 20)));
    assert_eq!(Size::from_str("\t15X25\t"), Ok(Size::new(15, 25)));
    assert_eq!(Size::from_str("  8,12  "), Ok(Size::new(8, 12)));
    assert_eq!(Size::from_str("1234   x4321   "), Ok(Size::new(1234, 4321)));
    assert_eq!(Size::from_str("1234x   4321   "), Ok(Size::new(1234, 4321)));
    assert_eq!(Size::from_str("1234   x   4321"), Ok(Size::new(1234, 4321)));
    assert_eq!(Size::from_str("50\tX\t75"), Ok(Size::new(50, 75)));
    assert_eq!(Size::from_str("100 , 200"), Ok(Size::new(100, 200)));
    assert_eq!(Size::from_str("300\t,\t400"), Ok(Size::new(300, 400)));
    assert_eq!(Size::from_str("1234x4321   "), Ok(Size::new(1234, 4321)));
    assert_eq!(Size::from_str("9999X8888"), Ok(Size::new(9999, 8888)));
    assert_eq!(Size::from_str("7777,6666"), Ok(Size::new(7777, 6666)));
    assert_eq!(Size::from_str("1x2"), Ok(Size::new(1, 2)));
    assert_eq!(Size::from_str("3X4"), Ok(Size::new(3, 4)));
    assert_eq!(Size::from_str("5,6"), Ok(Size::new(5, 6)));
    assert_eq!(Size::from_str("  \t 42x84  \t "), Ok(Size::new(42, 84)));
    assert_eq!(Size::from_str("\t\t150X300\t\t"), Ok(Size::new(150, 300)));
    assert_eq!(Size::from_str("  200 , 400  "), Ok(Size::new(200, 400)));
    assert_eq!(Size::from_str("65535x32767"), Ok(Size::new(65535, 32767)));
    assert_eq!(Size::from_str("10000X20000"), Ok(Size::new(10000, 20000)));
    assert_eq!(Size::from_str("50000,60000"), Ok(Size::new(50000, 60000)));
    assert_eq!(Size::from_str("  0  , 0  "), Ok(Size::new(0, 0)));
    assert_eq!(Size::from_str("0x0"), Ok(Size::new(0, 0)));
    assert_eq!(Size::from_str("  0  , 1  "), Ok(Size::new(0, 1)));
    assert_eq!(Size::from_str("0x1"), Ok(Size::new(0, 1)));
    assert_eq!(Size::from_str("  1  , 0  "), Ok(Size::new(1, 0)));
    assert_eq!(Size::from_str("1x0"), Ok(Size::new(1, 0)));
}

#[test]
fn check_size_display() {
    assert_eq!(format!("{}", Size::new(10, 20)), "10 x 20");
    assert_eq!(format!("{}", Size::new(5, 7)), "5 x 7");
    assert_eq!(format!("{}", Size::new(0, 0)), "0 x 0");
    assert_eq!(format!("{}", Size::new(1, 0)), "1 x 0");
    assert_eq!(format!("{}", Size::new(0, 99)), "0 x 99");
    assert_eq!(format!("{}", Size::new(65535, 32767)), "65535 x 32767");
}

#[test]
fn check_size_display_round_trip_via_from_str() {
    let sizes = [
        Size::new(10, 20),
        Size::new(5, 7),
        Size::new(0, 0),
        Size::new(1, 0),
        Size::new(0, 1),
        Size::new(1234, 4321),
        Size::new(65535, 32767),
    ];
    for s in sizes {
        let rendered = s.to_string();
        assert_eq!(Size::from_str(&rendered), Ok(s), "round-trip Display→FromStr: {rendered:?}");
    }
}

#[test]
fn check_size_from_str_errors() {
    use crate::graphics::size::SizeParseError;
    
    assert_eq!(Size::from_str(""), Err(SizeParseError::EmptyString));
    assert_eq!(Size::from_str("   "), Err(SizeParseError::EmptyString));
    assert_eq!(Size::from_str("\t\t\t"), Err(SizeParseError::EmptyString));
    assert_eq!(Size::from_str(" \t \t "), Err(SizeParseError::EmptyString));
    assert_eq!(Size::from_str("ax20"), Err(SizeParseError::InvalidWidth(b'a')));
    assert_eq!(Size::from_str("!x20"), Err(SizeParseError::InvalidWidth(b'!')));
    assert_eq!(Size::from_str("@x20"), Err(SizeParseError::InvalidWidth(b'@')));
    assert_eq!(Size::from_str("-x20"), Err(SizeParseError::InvalidWidth(b'-')));
    assert_eq!(Size::from_str("+x20"), Err(SizeParseError::InvalidWidth(b'+')));
    assert_eq!(Size::from_str(".x20"), Err(SizeParseError::InvalidWidth(b'.')));
    assert_eq!(Size::from_str("10x"), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10X"), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10,"), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10x   "), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10X\t\t"), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10,  "), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("  10x   "), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("\t10X\t"), Err(SizeParseError::HeightMissing));
    assert_eq!(Size::from_str("10a20"), Err(SizeParseError::MissingSeparator(b'a')));
    assert_eq!(Size::from_str("10-20"), Err(SizeParseError::MissingSeparator(b'-')));
    assert_eq!(Size::from_str("10+20"), Err(SizeParseError::MissingSeparator(b'+')));
    assert_eq!(Size::from_str("10.20"), Err(SizeParseError::MissingSeparator(b'.')));
    assert_eq!(Size::from_str("10:20"), Err(SizeParseError::MissingSeparator(b':')));
    assert_eq!(Size::from_str("10;20"), Err(SizeParseError::MissingSeparator(b';')));
    assert_eq!(Size::from_str("10|20"), Err(SizeParseError::MissingSeparator(b'|')));
    assert_eq!(Size::from_str("10&20"), Err(SizeParseError::MissingSeparator(b'&')));
    assert_eq!(Size::from_str("10#20"), Err(SizeParseError::MissingSeparator(b'#')));
    assert_eq!(Size::from_str("10xa"), Err(SizeParseError::InvalidHeight(b'a')));
    assert_eq!(Size::from_str("10X!"), Err(SizeParseError::InvalidHeight(b'!')));
    assert_eq!(Size::from_str("10,@"), Err(SizeParseError::InvalidHeight(b'@')));
    assert_eq!(Size::from_str("10x-"), Err(SizeParseError::InvalidHeight(b'-')));
    assert_eq!(Size::from_str("10X+"), Err(SizeParseError::InvalidHeight(b'+')));
    assert_eq!(Size::from_str("10,."), Err(SizeParseError::InvalidHeight(b'.')));
    assert_eq!(Size::from_str("10x20a"), Err(SizeParseError::InvalidSize(b'a')));
    assert_eq!(Size::from_str("10X20!"), Err(SizeParseError::InvalidSize(b'!')));
    assert_eq!(Size::from_str("10,20@"), Err(SizeParseError::InvalidSize(b'@')));
    assert_eq!(Size::from_str("10x20-"), Err(SizeParseError::InvalidSize(b'-')));
    assert_eq!(Size::from_str("10X20+"), Err(SizeParseError::InvalidSize(b'+')));
    assert_eq!(Size::from_str("10,20."), Err(SizeParseError::InvalidSize(b'.')));
    assert_eq!(Size::from_str("10,20:"), Err(SizeParseError::InvalidSize(b':')));
    assert_eq!(Size::from_str("10x20;"), Err(SizeParseError::InvalidSize(b';')));
    assert_eq!(Size::from_str("10X20|"), Err(SizeParseError::InvalidSize(b'|')));
    assert_eq!(Size::from_str("10,20&"), Err(SizeParseError::InvalidSize(b'&')));
    assert_eq!(Size::from_str("10x20#"), Err(SizeParseError::InvalidSize(b'#')));
    assert_eq!(Size::from_str("  ax20  "), Err(SizeParseError::InvalidWidth(b'a')));
    assert_eq!(Size::from_str("  10a20  "), Err(SizeParseError::MissingSeparator(b'a')));
    assert_eq!(Size::from_str("  10xa  "), Err(SizeParseError::InvalidHeight(b'a')));
    assert_eq!(Size::from_str("  10x20a  "), Err(SizeParseError::InvalidSize(b'a')));
    assert_eq!(Size::from_str("10x20\n"), Err(SizeParseError::InvalidSize(b'\n')));
    assert_eq!(Size::from_str("10x20\r"), Err(SizeParseError::InvalidSize(b'\r')));
    assert_eq!(Size::from_str("10x20\0"), Err(SizeParseError::InvalidSize(b'\0')));
    assert_eq!(Size::from_str("10x20\x01"), Err(SizeParseError::InvalidSize(b'\x01')));
    assert_eq!(Size::from_str("abcxdef"), Err(SizeParseError::InvalidWidth(b'a')));
    assert_eq!(Size::from_str("123abc"), Err(SizeParseError::MissingSeparator(b'a')));
    assert_eq!(Size::from_str("123xabc"), Err(SizeParseError::InvalidHeight(b'a')));
    assert_eq!(Size::from_str("123x456abc"), Err(SizeParseError::InvalidSize(b'a')));
    assert_eq!(Size::from_str("123x456     abc"), Err(SizeParseError::InvalidSize(b'a')));
}

#[test]
fn check_bevel_rect() {
    let mut s = SurfaceTester::new(42, 15); 
    s.clear(char!("' ',w,gray"));
    s.fill_rect(Rect::new(21,0,42,15), char!("' ',w,darkblue"));
    let dark = charattr!("black,transparent");
    let light = charattr!("white,transparent");
    s.draw_bevel_rect(Rect::new(1,1,18,5), LineType::Single, dark, light, false);
    s.draw_bevel_rect(Rect::new(1,7,18,11), LineType::Single, dark, light, true);
    s.draw_bevel_rect(Rect::new(23,1,38,5), LineType::Single, dark, light, false);
    s.draw_bevel_rect(Rect::new(23,7,38,11), LineType::Single, dark, light, true);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xEA0A386392D6725A);
}

#[test]
fn check_box_junction() {
    assert_eq!(BOX_JUNCTION.resolve('═','║','═','║'), Some('╬'));
    assert_eq!(BOX_JUNCTION.resolve('╔','╗','╝','╚'), Some('╬'));
    assert_eq!(BOX_JUNCTION.resolve('╔','║','╗','║'), Some('╬'));
    assert_eq!(BOX_JUNCTION.resolve('╔','║','╝','║'), Some('╬'));
    assert_eq!(BOX_JUNCTION.resolve('╚','║','╗','║'), Some('╬'));
    assert_eq!(BOX_JUNCTION.resolve('╚','║','╝','║'), Some('╬'));

    assert_eq!(BOX_JUNCTION.resolve('═','║','═',' '), Some('╩'));
    assert_eq!(BOX_JUNCTION.resolve('╔',' ','╗','╝'), Some('╦'));
    assert_eq!(BOX_JUNCTION.resolve('╔','║',' ','║'), Some('╣'));
    assert_eq!(BOX_JUNCTION.resolve(' ','║','╗','╝'), Some('╠'));
}

fn box_junction(left: char, up: char, right: char, down: char) -> Option<char> {
    BOX_JUNCTION.resolve(left, up, right, down)
}

const GAP: char = ' ';

#[test]
fn check_box_junction_double_line() {
    // full cross
    assert_eq!(box_junction('═', '║', '═', '║'), Some('╬'));
    assert_eq!(box_junction('╔', '╗', '╝', '╚'), Some('╬'));
    assert_eq!(box_junction('╔', '║', '╗', '║'), Some('╬'));
    assert_eq!(box_junction('╔', '║', '╝', '║'), Some('╬'));
    assert_eq!(box_junction('╚', '║', '╗', '║'), Some('╬'));
    assert_eq!(box_junction('╚', '║', '╝', '║'), Some('╬'));
    assert_eq!(box_junction('╠', '╦', '╣', '╩'), Some('╬'));

    // tees
    assert_eq!(box_junction('═', '║', '═', GAP), Some('╩'));
    assert_eq!(box_junction('╔', GAP, '╗', '╝'), Some('╦'));
    assert_eq!(box_junction('═', GAP, '═', '║'), Some('╦'));
    assert_eq!(box_junction('╔', '║', GAP, '║'), Some('╣'));
    assert_eq!(box_junction('═', '║', GAP, '║'), Some('╣'));
    assert_eq!(box_junction(GAP, '║', '╗', '║'), Some('╠'));
    assert_eq!(box_junction(GAP, '║', '╝', '║'), Some('╠'));

    // corners
    assert_eq!(box_junction(GAP, GAP, '═', '║'), Some('╔'));
    assert_eq!(box_junction('═', GAP, GAP, '║'), Some('╗'));
    assert_eq!(box_junction(GAP, '║', '═', GAP), Some('╚'));
    assert_eq!(box_junction('═', '║', GAP, GAP), Some('╝'));

    // straight runs
    assert_eq!(box_junction('═', GAP, '═', GAP), Some('═'));
    assert_eq!(box_junction(GAP, '║', GAP, '║'), Some('║'));
}

#[test]
fn check_box_junction_single_line() {
    assert_eq!(box_junction('─', '│', '─', '│'), Some('┼'));
    assert_eq!(box_junction('┌', '┐', '┘', '└'), Some('┼'));
    assert_eq!(box_junction('┌', '│', '┐', '│'), Some('┼'));
    assert_eq!(box_junction('└', '│', '┘', '│'), Some('┼'));

    assert_eq!(box_junction('─', '│', '─', GAP), Some('┴'));
    assert_eq!(box_junction('─', GAP, '─', '│'), Some('┬'));
    assert_eq!(box_junction('─', '│', GAP, '│'), Some('┤'));
    assert_eq!(box_junction(GAP, '│', '─', '│'), Some('├'));

    assert_eq!(box_junction(GAP, GAP, '─', '│'), Some('┌'));
    assert_eq!(box_junction('─', GAP, GAP, '│'), Some('┐'));
    assert_eq!(box_junction(GAP, '│', '─', GAP), Some('└'));
    assert_eq!(box_junction('─', '│', GAP, GAP), Some('┘'));

    assert_eq!(box_junction('─', GAP, '─', GAP), Some('─'));
    assert_eq!(box_junction(GAP, '│', GAP, '│'), Some('│'));
}

#[test]
fn check_box_junction_heavy_line() {
    assert_eq!(box_junction('━', '┃', '━', '┃'), Some('╋'));
    assert_eq!(box_junction('┏', '┓', '┛', '┗'), Some('╋'));
    assert_eq!(box_junction('┏', '┃', '┓', '┃'), Some('╋'));

    assert_eq!(box_junction('━', '┃', '━', GAP), Some('┻'));
    assert_eq!(box_junction('━', GAP, '━', '┃'), Some('┳'));
    assert_eq!(box_junction('━', '┃', GAP, '┃'), Some('┫'));
    assert_eq!(box_junction(GAP, '┃', '━', '┃'), Some('┣'));

    assert_eq!(box_junction(GAP, GAP, '━', '┃'), Some('┏'));
    assert_eq!(box_junction('━', GAP, GAP, '┃'), Some('┓'));
    assert_eq!(box_junction(GAP, '┃', '━', GAP), Some('┗'));
    assert_eq!(box_junction('━', '┃', GAP, GAP), Some('┛'));

    assert_eq!(box_junction('━', GAP, '━', GAP), Some('━'));
    assert_eq!(box_junction(GAP, '┃', GAP, '┃'), Some('┃'));
}

#[test]
fn check_box_junction_half_lines() {
    // nu sunt macar doua character din setul de box junctions --> None
    assert_eq!(box_junction('─', GAP, GAP, GAP), None);
    assert_eq!(box_junction(GAP, '│', GAP, GAP), None);
    assert_eq!(box_junction(GAP, GAP, '─', GAP), None);
    assert_eq!(box_junction(GAP, GAP, GAP, '│'), None);

    assert_eq!(box_junction('━', GAP, GAP, GAP), None);
    assert_eq!(box_junction(GAP, '┃', GAP, GAP), None);
    assert_eq!(box_junction(GAP, GAP, '━', GAP), None);
    assert_eq!(box_junction(GAP, GAP, GAP, '┃'), None);
}

#[test]
fn check_box_junction_single_heavy_mix() {
    // heavy horizontal crossing a single vertical
    assert_eq!(box_junction('━', '│', '━', '│'), Some('┿'));
    // single horizontal crossing a heavy vertical
    assert_eq!(box_junction('─', '┃', '─', '┃'), Some('╂'));

    // one heavy arm on an otherwise single cross
    assert_eq!(box_junction('━', '│', '─', '│'), Some('┽')); // heavy west
    assert_eq!(box_junction('─', '│', '━', '│'), Some('┾')); // heavy east
    assert_eq!(box_junction('─', '┃', '─', '│'), Some('╀')); // heavy north
    assert_eq!(box_junction('─', '│', '─', '┃'), Some('╁')); // heavy south

    // mixed tees
    assert_eq!(box_junction('─', '│', '━', GAP), Some('┶'));
    assert_eq!(box_junction('━', '│', '─', GAP), Some('┵'));
    assert_eq!(box_junction('─', GAP, '━', '│'), Some('┮'));
    assert_eq!(box_junction('━', GAP, '─', '│'), Some('┭'));
    assert_eq!(box_junction('─', '┃', GAP, '│'), Some('┦'));
    assert_eq!(box_junction('─', '│', GAP, '┃'), Some('┧'));
    assert_eq!(box_junction(GAP, '┃', '─', '│'), Some('┞'));
    assert_eq!(box_junction(GAP, '│', '─', '┃'), Some('┟'));

    // mixed corners
    assert_eq!(box_junction(GAP, GAP, '━', '│'), Some('┍'));
    assert_eq!(box_junction(GAP, GAP, '─', '┃'), Some('┎'));
    assert_eq!(box_junction('━', GAP, GAP, '│'), Some('┑'));
    assert_eq!(box_junction('─', GAP, GAP, '┃'), Some('┒'));
    assert_eq!(box_junction(GAP, '│', '━', GAP), Some('┕'));
    assert_eq!(box_junction(GAP, '┃', '─', GAP), Some('┖'));
    assert_eq!(box_junction('━', '│', GAP, GAP), Some('┙'));
    assert_eq!(box_junction('─', '┃', GAP, GAP), Some('┚'));
}

#[test]
fn check_box_junction_single_double_mix() {
    // double horizontal, single vertical
    assert_eq!(box_junction('═', '│', '═', '│'), Some('╪'));
    // single horizontal, double vertical
    assert_eq!(box_junction('─', '║', '─', '║'), Some('╫'));

    // tees
    assert_eq!(box_junction('═', '│', '═', GAP), Some('╧'));
    assert_eq!(box_junction('─', '║', '─', GAP), Some('╨'));
    assert_eq!(box_junction('═', GAP, '═', '│'), Some('╤'));
    assert_eq!(box_junction('─', GAP, '─', '║'), Some('╥'));
    assert_eq!(box_junction(GAP, '│', '═', '│'), Some('╞'));
    assert_eq!(box_junction(GAP, '║', '─', '║'), Some('╟'));
    assert_eq!(box_junction('═', '│', GAP, '│'), Some('╡'));
    assert_eq!(box_junction('─', '║', GAP, '║'), Some('╢'));

    // corners
    assert_eq!(box_junction(GAP, GAP, '═', '│'), Some('╒'));
    assert_eq!(box_junction(GAP, GAP, '─', '║'), Some('╓'));
    assert_eq!(box_junction('═', GAP, GAP, '│'), Some('╕'));
    assert_eq!(box_junction('─', GAP, GAP, '║'), Some('╖'));
    assert_eq!(box_junction(GAP, '│', '═', GAP), Some('╘'));
    assert_eq!(box_junction(GAP, '║', '─', GAP), Some('╙'));
    assert_eq!(box_junction('═', '│', GAP, GAP), Some('╛'));
    assert_eq!(box_junction('─', '║', GAP, GAP), Some('╜'));
}

#[test]
fn check_box_junction_facing_sides_only() {
    // nu sunt macar doua character din setul de box junctions --> None
    assert_eq!(box_junction('╝', GAP, GAP, GAP), None);
    assert_eq!(box_junction('╔', GAP, GAP, GAP), None);
    assert_eq!(box_junction(GAP, '┌', GAP, GAP), None);
    assert_eq!(box_junction(GAP, GAP, GAP, '┌'), None);
}

#[test]
fn check_box_junction_box_junction_isolated() {
    assert_eq!(box_junction(GAP, GAP, GAP, GAP), None);
    assert_eq!(box_junction('a', 'b', 'c', 'd'), None);
    assert_eq!(box_junction('╱', '╲', '╳', '╴'), None);
}

#[test]
fn check_box_junction_every_defined_glyph_round_trips() {
    for &(idx, n, e, s, w) in super::box_junction::BOX_JUNCTION_DEFS {
        let c = char::from_u32(0x2500 + idx as u32).unwrap();
        assert_eq!(BOX_JUNCTION.mask_of(c), super::box_junction::mask(n, e, s, w), "mask_of({c})");
    }
}

#[test]
fn check_box_junction_definitions_have_unique_masks() {
    let mut seen = [false; 256];
    for &(idx, n, e, s, w) in super::box_junction::BOX_JUNCTION_DEFS {
        let m = super::box_junction::mask(n, e, s, w) as usize;
        assert!(!seen[m], "duplicate mask {m:#04x} at {idx:#04x}");
        seen[m] = true;
    }
}

#[test]
fn check_box_junction_non_box_chars_contribute_nothing() {
    assert_eq!(BOX_JUNCTION.mask_of('a'), 0);
    assert_eq!(BOX_JUNCTION.mask_of(' '), 0);
    assert_eq!(BOX_JUNCTION.mask_of('╱'), 0);
    assert_eq!(BOX_JUNCTION.mask_of('\u{24FF}'), 0);
    assert_eq!(BOX_JUNCTION.mask_of('\u{2580}'), 0);
}

// BOX_JUNCTION is a static built at compile time, so these tests call BoxJunction::new() at runtime.
#[test]
fn check_box_junction_new_matches_static_masks() {
    let bj = super::box_junction::BoxJunction::new();
    for cp in 0x2500u32..=0x257F {
        let c = char::from_u32(cp).unwrap();
        assert_eq!(bj.mask_of(c), BOX_JUNCTION.mask_of(c), "mask_of({c})");
    }
    for &(idx, n, e, s, w) in super::box_junction::BOX_JUNCTION_DEFS {
        let c = char::from_u32(0x2500 + idx as u32).unwrap();
        assert_eq!(bj.mask_of(c), super::box_junction::mask(n, e, s, w), "mask_of({c})");
    }
    // characters outside the box drawing block (and box drawing chars that are not defined) have no mask
    assert_eq!(bj.mask_of('a'), 0);
    assert_eq!(bj.mask_of('\u{24FF}'), 0);
    assert_eq!(bj.mask_of('\u{2580}'), 0);
    assert_eq!(bj.mask_of('╱'), 0);
}

#[test]
fn check_box_junction_new_matches_static_resolve() {
    let bj = super::box_junction::BoxJunction::new();
    let chars = [' ', '─', '│', '━', '┃', '═', '║', '┌', '┏', '╔', '┼', '╋', '╬', '╴', '╹'];
    for &l in &chars {
        for &u in &chars {
            for &r in &chars {
                for &d in &chars {
                    assert_eq!(bj.resolve(l, u, r, d), BOX_JUNCTION.resolve(l, u, r, d), "resolve({l},{u},{r},{d})");
                }
            }
        }
    }
}

#[test]
fn check_box_junction_new_exact_glyphs() {
    let bj = super::box_junction::BoxJunction::new();
    assert_eq!(bj.resolve('─', '│', '─', '│'), Some('┼'));
    assert_eq!(bj.resolve('━', '┃', '━', '┃'), Some('╋'));
    assert_eq!(bj.resolve('═', '║', '═', '║'), Some('╬'));
    assert_eq!(bj.resolve('═', '│', '═', '│'), Some('╪'));
    assert_eq!(bj.resolve('━', '│', '─', '│'), Some('┽'));
    assert_eq!(bj.resolve(' ', ' ', '─', '│'), Some('┌'));
    assert_eq!(bj.resolve('─', ' ', '─', ' '), Some('─'));
    // less than two connections
    assert_eq!(bj.resolve('─', ' ', ' ', ' '), None);
    assert_eq!(bj.resolve(' ', ' ', ' ', ' '), None);
}

#[test]
fn check_box_junction_new_coerces_missing_combinations() {
    let bj = super::box_junction::BoxJunction::new();
    // double + heavy have no combined glyphs, so the dominant weight wins
    // 3 heavy + 1 double -> heavy
    assert_eq!(bj.resolve('━', '║', '━', '┃'), Some('╋'));
    // 3 double + 1 heavy -> double
    assert_eq!(bj.resolve('═', '┃', '═', '║'), Some('╬'));
    // tie between double and heavy -> double
    assert_eq!(bj.resolve('━', '║', '━', '║'), Some('╬'));
    // 3 double + 1 single (no glyph for that mix) -> double
    assert_eq!(bj.resolve('═', '│', '═', '║'), Some('╬'));
    // single, double and heavy mixed: single is the most common
    assert_eq!(bj.resolve('─', '║', '━', '│'), Some('┼'));
    // corner made of a double and a heavy line -> tie -> double
    assert_eq!(bj.resolve(' ', ' ', '━', '║'), Some('╔'));
    // every coerced result must still be identical to the compile-time table
    assert_eq!(bj.resolve('━', '║', '━', '┃'), BOX_JUNCTION.resolve('━', '║', '━', '┃'));
}

#[test]
fn check_box_junction_on_surface_rect_simple() {
    /*
┌───┬───────────────────╥─────┐         
│   │                   ║     │         
│   │                   ║     │         
│   │                   ║     │         
├───┼───────────────────╫─────┤         
│   │                   ║     │         
│   │                   ║     │         
╞═══╪═══════════════════╬═════╡         
│   │                   ║     │         
└───┴───────────────────╨─────┘       
     */
    let mut s = SurfaceTester::new(40, 10);
    s.draw_line(0, 4, 30, 4, LineType::Single, charattr!("r"));
    s.draw_line(0, 7, 30, 7, LineType::Double, charattr!("r"));
    s.draw_line(4, 0, 4, 10, LineType::Single, charattr!("r"));
    s.draw_line(24, 0, 24, 10, LineType::Double, charattr!("r"));
    s.draw_rect(Rect::new(0,0,30,9), LineType::Single, charattr!("y"));
    // junctions
    s.write_box_junction(4,4);
    s.write_box_junction(24,4);
    s.write_box_junction(4,7);
    s.write_box_junction(24,7);

    s.write_box_junction(0,4);
    s.write_box_junction(30,4);
    s.write_box_junction(4,0);
    s.write_box_junction(24,0);
    s.write_box_junction(4,9);
    s.write_box_junction(24,9);
    s.write_box_junction(0,7);
    s.write_box_junction(30,7);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x5049C7F2D1D4FB7A);
}

#[test]
fn check_box_junction_on_surface_rect_double() {
    /*
╔═══╤═══════════════════╦═════╗         
║   │                   ║     ║         
║   │                   ║     ║         
║   │                   ║     ║         
╟───┼───────────────────╫─────╢         
║   │                   ║     ║         
║   │                   ║     ║         
╠═══╪═══════════════════╬═════╣         
║   │                   ║     ║         
╚═══╧═══════════════════╩═════╝    
     */
    let mut s = SurfaceTester::new(40, 10);
    s.draw_line(0, 4, 30, 4, LineType::Single, charattr!("r"));
    s.draw_line(0, 7, 30, 7, LineType::Double, charattr!("r"));
    s.draw_line(4, 0, 4, 10, LineType::Single, charattr!("r"));
    s.draw_line(24, 0, 24, 10, LineType::Double, charattr!("r"));
    s.draw_rect(Rect::new(0,0,30,9), LineType::Double, charattr!("y"));
    // junctions
    s.write_box_junction(4,4);
    s.write_box_junction(24,4);
    s.write_box_junction(4,7);
    s.write_box_junction(24,7);

    s.write_box_junction(0,4);
    s.write_box_junction(30,4);
    s.write_box_junction(4,0);
    s.write_box_junction(24,0);
    s.write_box_junction(4,9);
    s.write_box_junction(24,9);
    s.write_box_junction(0,7);
    s.write_box_junction(30,7);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0xBADCD5976D211FFE);
}

fn u_polyline_points(origin_x: i32, origin_y: i32, rotation_degrees: u16) -> [Point; 4] {
    // Orthogonal U opening upward, then rotated clockwise around its center.
    let base = [(0, 0), (0, 5), (5, 5), (5, 0)];
    let rotated = base.map(|(x, y)| match rotation_degrees {
        90 => (5 - y, x),
        180 => (5 - x, 5 - y),
        270 => (y, 5 - x),
        _ => (x, y),
    });
    rotated.map(|(x, y)| Point::new(origin_x + x, origin_y + y))
}

fn draw_u_polylines(s: &mut SurfaceTester, line_type: LineType) {
    let attr = charattr!("w,black");
    // 50 x 90 surface. Each 10-row band uses a different cap configuration.
    // Columns (left to right): 0°, 90°, 180°, 270°.
    type BandType = (i32, Option<LineCap>, Option<LineCap>, Option<char>, &'static str);
    let bands: [BandType; 9] = [
        (0, None, None, None, "No cap"),
        (10, None, Some(LineCap::Arrow), None, "Arrow on end"),
        (20, Some(LineCap::Arrow), None, None, "Arrow on start"),
        (30, Some(LineCap::Arrow), Some(LineCap::Arrow), None, "Arrow on start and end"),
        (40, Some(LineCap::Arrow), Some(LineCap::Arrow), Some('•'), "Arrow on start / end + joint"),
        (50, None, Some(LineCap::Triangle), None, "Triangle on end"),
        (60, Some(LineCap::Triangle), None, None, "Triangle on start"),
        (70, Some(LineCap::Triangle), Some(LineCap::Triangle), None, "Triangle on start and end"),
        (80, Some(LineCap::Triangle), Some(LineCap::Triangle), Some('•'), "Triangle on start / end + joint"),
    ];
    let rotations = [0u16, 90, 180, 270];
    let x_origins = [1, 13, 25, 37];
    let label_attr = charattr!("y,black");

    for (band_y, start_cap, end_cap, joint, label) in bands {
        s.write_string(1, band_y, label, label_attr, false);
        let mut builder = PolyLineFormatBuilder::new(line_type, attr);
        if let Some(cap) = start_cap {
            builder = builder.start_cap(cap);
        }
        if let Some(cap) = end_cap {
            builder = builder.end_cap(cap);
        }
        if let Some(joint) = joint {
            builder = builder.joint(joint);
        }
        let format = builder.build();
        for (rotation, origin_x) in rotations.iter().zip(x_origins.iter()) {
            let points = u_polyline_points(*origin_x, band_y + 2, *rotation);
            s.draw_polyline(&points, &format);
        }
    }
}

#[test]
fn check_draw_polyline_u_single() {
    let mut s = SurfaceTester::new(50, 90);
    draw_u_polylines(&mut s, LineType::Single);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x8377E7323DD175AE);
}

#[test]
fn check_draw_polyline_u_single_round() {
    let mut s = SurfaceTester::new(50, 90);
    draw_u_polylines(&mut s, LineType::SingleRound);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xE33040B95DB97E96);
}

#[test]
fn check_draw_polyline_u_double() {
    let mut s = SurfaceTester::new(50, 90);
    draw_u_polylines(&mut s, LineType::Double);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xE691A938449EA5A6);
}

fn polyline_rect_points(left: i32, top: i32, right: i32, bottom: i32) -> [Point; 5] {
    [
        Point::new(left, top),
        Point::new(left, bottom),
        Point::new(right, bottom),
        Point::new(right, top),
        Point::new(left, top),
    ]
}

#[test]
fn check_draw_polyline_rect() {
    let mut s = SurfaceTester::new(40, 12);
    let attr = charattr!("w,black");
    let label_attr = charattr!("y,black");
    let rects = [
        (1, 1, 12, 5, LineType::Single, "Single"),
        (14, 1, 25, 5, LineType::SingleRound, "Round"),
        (27, 1, 38, 5, LineType::Double, "Double"),
    ];
    for (left, top, right, bottom, line_type, label) in rects {
        s.write_string(left, 0, label, label_attr, false);
        let format = PolyLineFormatBuilder::new(line_type, attr).build();
        s.draw_polyline(&polyline_rect_points(left, top, right, bottom), &format);
    }
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xBC1870AAB9AF6E55);
}

#[test]
fn check_draw_polyline_colored_caps() {
    let mut s = SurfaceTester::new(50, 30);
    let line_attr = charattr!("w,black");
    let start_attr = charattr!("r,black");
    let end_attr = charattr!("g,black");
    let joint_attr = charattr!("y,black");
    let label_attr = charattr!("aqua,black");
    let bands = [
        (0, LineType::Single, "Single  line=w start=r end=g joint=y"),
        (10, LineType::SingleRound, "Round  line=w start=r end=g joint=y"),
        (20, LineType::Double, "Double  line=w start=r end=g joint=y"),
    ];
    let rotations = [0u16, 90, 180, 270];
    let x_origins = [1, 13, 25, 37];

    for (band_y, line_type, label) in bands {
        s.write_string(1, band_y, label, label_attr, false);
        let format = PolyLineFormatBuilder::new(line_type, line_attr)
            .start_cap(LineCap::Arrow)
            .start_attr(start_attr)
            .end_cap(LineCap::Triangle)
            .end_attr(end_attr)
            .joint('•')
            .joint_attr(joint_attr)
            .build();
        for (rotation, origin_x) in rotations.iter().zip(x_origins.iter()) {
            let points = u_polyline_points(*origin_x, band_y + 2, *rotation);
            s.draw_polyline(&points, &format);
        }
    }
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xB06ECCD27BF5BC44);
}

#[test]
fn check_draw_polyline_custom_chars() {
    let mut s = SurfaceTester::new(50, 30);
    let attr = charattr!("w,black");
    let label_attr = charattr!("y,black");
    let bands = [
        (0, LineType::Single, "Single  start=S end=E joint=*"),
        (10, LineType::SingleRound, "Round  start=S end=E joint=*"),
        (20, LineType::Double, "Double  start=S end=E joint=*"),
    ];
    let rotations = [0u16, 90, 180, 270];
    let x_origins = [1, 13, 25, 37];

    for (band_y, line_type, label) in bands {
        s.write_string(1, band_y, label, label_attr, false);
        let format = PolyLineFormatBuilder::new(line_type, attr)
            .start_cap(LineCap::Char('S'))
            .end_cap(LineCap::Char('E'))
            .joint('*')
            .build();
        for (rotation, origin_x) in rotations.iter().zip(x_origins.iter()) {
            let points = u_polyline_points(*origin_x, band_y + 2, *rotation);
            s.draw_polyline(&points, &format);
        }
    }
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x5A84F6B670B11E90);
}

#[test]
fn check_draw_polyline_auto_cap_connector() {
    let mut s = SurfaceTester::new(50, 18);
    let attr = charattr!("w,black");
    let label_attr = charattr!("y,black");
    s.write_string(1, 0, "Auto caps merge two uneven rectangles", label_attr, false);

    let rect_format = PolyLineFormatBuilder::new(LineType::Single, attr).build();
    // Smaller rectangle, higher on the left.
    s.draw_polyline(&polyline_rect_points(2, 2, 14, 7), &rect_format);
    // Larger rectangle, lower on the right (not aligned, different size).
    s.draw_polyline(&polyline_rect_points(32, 8, 47, 16), &rect_format);

    let connector = PolyLineFormatBuilder::new(LineType::Single, attr)
        .start_cap(LineCap::Auto)
        .end_cap(LineCap::Auto)
        .build();
    let connector_points = [
        Point::new(14, 4),
        Point::new(23, 4),
        Point::new(23, 11),
        Point::new(32, 11),
    ];
    s.draw_polyline(&connector_points, &connector);

    //s.print(false);
    assert_eq!(s.compute_hash(), 0x1B286569189F515B);
}

#[test]
fn check_draw_polyline_all_corner_turns() {
    let mut s = SurfaceTester::new(50, 22);
    let attr = charattr!("w,black");
    let label_attr = charattr!("y,black");
    let format = PolyLineFormatBuilder::new(LineType::Single, attr).build();
    // Each entry is one of the 8 (previous, current) direction pairs from draw_polyline.
    // Points: start -> corner -> end.
    let cases: [(&str, [Point; 3]); 8] = [
        ("R->U", [Point::new(2, 5), Point::new(5, 5), Point::new(5, 2)]),
        ("D->L", [Point::new(17, 2), Point::new(17, 5), Point::new(14, 5)]),
        ("U->L", [Point::new(29, 8), Point::new(29, 5), Point::new(26, 5)]),
        ("R->D", [Point::new(38, 5), Point::new(41, 5), Point::new(41, 8)]),
        ("L->D", [Point::new(8, 15), Point::new(5, 15), Point::new(5, 18)]),
        ("U->R", [Point::new(17, 18), Point::new(17, 15), Point::new(20, 15)]),
        ("D->R", [Point::new(29, 12), Point::new(29, 15), Point::new(32, 15)]),
        ("L->U", [Point::new(44, 15), Point::new(41, 15), Point::new(41, 12)]),
    ];
    for (label, points) in cases {
        s.write_string(points[1].x.saturating_sub(2), points[1].y - 4, label, label_attr, false);
        s.draw_polyline(&points, &format);
    }
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x9DBE6DAB6362ED55);
}

#[test]
fn check_polyline_format_getters_setters() {
    let line_attr = charattr!("w,black");
    let start_attr = charattr!("r,black");
    let end_attr = charattr!("g,black");
    let joint_attr = charattr!("y,black");
    let aqua = charattr!("aqua,black");

    let mut format: PolyLineFormat = PolyLineFormatBuilder::new(LineType::Single, line_attr).build();
    assert_eq!(format.line_type(), LineType::Single);
    assert_eq!(format.attr(), line_attr);
    assert!(format.start_cap().is_none());
    assert!(format.start_attr().is_none());
    assert!(format.end_cap().is_none());
    assert!(format.end_attr().is_none());
    assert!(format.joint().is_none());
    assert!(format.joint_attr().is_none());

    format.set_line_type(LineType::Double);
    format.set_attr(aqua);
    format.set_start_cap(Some(LineCap::Arrow));
    format.set_start_attr(Some(start_attr));
    format.set_end_cap(Some(LineCap::Triangle));
    format.set_end_attr(Some(end_attr));
    format.set_joint(Some('*'));
    format.set_joint_attr(Some(joint_attr));

    assert_eq!(format.line_type(), LineType::Double);
    assert_eq!(format.attr(), aqua);
    assert!(matches!(format.start_cap(), Some(LineCap::Arrow)));
    assert_eq!(format.start_attr(), Some(start_attr));
    assert!(matches!(format.end_cap(), Some(LineCap::Triangle)));
    assert_eq!(format.end_attr(), Some(end_attr));
    assert_eq!(format.joint(), Some('*'));
    assert_eq!(format.joint_attr(), Some(joint_attr));

    format.set_start_cap(Some(LineCap::Char('S')));
    format.set_end_cap(Some(LineCap::Auto));
    format.set_line_type(LineType::SingleRound);
    assert!(matches!(format.start_cap(), Some(LineCap::Char('S'))));
    assert!(matches!(format.end_cap(), Some(LineCap::Auto)));
    assert_eq!(format.line_type(), LineType::SingleRound);

    format.set_start_cap(None);
    format.set_start_attr(None);
    format.set_end_cap(None);
    format.set_end_attr(None);
    format.set_joint(None);
    format.set_joint_attr(None);
    assert!(format.start_cap().is_none());
    assert!(format.start_attr().is_none());
    assert!(format.end_cap().is_none());
    assert!(format.end_attr().is_none());
    assert!(format.joint().is_none());
    assert!(format.joint_attr().is_none());
}

#[test]
fn check_char_variant_upper_case() {
    let callback = CharVariant::Uppercase.conversion_callback().unwrap();
    for i in 'a'..='z' {
        assert_eq!(callback(i), i.to_uppercase().next().unwrap_or(i));
    }
}

#[test]
fn check_char_variant_lower_case() {
    let callback = CharVariant::Lowercase.conversion_callback().unwrap();
    for i in 'A'..='Z' {
        assert_eq!(callback(i), i.to_lowercase().next().unwrap_or(i));
    }
}

fn compare_strings(s1: &str, s2: &str) {
    assert_eq!(s1.chars().count(), s2.chars().count(), "Expcting string with the same number of characters but got: {} and {}",s1,s2);
    let i1 = s1.chars();
    let mut i2 = s2.chars();
    for (index, c1) in i1.enumerate() {
        let c2 = i2.next().unwrap();
        assert_eq!(c1,c2,"Characters don't match {} with {} (at index {}) for S1={} and S2={}",c1,c2,index,s1,s2);
    }
}

#[test]
fn check_char_variant_math_bold() {
    let callback = CharVariant::MathBold.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝐀𝐁𝐂𝐃𝐄𝐅𝐆𝐇𝐈𝐉𝐊𝐋𝐌𝐍𝐎𝐏𝐐𝐑𝐒𝐓𝐔𝐕𝐖𝐗𝐘𝐙𝐚𝐛𝐜𝐝𝐞𝐟𝐠𝐡𝐢𝐣𝐤𝐥𝐦𝐧𝐨𝐩𝐪𝐫𝐬𝐭𝐮𝐯𝐰𝐱𝐲𝐳𝟎𝟏𝟐𝟑𝟒𝟓𝟔𝟕𝟖𝟗";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_math_italic() {
    let callback = CharVariant::MathItalic.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝐴𝐵𝐶𝐷𝐸𝐹𝐺𝐻𝐼𝐽𝐾𝐿𝑀𝑁𝑂𝑃𝑄𝑅𝑆𝑇𝑈𝑉𝑊𝑋𝑌𝑍𝑎𝑏𝑐𝑑𝑒𝑓𝑔ℎ𝑖𝑗𝑘𝑙𝑚𝑛𝑜𝑝𝑞𝑟𝑠𝑡𝑢𝑣𝑤𝑥𝑦𝑧0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_math_bold_italic() {
    let callback = CharVariant::MathBoldItalic.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝑨𝑩𝑪𝑫𝑬𝑭𝑮𝑯𝑰𝑱𝑲𝑳𝑴𝑵𝑶𝑷𝑸𝑹𝑺𝑻𝑼𝑽𝑾𝑿𝒀𝒁𝒂𝒃𝒄𝒅𝒆𝒇𝒈𝒉𝒊𝒋𝒌𝒍𝒎𝒏𝒐𝒑𝒒𝒓𝒔𝒕𝒖𝒗𝒘𝒙𝒚𝒛𝟎𝟏𝟐𝟑𝟒𝟓𝟔𝟕𝟖𝟗";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_script() {
    let callback = CharVariant::Script.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝒜ℬ𝒞𝒟ℰℱ𝒢ℋℐ𝒥𝒦ℒℳ𝒩𝒪𝒫𝒬ℛ𝒮𝒯𝒰𝒱𝒲𝒳𝒴𝒵𝒶𝒷𝒸𝒹ℯ𝒻ℊ𝒽𝒾𝒿𝓀𝓁𝓂𝓃ℴ𝓅𝓆𝓇𝓈𝓉𝓊𝓋𝓌𝓍𝓎𝓏0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_bold_script() {
    let callback = CharVariant::ScriptBold.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝓐𝓑𝓒𝓓𝓔𝓕𝓖𝓗𝓘𝓙𝓚𝓛𝓜𝓝𝓞𝓟𝓠𝓡𝓢𝓣𝓤𝓥𝓦𝓧𝓨𝓩𝓪𝓫𝓬𝓭𝓮𝓯𝓰𝓱𝓲𝓳𝓴𝓵𝓶𝓷𝓸𝓹𝓺𝓻𝓼𝓽𝓾𝓿𝔀𝔁𝔂𝔃𝟎𝟏𝟐𝟑𝟒𝟓𝟔𝟕𝟖𝟗";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_fraktur() {
    let callback = CharVariant::Fraktur.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝔄𝔅ℭ𝔇𝔈𝔉𝔊ℌℑ𝔍𝔎𝔏𝔐𝔑𝔒𝔓𝔔ℜ𝔖𝔗𝔘𝔙𝔚𝔛𝔜ℨ𝔞𝔟𝔠𝔡𝔢𝔣𝔤𝔥𝔦𝔧𝔨𝔩𝔪𝔫𝔬𝔭𝔮𝔯𝔰𝔱𝔲𝔳𝔴𝔵𝔶𝔷0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_bold_fraktur() {
    let callback = CharVariant::FrakturBold.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝕬𝕭𝕮𝕯𝕰𝕱𝕲𝕳𝕴𝕵𝕶𝕷𝕸𝕹𝕺𝕻𝕼𝕽𝕾𝕿𝖀𝖁𝖂𝖃𝖄𝖅𝖆𝖇𝖈𝖉𝖊𝖋𝖌𝖍𝖎𝖏𝖐𝖑𝖒𝖓𝖔𝖕𝖖𝖗𝖘𝖙𝖚𝖛𝖜𝖝𝖞𝖟𝟎𝟏𝟐𝟑𝟒𝟓𝟔𝟕𝟖𝟗";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_double_struck() {
    let callback = CharVariant::DoubleStruck.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝔸𝔹ℂ𝔻𝔼𝔽𝔾ℍ𝕀𝕁𝕂𝕃𝕄ℕ𝕆ℙℚℝ𝕊𝕋𝕌𝕍𝕎𝕏𝕐ℤ𝕒𝕓𝕔𝕕𝕖𝕗𝕘𝕙𝕚𝕛𝕜𝕝𝕞𝕟𝕠𝕡𝕢𝕣𝕤𝕥𝕦𝕧𝕨𝕩𝕪𝕫𝟘𝟙𝟚𝟛𝟜𝟝𝟞𝟟𝟠𝟡";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_sans_serif() {
    let callback = CharVariant::SansSerif.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝖠𝖡𝖢𝖣𝖤𝖥𝖦𝖧𝖨𝖩𝖪𝖫𝖬𝖭𝖮𝖯𝖰𝖱𝖲𝖳𝖴𝖵𝖶𝖷𝖸𝖹𝖺𝖻𝖼𝖽𝖾𝖿𝗀𝗁𝗂𝗃𝗄𝗅𝗆𝗇𝗈𝗉𝗊𝗋𝗌𝗍𝗎𝗏𝗐𝗑𝗒𝗓𝟢𝟣𝟤𝟥𝟦𝟧𝟨𝟩𝟪𝟫";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_sans_serif_bold() {
    let callback = CharVariant::SansSerifBold.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝗔𝗕𝗖𝗗𝗘𝗙𝗚𝗛𝗜𝗝𝗞𝗟𝗠𝗡𝗢𝗣𝗤𝗥𝗦𝗧𝗨𝗩𝗪𝗫𝗬𝗭𝗮𝗯𝗰𝗱𝗲𝗳𝗴𝗵𝗶𝗷𝗸𝗹𝗺𝗻𝗼𝗽𝗾𝗿𝘀𝘁𝘂𝘃𝘄𝘅𝘆𝘇𝟬𝟭𝟮𝟯𝟰𝟱𝟲𝟳𝟴𝟵";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_sans_serif_italic() {
    let callback = CharVariant::SansSerifItalic.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝘈𝘉𝘊𝘋𝘌𝘍𝘎𝘏𝘐𝘑𝘒𝘓𝘔𝘕𝘖𝘗𝘘𝘙𝘚𝘛𝘜𝘝𝘞𝘟𝘠𝘡𝘢𝘣𝘤𝘥𝘦𝘧𝘨𝘩𝘪𝘫𝘬𝘭𝘮𝘯𝘰𝘱𝘲𝘳𝘴𝘵𝘶𝘷𝘸𝘹𝘺𝘻𝟢𝟣𝟤𝟥𝟦𝟧𝟨𝟩𝟪𝟫";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_sans_serif_bold_italic() {
    let callback = CharVariant::SansSerifBoldItalic.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝘼𝘽𝘾𝘿𝙀𝙁𝙂𝙃𝙄𝙅𝙆𝙇𝙈𝙉𝙊𝙋𝙌𝙍𝙎𝙏𝙐𝙑𝙒𝙓𝙔𝙕𝙖𝙗𝙘𝙙𝙚𝙛𝙜𝙝𝙞𝙟𝙠𝙡𝙢𝙣𝙤𝙥𝙦𝙧𝙨𝙩𝙪𝙫𝙬𝙭𝙮𝙯𝟬𝟭𝟮𝟯𝟰𝟱𝟲𝟳𝟴𝟵";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}


#[test]
fn check_char_variant_monospace() {
    let callback = CharVariant::Monospace.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "𝙰𝙱𝙲𝙳𝙴𝙵𝙶𝙷𝙸𝙹𝙺𝙻𝙼𝙽𝙾𝙿𝚀𝚁𝚂𝚃𝚄𝚅𝚆𝚇𝚈𝚉𝚊𝚋𝚌𝚍𝚎𝚏𝚐𝚑𝚒𝚓𝚔𝚕𝚖𝚗𝚘𝚙𝚚𝚛𝚜𝚝𝚞𝚟𝚠𝚡𝚢𝚣𝟶𝟷𝟸𝟹𝟺𝟻𝟼𝟽𝟾𝟿";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_circled() {
    let callback = CharVariant::Circled.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ⓪①②③④⑤⑥⑦⑧⑨";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_circled_negative() {
    let callback = CharVariant::CircledNegative.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "🅐🅑🅒🅓🅔🅕🅖🅗🅘🅙🅚🅛🅜🅝🅞🅟🅠🅡🅢🅣🅤🅥🅦🅧🅨🅩🅐🅑🅒🅓🅔🅕🅖🅗🅘🅙🅚🅛🅜🅝🅞🅟🅠🅡🅢🅣🅤🅥🅦🅧🅨🅩⓿❶❷❸❹❺❻❼❽❾";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_squared() {
    let callback = CharVariant::Squared.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "🄰🄱🄲🄳🄴🄵🄶🄷🄸🄹🄺🄻🄼🄽🄾🄿🅀🅁🅂🅃🅄🅅🅆🅇🅈🅉🄰🄱🄲🄳🄴🄵🄶🄷🄸🄹🄺🄻🄼🄽🄾🄿🅀🅁🅂🅃🅄🅅🅆🅇🅈🅉0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_squared_negative() {
    let callback = CharVariant::SquaredNegative.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "🅰🅱🅲🅳🅴🅵🅶🅷🅸🅹🅺🅻🅼🅽🅾🅿🆀🆁🆂🆃🆄🆅🆆🆇🆈🆉🅰🅱🅲🅳🅴🅵🅶🅷🅸🅹🅺🅻🅼🅽🅾🅿🆀🆁🆂🆃🆄🆅🆆🆇🆈🆉0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_superscript() {
    let callback = CharVariant::Superscript.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-=()";
    let expected = "ᴬᴮᶜᴰᴱᶠᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾQᴿˢᵀᵁⱽᵂˣʸᶻᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖqʳˢᵗᵘᵛʷˣʸᶻ⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_subscript() {
    let callback = CharVariant::Subscript.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-=()";
    let expected = "ₐBCDₑFGₕᵢⱼₖₗₘₙₒₚQᵣₛₜᵤᵥWₓYZₐbcdₑfgₕᵢⱼₖₗₘₙₒₚqᵣₛₜᵤᵥwₓyz₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_small_caps() {
    let callback = CharVariant::SmallCaps.conversion_callback().unwrap();
    let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let expected = "ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘꞯʀꜱTᴜᴠᴡXʏᴢᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘꞯʀꜱᴛᴜᴠᴡxʏᴢ0123456789";
    let actual = s.chars().map(callback).collect::<String>();
    compare_strings(&actual, expected);
}

#[test]
fn check_char_variant_map_none_returns_same_char() {
    let v = CharVariant::None;
    for c in ['a', 'Z', '0', ' ', '!', 'ă', '╬', '😀'] {
        assert_eq!(v.map(c), c);
    }
    assert_eq!(CharVariant::default().map('x'), 'x');
}

#[test]
fn check_char_variant_map_custom() {
    fn swap_ab(c: char) -> char {
        match c {
            'a' => 'b',
            'b' => 'a',
            _ => c,
        }
    }
    let v = CharVariant::Custom(swap_ab);
    assert_eq!(v.map('a'), 'b');
    assert_eq!(v.map('b'), 'a');
    assert_eq!(v.map('c'), 'c');
    let s: String = "abba cab".chars().map(|c| v.map(c)).collect();
    assert_eq!(s, "baab cba");
}

#[test]
fn check_char_variant_map_single_chars() {
    assert_eq!(CharVariant::Uppercase.map('a'), 'A');
    assert_eq!(CharVariant::Lowercase.map('A'), 'a');
    assert_eq!(CharVariant::MathBold.map('A'), '𝐀');
    assert_eq!(CharVariant::MathItalic.map('h'), 'ℎ');
    assert_eq!(CharVariant::Script.map('B'), 'ℬ');
    assert_eq!(CharVariant::Fraktur.map('C'), 'ℭ');
    assert_eq!(CharVariant::DoubleStruck.map('R'), 'ℝ');
    assert_eq!(CharVariant::Monospace.map('0'), '𝟶');
    assert_eq!(CharVariant::Circled.map('0'), '⓪');
    assert_eq!(CharVariant::Circled.map('1'), '①');
    assert_eq!(CharVariant::CircledNegative.map('0'), '⓿');
    assert_eq!(CharVariant::Squared.map('a'), '🄰');
    assert_eq!(CharVariant::SquaredNegative.map('A'), '🅰');
    assert_eq!(CharVariant::Superscript.map('2'), '²');
    assert_eq!(CharVariant::Subscript.map('2'), '₂');
    assert_eq!(CharVariant::SmallCaps.map('a'), 'ᴀ');
}

#[test]
fn check_char_variant_map_keeps_unmapped_chars() {
    let variants = [
        CharVariant::MathBold,
        CharVariant::MathItalic,
        CharVariant::MathBoldItalic,
        CharVariant::Script,
        CharVariant::ScriptBold,
        CharVariant::Fraktur,
        CharVariant::FrakturBold,
        CharVariant::DoubleStruck,
        CharVariant::SansSerif,
        CharVariant::SansSerifBold,
        CharVariant::SansSerifItalic,
        CharVariant::SansSerifBoldItalic,
        CharVariant::Monospace,
        CharVariant::Circled,
        CharVariant::CircledNegative,
        CharVariant::Squared,
        CharVariant::SquaredNegative,
        CharVariant::Superscript,
        CharVariant::Subscript,
        CharVariant::SmallCaps,
    ];
    for v in variants {
        for c in [' ', '!', '.', ',', '╬', '😀', 'ă'] {
            assert_eq!(v.map(c), c, "{v:?} should not change {c:?}");
        }
    }
}

#[test]
fn check_char_variant_map_matches_conversion_callback() {
    fn star(_: char) -> char {
        '*'
    }
    let variants = [
        CharVariant::Uppercase,
        CharVariant::Lowercase,
        CharVariant::MathBold,
        CharVariant::MathItalic,
        CharVariant::MathBoldItalic,
        CharVariant::Script,
        CharVariant::ScriptBold,
        CharVariant::Fraktur,
        CharVariant::FrakturBold,
        CharVariant::DoubleStruck,
        CharVariant::SansSerif,
        CharVariant::SansSerifBold,
        CharVariant::SansSerifItalic,
        CharVariant::SansSerifBoldItalic,
        CharVariant::Monospace,
        CharVariant::Circled,
        CharVariant::CircledNegative,
        CharVariant::Squared,
        CharVariant::SquaredNegative,
        CharVariant::Superscript,
        CharVariant::Subscript,
        CharVariant::SmallCaps,
        CharVariant::Custom(star),
    ];
    for v in variants {
        let callback = v.conversion_callback().unwrap();
        for cp in 0x20u32..0x7F {
            let c = char::from_u32(cp).unwrap();
            assert_eq!(v.map(c), callback(c), "{v:?} on {c:?}");
        }
    }
    assert!(CharVariant::None.conversion_callback().is_none());
}

#[test]
fn check_write_text_with_char_variant() {
    fn leet(c: char) -> char {
        match c {
            'o' | 'O' => '0',
            'l' | 'L' => '1',
            'e' | 'E' => '3',
            _ => c,
        }
    }
    let variants = [
        ("None", CharVariant::None),
        ("Uppercase", CharVariant::Uppercase),
        ("Lowercase", CharVariant::Lowercase),
        ("MathBold", CharVariant::MathBold),
        ("MathItalic", CharVariant::MathItalic),
        ("MathBoldItalic", CharVariant::MathBoldItalic),
        ("Script", CharVariant::Script),
        ("ScriptBold", CharVariant::ScriptBold),
        ("Fraktur", CharVariant::Fraktur),
        ("FrakturBold", CharVariant::FrakturBold),
        ("DoubleStruck", CharVariant::DoubleStruck),
        ("SansSerif", CharVariant::SansSerif),
        ("SansSerifBold", CharVariant::SansSerifBold),
        ("SansSerifItalic", CharVariant::SansSerifItalic),
        ("SansSerifBoldItalic", CharVariant::SansSerifBoldItalic),
        ("Monospace", CharVariant::Monospace),
        ("Circled", CharVariant::Circled),
        ("CircledNegative", CharVariant::CircledNegative),
        ("Squared", CharVariant::Squared),
        ("SquaredNegative", CharVariant::SquaredNegative),
        ("Superscript", CharVariant::Superscript),
        ("Subscript", CharVariant::Subscript),
        ("SmallCaps", CharVariant::SmallCaps),
        ("Custom", CharVariant::Custom(leet)),
    ];
    let mut s = SurfaceTester::new(50, variants.len() as u32);
    for (index, (name, variant)) in variants.iter().enumerate() {
        s.write_string(0, index as i32, name, CharAttribute::with_fore_color(Color::Gray), false);
        let format = TextFormatBuilder::new()
            .position(22, index as i32)
            .attribute(CharAttribute::with_color(Color::Yellow, Color::DarkBlue))
            .align(TextAlignment::Left)
            .char_variant(*variant)
            .build();
        s.write_text("Hello World 2026", &format);
    }
    //s.print(false);
    assert_eq!(s.compute_hash(), 0xD5D714C0333B5C59);
}

#[test]
fn check_text_format_set_char_variant() {
    fn star(_: char) -> char {
        '*'
    }
    let variants = [
        CharVariant::Uppercase,
        CharVariant::Lowercase,
        CharVariant::MathBold,
        CharVariant::MathItalic,
        CharVariant::MathBoldItalic,
        CharVariant::Script,
        CharVariant::ScriptBold,
        CharVariant::Fraktur,
        CharVariant::FrakturBold,
        CharVariant::DoubleStruck,
        CharVariant::SansSerif,
        CharVariant::SansSerifBold,
        CharVariant::SansSerifItalic,
        CharVariant::SansSerifBoldItalic,
        CharVariant::Monospace,
        CharVariant::Circled,
        CharVariant::CircledNegative,
        CharVariant::Squared,
        CharVariant::SquaredNegative,
        CharVariant::Superscript,
        CharVariant::Subscript,
        CharVariant::SmallCaps,
        CharVariant::Custom(star),
        CharVariant::None,
    ];
    let attr = CharAttribute::with_color(Color::Yellow, Color::DarkBlue);
    let mut format = TextFormatBuilder::new()
        .position(4, 9)
        .attribute(attr)
        .align(TextAlignment::Center)
        .wrap_type(WrapType::WordWrap(12))
        .build();
    assert!(matches!(format.char_variant, CharVariant::None));

    for variant in variants {
        format.set_char_variant(variant);
        assert_eq!(std::mem::discriminant(&format.char_variant), std::mem::discriminant(&variant));
        assert_eq!(format.char_variant.map('A'), variant.map('A'));
        assert_eq!(format.char_variant.map('0'), variant.map('0'));
        assert_eq!(format.x, 4);
        assert_eq!(format.y, 9);
        assert_eq!(format.char_attr, attr);
        assert_eq!(format.align, TextAlignment::Center);
        assert!(matches!(format.wrap_type, WrapType::WordWrap(12)));
    }
}

fn sprite_cell(sprite: &Sprite, x: u32, y: u32) -> Character {
    sprite.get(x, y).expect("sprite cell in range")
}

#[test]
fn check_sprite_new_is_filled_with_defaults() {
    let sprite = Sprite::new(3, 2);
    assert_eq!(sprite.size(), Size::new(3, 2));
    let blank = Character::default();
    for y in 0..2 {
        for x in 0..3 {
            assert_eq!(sprite_cell(&sprite, x, y), blank);
        }
    }
    assert!(sprite.get(3, 0).is_none());
    assert!(sprite.get(0, 2).is_none());
    assert!(sprite.get(u32::MAX, u32::MAX).is_none());
}

#[test]
fn check_sprite_new_clamps_dimensions() {
    let max_w = super::surface::MAX_SURFACE_WIDTH;
    let max_h = super::surface::MAX_SURFACE_HEIGHT;

    assert_eq!(Sprite::new(0, 0).size(), Size::new(1, 1));
    assert_eq!(Sprite::new(0, 4).size(), Size::new(1, 4));
    assert_eq!(Sprite::new(4, 0).size(), Size::new(4, 1));
    assert_eq!(Sprite::new(max_w + 1, 1).size(), Size::new(max_w, 1));
    assert_eq!(Sprite::new(1, max_h + 1).size(), Size::new(1, max_h));
    assert_eq!(Sprite::new(u32::MAX, 1).size(), Size::new(max_w, 1));
}

#[test]
fn check_sprite_set_get_and_clear() {
    let mut sprite = Sprite::new(2, 2);
    let a = Character::new('A', Color::Red, Color::Blue, CharFlags::Bold);
    let b = Character::new('B', Color::Yellow, Color::Black, CharFlags::Underline);
    sprite.set(0, 0, a);
    sprite.set(1, 1, b);
    sprite.set(2, 0, Character::with_char('X'));
    sprite.set(0, 5, Character::with_char('Y'));

    assert_eq!(sprite_cell(&sprite, 0, 0), a);
    assert_eq!(sprite_cell(&sprite, 1, 1), b);
    assert_eq!(sprite_cell(&sprite, 1, 0), Character::default());
    assert_eq!(sprite_cell(&sprite, 0, 1), Character::default());

    let fill = Character::new('.', Color::Green, Color::DarkRed, CharFlags::Italic);
    sprite.clear(fill);
    for y in 0..2 {
        for x in 0..2 {
            assert_eq!(sprite_cell(&sprite, x, y), fill);
        }
    }
    assert_eq!(sprite.size(), Size::new(2, 2));
}

#[test]
fn check_sprite_resize_fills_and_clamps() {
    let mut sprite = Sprite::new(3, 2);
    sprite.set(0, 0, Character::with_char('A'));
    sprite.set(2, 1, Character::with_char('B'));

    let fill = Character::new('#', Color::Aqua, Color::Black, CharFlags::Bold);
    sprite.resize(2, 1, fill);
    assert_eq!(sprite.size(), Size::new(2, 1));
    assert_eq!(sprite_cell(&sprite, 0, 0), fill);
    assert_eq!(sprite_cell(&sprite, 1, 0), fill);
    assert!(sprite.get(0, 1).is_none());
    assert!(sprite.get(2, 0).is_none());

    sprite.resize(3, 2, Character::with_char('+'));
    assert_eq!(sprite.size(), Size::new(3, 2));
    for y in 0..2 {
        for x in 0..3 {
            assert_eq!(sprite_cell(&sprite, x, y), Character::with_char('+'));
        }
    }

    let max_w = super::surface::MAX_SURFACE_WIDTH;
    sprite.resize(0, 0, fill);
    assert_eq!(sprite.size(), Size::new(1, 1));
    assert_eq!(sprite_cell(&sprite, 0, 0), fill);

    sprite.resize(max_w + 5, 1, fill);
    assert_eq!(sprite.size(), Size::new(max_w, 1));
    assert_eq!(sprite_cell(&sprite, 0, 0), fill);
    assert_eq!(sprite_cell(&sprite, max_w - 1, 0), fill);
}

#[test]
fn check_sprite_edit_reads_and_writes_cells() {
    let mut sprite = Sprite::new(3, 2);
    let kept = Character::new('Q', Color::White, Color::Blue, CharFlags::Bold);
    sprite.set(0, 0, kept);

    sprite.edit(|surface| {
        assert_eq!(surface.size(), Size::new(3, 2));
        assert_eq!(*surface.char(0, 0).unwrap(), kept);
        surface.write_char(2, 1, Character::new('W', Color::Red, Color::Black, CharFlags::Underline));
        surface.write_string(0, 1, "ab", CharAttribute::with_color(Color::Yellow, Color::DarkGreen), false);
    });

    assert_eq!(sprite.size(), Size::new(3, 2));
    assert_eq!(sprite_cell(&sprite, 0, 0), kept);
    assert_eq!(
        sprite_cell(&sprite, 2, 1),
        Character::new('W', Color::Red, Color::Black, CharFlags::Underline)
    );
    assert_eq!(
        sprite_cell(&sprite, 0, 1),
        Character::new('a', Color::Yellow, Color::DarkGreen, CharFlags::None)
    );
    assert_eq!(
        sprite_cell(&sprite, 1, 1),
        Character::new('b', Color::Yellow, Color::DarkGreen, CharFlags::None)
    );
    assert_eq!(sprite_cell(&sprite, 1, 0), Character::default());
}

#[test]
fn check_sprite_edit_follows_surface_resize() {
    let mut sprite = Sprite::new(4, 1);
    sprite.set(0, 0, Character::with_char('A'));

    sprite.edit(|surface| {
        surface.resize(Size::new(2, 3));
        surface.write_char(1, 2, Character::new('Z', Color::Pink, Color::DarkBlue, CharFlags::Bold));
    });

    assert_eq!(sprite.size(), Size::new(2, 3));
    assert_eq!(sprite_cell(&sprite, 0, 0), Character::default());
    assert_eq!(
        sprite_cell(&sprite, 1, 2),
        Character::new('Z', Color::Pink, Color::DarkBlue, CharFlags::Bold)
    );
    assert!(sprite.get(3, 0).is_none());
    assert!(sprite.get(0, 3).is_none());
}

fn paint_sprite(width: u32, height: u32) -> Sprite {
    let mut sprite = Sprite::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let code = char::from_u32('A' as u32 + x + y * width).unwrap();
            sprite.set(
                x,
                y,
                Character::new(code, Color::Red, Color::Blue, CharFlags::Bold),
            );
        }
    }
    sprite
}

#[test]
fn check_draw_sprite_places_rows() {
    let mut s = SurfaceTester::new(8, 5);
    s.clear(Character::with_char('.'));
    let sprite = paint_sprite(3, 2);

    s.draw_sprite(2, 1, &sprite);

    assert_eq!(*s.char(2, 1).unwrap(), Character::new('A', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(*s.char(3, 1).unwrap(), Character::new('B', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(*s.char(4, 1).unwrap(), Character::new('C', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(*s.char(2, 2).unwrap(), Character::new('D', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(*s.char(3, 2).unwrap(), Character::new('E', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(*s.char(4, 2).unwrap(), Character::new('F', Color::Red, Color::Blue, CharFlags::Bold));
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 5, 1), '.');
    assert_eq!(cell_code(&s, 2, 0), '.');
    assert_eq!(cell_code(&s, 2, 3), '.');
    assert_eq!(sprite_cell(&sprite, 0, 0).code, 'A');
    assert_eq!(sprite.size(), Size::new(3, 2));
}

#[test]
fn check_draw_sprite_clips_edges_and_does_not_wrap() {
    let mut s = SurfaceTester::new(6, 4);
    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    let sprite = paint_sprite(3, 2);

    s.draw_sprite(-1, -1, &sprite);
    assert_eq!(cell_code(&s, 0, 0), 'E');
    assert_eq!(cell_code(&s, 1, 0), 'F');
    assert_eq!(cell_code(&s, 2, 0), '.');
    assert_eq!(cell_code(&s, 0, 1), '.');

    s.clear(Character::new('.', Color::White, Color::Black, CharFlags::None));
    s.draw_sprite(4, 3, &sprite);
    assert_eq!(cell_code(&s, 4, 3), 'A');
    assert_eq!(cell_code(&s, 5, 3), 'B');
    assert_eq!(cell_code(&s, 0, 0), '.');
    assert_eq!(cell_code(&s, 3, 3), '.');

    let before = s.compute_hash();
    s.draw_sprite(6, 0, &sprite);
    s.draw_sprite(-3, 0, &sprite);
    s.draw_sprite(0, 4, &sprite);
    s.draw_sprite(0, -2, &sprite);
    assert_eq!(s.compute_hash(), before);
}

#[test]
fn check_draw_sprite_respects_clip_and_origin() {
    let mut s = SurfaceTester::new(8, 6);
    s.clear(Character::with_char('.'));
    let sprite = paint_sprite(3, 3);

    s.set_clip(2, 2, 3, 3);
    s.draw_sprite(1, 1, &sprite);
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 2, 2), 'E');
    assert_eq!(cell_code(&s, 3, 2), 'F');
    assert_eq!(cell_code(&s, 2, 3), 'H');
    assert_eq!(cell_code(&s, 3, 3), 'I');
    assert_eq!(cell_code(&s, 4, 2), '.');
    assert_eq!(cell_code(&s, 2, 4), '.');
    assert_eq!(*s.char(2, 2).unwrap(), Character::new('E', Color::Red, Color::Blue, CharFlags::Bold));

    let before = s.compute_hash();
    s.set_clip(5, 0, 4, 2);
    s.draw_sprite(0, 0, &sprite);
    assert_eq!(s.compute_hash(), before);

    s.reset_clip();
    s.clear(Character::with_char('.'));
    s.set_origin(2, 1);
    s.draw_sprite(0, 0, &sprite);
    assert_eq!(cell_code(&s, 1, 1), '.');
    assert_eq!(cell_code(&s, 2, 0), '.');
    assert_eq!(cell_code(&s, 2, 1), 'A');
    assert_eq!(cell_code(&s, 4, 1), 'C');
    assert_eq!(cell_code(&s, 2, 3), 'G');
    assert_eq!(cell_code(&s, 5, 1), '.');
}

#[test]
fn check_draw_sprite_uses_character_merge() {
    let mut s = SurfaceTester::new(4, 2);
    s.clear(Character::new('.', Color::Yellow, Color::DarkBlue, CharFlags::Italic));
    let mut sprite = Sprite::new(2, 1);
    sprite.set(0, 0, Character::with_char('X'));
    sprite.set(1, 0, Character::new('Y', Color::Green, Color::Transparent, CharFlags::Bold));

    s.draw_sprite(1, 0, &sprite);

    assert_eq!(
        *s.char(1, 0).unwrap(),
        Character::new('X', Color::Yellow, Color::DarkBlue, CharFlags::None)
    );
    assert_eq!(
        *s.char(2, 0).unwrap(),
        Character::new('Y', Color::Green, Color::DarkBlue, CharFlags::Bold)
    );
    assert_eq!(cell_code(&s, 0, 0), '.');
    assert_eq!(cell_code(&s, 3, 0), '.');
}

#[test]
fn check_sprite_rect() {
    let mut sprite = Sprite::new(4,3);
    sprite.clear(char!("x,red,yellow"));
    sprite.edit(|s| s.draw_rect(Rect::new(0,0,3,2), LineType::Double, charattr!("w,dg")));
    let mut s = SurfaceTester::new(10, 10);
    s.draw_sprite(2, 1, &sprite);
    //s.print(false);
    assert_eq!(s.compute_hash(), 0x2E860C3ED8792281);
}

#[test]
fn check_size_is_valid() {
    assert!(!Size::ZERO.is_valid());
    assert!(Size::new(1, 1).is_valid());
    assert!(Size::new(1, 2).is_valid());
    assert!(Size::new(2, 1).is_valid());
    assert!(Size::new(2, 2).is_valid());
    assert!(!Size::new(0, 0).is_valid());
    assert!(!Size::new(0, 1).is_valid());
    assert!(!Size::new(1, 0).is_valid());
}

#[cfg(feature = "TCIF")]
fn encode_tcif(width: u16, height: u16, cells: &[tcif::Cell]) -> Vec<u8> {
    assert_eq!(cells.len(), width as usize * height as usize);
    let mut obj = tcif::TCIFObject::new(width, height, tcif::Cell::default());
    if width > 0 {
        for (i, cell) in cells.iter().enumerate() {
            let x = (i % width as usize) as u16;
            let y = (i / width as usize) as u16;
            *obj.cell_mut(x, y).unwrap() = *cell;
        }
    }
    tcif::encode(&obj)
}

#[cfg(feature = "TCIF")]
#[test]
fn check_character_from_tcif_maps_palette_colors() {
    for index in 0..16u8 {
        let cell = tcif::Cell::new('A', tcif::CellColor::Index16(index), tcif::CellColor::Index16(15 - index));
        let ch = Character::from_tcif(&cell);
        assert_eq!(ch.code, 'A');
        assert_eq!(ch.foreground, Color::from_value(index).unwrap());
        assert_eq!(ch.background, Color::from_value(15 - index).unwrap());
        assert_eq!(ch.flags, CharFlags::None);
    }
}

#[cfg(feature = "TCIF")]
#[test]
fn check_character_from_tcif_rejects_palette_indexes_past_15() {
    for index in [16u8, 17, 255] {
        let cell = tcif::Cell::new('A', tcif::CellColor::Index16(index), tcif::CellColor::Index16(index));
        let ch = Character::from_tcif(&cell);
        assert_eq!(ch.foreground, Color::Transparent);
        assert_eq!(ch.background, Color::Transparent);
    }
}

#[cfg(feature = "TCIF")]
#[test]
fn check_character_from_tcif_maps_rgb_colors() {
    let cell = tcif::Cell::new('R', tcif::CellColor::RGB(255, 0, 0), tcif::CellColor::RGB(0, 128, 255));
    let ch = Character::from_tcif(&cell);
    assert_eq!(ch.code, 'R');
    assert_eq!(ch.foreground, Color::from_rgb(255, 0, 0));
    assert_eq!(ch.background, Color::from_rgb(0, 128, 255));
    #[cfg(not(feature = "TRUE_COLORS"))]
    {
        assert_eq!(ch.foreground, Color::Red);
        assert_eq!(ch.background, Color::Aqua);
    }
    #[cfg(feature = "TRUE_COLORS")]
    {
        assert_eq!(ch.foreground, Color::RGB(255, 0, 0));
        assert_eq!(ch.background, Color::RGB(0, 128, 255));
    }
}

#[cfg(feature = "TCIF")]
#[test]
fn check_character_from_tcif_uses_transparent_defaults_for_missing_fields() {
    let ch = Character::from_tcif(&tcif::Cell::default());
    assert_eq!(
        ch,
        Character {
            code: '\0',
            foreground: Color::Transparent,
            background: Color::Transparent,
            flags: CharFlags::None,
        }
    );

    let mut foreground_only = tcif::Cell::default();
    foreground_only.set_character('Z');
    foreground_only.set_foreground(tcif::CellColor::Index16(12));
    assert_eq!(
        Character::from_tcif(&foreground_only),
        Character::new('Z', Color::Red, Color::Transparent, CharFlags::None)
    );

    let mut background_only = tcif::Cell::default();
    background_only.set_background(tcif::CellColor::Index16(1));
    assert_eq!(
        Character::from_tcif(&background_only),
        Character::new('\0', Color::Transparent, Color::DarkBlue, CharFlags::None)
    );
}

#[cfg(feature = "TCIF")]
#[test]
fn check_character_from_tcif_maps_attributes() {
    const PAIRS: &[(tcif::CellAttribute, CharFlags)] = &[
        (tcif::CellAttribute::Bold, CharFlags::Bold),
        (tcif::CellAttribute::Italic, CharFlags::Italic),
        (tcif::CellAttribute::Underline, CharFlags::Underline),
        (tcif::CellAttribute::CurlyUnderline, CharFlags::CurlyUnderline),
        (tcif::CellAttribute::DottedUnderline, CharFlags::DottedUnderline),
        (tcif::CellAttribute::DoubleUnderline, CharFlags::DoubleUnderline),
        (tcif::CellAttribute::StrikeThrough, CharFlags::StrikeThrough),
    ];

    let mut combined_attr = tcif::CellAttribute::None;
    let mut combined_flags = CharFlags::None;
    for (attribute, flag) in PAIRS {
        let cell = tcif::Cell::new('A', tcif::CellColor::Index16(15), tcif::CellColor::Index16(0)).with_attribute(*attribute);
        assert_eq!(Character::from_tcif(&cell).flags, *flag);
        combined_attr |= *attribute;
        combined_flags |= *flag;
    }

    let cell = tcif::Cell::new('你', tcif::CellColor::Index16(14), tcif::CellColor::Index16(4)).with_attribute(combined_attr);
    let ch = Character::from_tcif(&cell);
    assert_eq!(ch.code, '你');
    assert_eq!(ch.foreground, Color::Yellow);
    assert_eq!(ch.background, Color::DarkRed);
    assert_eq!(ch.flags, combined_flags);
}

#[cfg(feature = "TCIF")]
#[test]
fn check_sprite_from_tcif_places_cells_in_row_major_order() {
    let cells = [
        tcif::Cell::new('A', tcif::CellColor::Index16(12), tcif::CellColor::Index16(0)).with_attribute(tcif::CellAttribute::Bold),
        tcif::Cell::new('B', tcif::CellColor::Index16(14), tcif::CellColor::Index16(1)),
        tcif::Cell::new('你', tcif::CellColor::RGB(255, 0, 0), tcif::CellColor::Index16(15))
            .with_attribute(tcif::CellAttribute::Underline | tcif::CellAttribute::Italic),
        {
            let mut cell = tcif::Cell::new('D', tcif::CellColor::Index16(10), tcif::CellColor::Index16(4));
            cell.clear_foreground();
            cell
        },
        tcif::Cell::default(),
        tcif::Cell::new('F', tcif::CellColor::Index16(15), tcif::CellColor::Index16(0)).with_attribute(
            tcif::CellAttribute::Bold
                | tcif::CellAttribute::Italic
                | tcif::CellAttribute::Underline
                | tcif::CellAttribute::CurlyUnderline
                | tcif::CellAttribute::DottedUnderline
                | tcif::CellAttribute::DoubleUnderline
                | tcif::CellAttribute::StrikeThrough,
        ),
    ];

    let sprite = Sprite::from_tcif(&encode_tcif(3, 2, &cells)).unwrap();
    assert_eq!(sprite.size(), Size::new(3, 2));
    for (i, cell) in cells.iter().enumerate() {
        let x = (i % 3) as u32;
        let y = (i / 3) as u32;
        assert_eq!(sprite_cell(&sprite, x, y), Character::from_tcif(cell));
    }
    assert!(sprite.get(3, 0).is_none());
    assert!(sprite.get(0, 2).is_none());
}

#[cfg(feature = "TCIF")]
#[test]
fn check_sprite_from_tcif_clamps_an_empty_image() {
    let sprite = Sprite::from_tcif(&encode_tcif(0, 0, &[])).unwrap();
    assert_eq!(sprite.size(), Size::new(1, 1));
    assert_eq!(sprite_cell(&sprite, 0, 0), Character::default());

    let wide = Sprite::from_tcif(&encode_tcif(4, 0, &[])).unwrap();
    assert_eq!(wide.size(), Size::new(4, 1));
    assert_eq!(sprite_cell(&wide, 3, 0), Character::default());
}

#[cfg(feature = "TCIF")]
fn tcif_error(buffer: &[u8]) -> tcif::Error {
    match Sprite::from_tcif(buffer) {
        Ok(_) => panic!("expected a TCIF decode error"),
        Err(error) => error,
    }
}

#[cfg(feature = "TCIF")]
#[test]
fn check_sprite_from_tcif_rejects_invalid_buffers() {
    assert_eq!(tcif_error(&[]), tcif::Error::HeaderTooShort);
    assert_eq!(tcif_error(&[0; 11]), tcif::Error::HeaderTooShort);

    let mut bad_magic = encode_tcif(1, 1, &[tcif::Cell::new('A', tcif::CellColor::Index16(15), tcif::CellColor::Index16(0))]);
    bad_magic[0] = b'X';
    assert_eq!(tcif_error(&bad_magic), tcif::Error::InvalidMagicNumber);

    let mut truncated = encode_tcif(1, 1, &[tcif::Cell::new('A', tcif::CellColor::Index16(15), tcif::CellColor::Index16(0))]);
    truncated.pop();
    assert_eq!(tcif_error(&truncated), tcif::Error::UnexpectedEndOfData);

    let mut trailing = encode_tcif(1, 1, &[tcif::Cell::new('A', tcif::CellColor::Index16(15), tcif::CellColor::Index16(0))]);
    trailing.push(0);
    assert_eq!(tcif_error(&trailing), tcif::Error::TrailingData);
}