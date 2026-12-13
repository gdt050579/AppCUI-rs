use crate::digits;
use appcui::immediate::{Painter, State};
use appcui::prelude::*;

pub struct ClockPainter {
    seconds: u64,
    paused: bool,
}
impl ClockPainter {
    pub fn new() -> Self {
        Self { seconds: 0, paused: false }
    }
    pub fn set_time(&mut self, seconds: u64, paused: bool) {
        self.seconds = seconds;
        self.paused = paused;
    }
}
impl Painter for ClockPainter {
    fn paint(&self, surface: &mut Surface, _size: Size, _state: State) {
        let attr = if self.paused { charattr!("red,black") } else { charattr!("white,black") };
        surface.clear(char!("' ',white,black"));
        let sec = self.seconds % 60;
        let min = self.seconds / 60;
        surface.write_string(3, 0, digits::digit_to_text(((min / 10).min(9)) as u8), attr, true);
        surface.write_string(8, 0, digits::digit_to_text((min % 10) as u8), attr, true);
        surface.write_string(18, 0, digits::digit_to_text((sec / 10) as u8), attr, true);
        surface.write_string(23, 0, digits::digit_to_text((sec % 10) as u8), attr, true);
        if (self.seconds & 1) == 0 {
            let colon = charattr!("gray,black");
            surface.draw_rect(Rect::with_size(14, 1, 3, 2), LineType::Single, colon);
            surface.draw_rect(Rect::with_size(14, 4, 3, 2), LineType::Single, colon);
        }
    }
}
