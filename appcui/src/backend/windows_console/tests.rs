use super::implementation::copy_row;
use crate::backend::utils::win32::structs::CHAR_INFO;
use crate::graphics::*;

/// Copies a row and returns the text that the console receives.
fn console_text(row: &str) -> String {
    let row: Vec<Character> = row.chars().map(|c| Character::new(c, Color::White, Color::Black, CharFlags::None)).collect();
    let mut out = vec![CHAR_INFO::default(); row.len() * 2];
    let used = copy_row(&row, &mut out);
    let codes: Vec<u16> = out[..used].iter().map(|c| c.code).collect();
    String::from_utf16(&codes).unwrap()
}

#[test]
fn check_row_without_surrogates() {
    assert_eq!(console_text("|plain text ▶|"), "|plain text ▶|");
    assert_eq!(console_text("|a\0b|"), "|a b|");
}

#[test]
fn check_wide_character_covers_the_next_cell() {
    assert_eq!(console_text("|🦆 duck |"), "|🦆duck |");
    assert_eq!(console_text("|🦆\0duck |"), "|🦆duck |");
    // same as the ANSI backends: the next cell is under the emoji
    assert_eq!(console_text("|🦆duck |"), "|🦆uck |");
}

#[test]
fn check_one_cell_character_does_not_drop_the_next_one() {
    // the extra cell of the pair replaces a blank, so the right margin stays in place
    assert_eq!(console_text("|𝐀bc  |"), "|𝐀bc |");
    assert_eq!(console_text("|𝐀bc then text  |"), "|𝐀bc then text |");
    assert_eq!(console_text("|𝐇𝐞𝐥𝐥𝐨 world     |"), "|𝐇𝐞𝐥𝐥𝐨world |");
    assert_eq!(console_text("|𝄞\0clef|"), "|𝄞clef|");
}

#[test]
fn check_one_cell_character_without_a_blank_after_it() {
    // nothing to replace: the row becomes longer, and the console cuts it at the right margin
    assert_eq!(console_text("𝐀bc"), "𝐀bc");
    assert_eq!(console_text("ab𝐀"), "ab𝐀");
    // a single space between two words is kept
    assert_eq!(console_text("𝐀bc de"), "𝐀bc de");
}

#[test]
fn check_wide_and_one_cell_characters_on_the_same_row() {
    assert_eq!(console_text("|𝐀b🦆 c  |"), "|𝐀b🦆c |");
    assert_eq!(console_text("|🦆 𝐀bc  |"), "|🦆𝐀bc |");
}

#[test]
fn check_surrogate_pair_attributes() {
    let row = [
        Character::new('𝐀', Color::Yellow, Color::DarkBlue, CharFlags::Underline),
        Character::new('b', Color::White, Color::Black, CharFlags::None),
    ];
    let mut out = [CHAR_INFO::default(); 4];
    assert_eq!(copy_row(&row, &mut out), 3);
    assert_eq!(out[0].attr, 0x801E);
    assert_eq!(out[1].attr, 0x801E);
    assert_eq!(out[2].attr, 0x000F);
}
