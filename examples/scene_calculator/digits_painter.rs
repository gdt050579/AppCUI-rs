use appcui::immediate::{Painter, State, StateAttr};
use appcui::prelude::*;

const DIGITS: [[&str; 5]; 10] = [
    ["┌───┐", "│   │", "│   │", "│   │", "└───┘"],
    ["    ┐", "    │", "    │", "    │", "    ┘"],
    ["┌───┐", "    │", "┌───┘", "│    ", "└───┘"],
    ["┌───┐", "    │", " ───┤", "    │", "└───┘"],
    ["┌   ┐", "│   │", "└───┤", "    │", "    ┘"],
    ["┌───┐", "│    ", "└───┐", "    │", "└───┘"],
    ["┌───┐", "│    ", "├───┐", "│   │", "└───┘"],
    ["┌───┐", "    │", "    │", "    │", "    ┘"],
    ["┌───┐", "│   │", "├───┤", "│   │", "└───┘"],
    ["┌───┐", "│   │", "└───┤", "    │", "└───┘"],
];
const MINUS: [&str; 5] = ["     ", "     ", "╶───╴", "     ", "     "];
const DOT: [&str; 5] = [" ", " ", " ", " ", "▪"];
const ERROR: [&str; 5] = ["┌────", "│    ", "├─── ", "│    ", "└────"];

pub const DIGIT_HEIGHT: u32 = 5;
pub const DIGIT_WIDTH: u32 = 5;
pub const DIGIT_SPACING: u32 = 1;

fn glyph(ch: char) -> Option<&'static [&'static str; 5]> {
    match ch {
        '0'..='9' => Some(&DIGITS[ch as usize - '0' as usize]),
        '-' => Some(&MINUS),
        '.' => Some(&DOT),
        'E' => Some(&ERROR),
        _ => None,
    }
}
fn glyph_width(g: &[&str; 5]) -> i32 {
    g.iter().map(|line| line.chars().count()).max().unwrap_or(0) as i32
}

pub struct DigitsPainter {
    digit_attr: StateAttr,
    frame_attr: StateAttr,
}
impl DigitsPainter {
    pub fn new(digit_attr: StateAttr, frame_attr: StateAttr) -> Self {
        Self { digit_attr, frame_attr }
    }
}
impl Painter for DigitsPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let digit_attr = self.digit_attr.get(state);
        let frame_attr = self.frame_attr.get(state);
        let rect = Rect::with_point_and_size(Point::ORIGIN, size);
        surface.fill_rect(rect, Character::with_attributes(' ', frame_attr));
        surface.draw_rect(rect, LineType::SingleRound, frame_attr);

        let left = 2;
        let mut x = size.width as i32 - 3;
        let y = (size.height as i32 - DIGIT_HEIGHT as i32) / 2;
        for ch in state.text().unwrap_or("").chars().rev() {
            let Some(g) = glyph(ch) else { continue };
            let w = glyph_width(g);
            if x - w + 1 < left {
                break;
            }
            for (row, line) in g.iter().enumerate() {
                for (col, c) in line.chars().enumerate() {
                    if c != ' ' {
                        surface.write_char(x - w + 1 + col as i32, y + row as i32, Character::with_attributes(c, digit_attr));
                    }
                }
            }
            x -= w + DIGIT_SPACING as i32;
        }
    }
}
