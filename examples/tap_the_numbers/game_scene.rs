use super::common::*;
use appcui::prelude::*;
use appcui::scene::*;

#[derive(Default, Copy, Clone)]
pub struct Number {
    pub rect: Rect,
    pub number: u8,
}

pub struct GameScene {
    numbers: [Number; 25],
    over_id: Option<usize>,
}

impl GameScene {
    pub fn new() -> Self {
        Self {
            numbers: [Number::default(); 25],
            over_id: None,
        }
    }
}
impl Scene<MyData, MyScene> for GameScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        for number in &self.numbers {
            surface.draw_rect(number.rect, LineType::SingleRound, charattr!("w,black"));
            let buf = [number.number / 10 + 48, number.number % 10 + 48];
            surface.write_ascii(number.rect.left() + 1, number.rect.top() + 1, &buf, charattr!("w,black"), false);
        }
    }
    fn on_enter(&mut self, ctx: &mut Context<MyData, MyScene>) {
        let size = ctx.scene_size();
        let s_x = ((size.width - 4 * 5) / 2) as i32;
        let s_y = ((size.height - 3 * 5) / 2) as i32;
        for x in 0..5 {
            for y in 0..5 {
                let id = x + y * 5;
                self.numbers[id].rect = Rect::with_size(x as i32 * 4 + s_x, y as i32 * 3 + s_y, 4, 3);
                self.numbers[id].number = id as u8 + 1;
            }
        }
    }
}
