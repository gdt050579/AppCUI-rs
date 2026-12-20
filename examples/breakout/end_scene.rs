use super::common::*;
use appcui::prelude::*;

pub struct EndScene;

impl EndScene {
    pub fn new() -> Self {
        Self
    }
}

impl Scene<GameData, Screens> for EndScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        let size = ctx.scene_size();
        let cx = size.width as i32 / 2;
        let cy = size.height as i32 / 2;
        surface.draw_rect(
            Rect::with_point_and_size(Point::ORIGIN, size),
            LineType::SingleRound,
            charattr!("y,black"),
        );
        let data = ctx.data();
        let (title, attr) = if data.won {
            ("YOU WIN", charattr!("green,black"))
        } else {
            ("GAME OVER", charattr!("r,black"))
        };
        surface.write_string(cx - title.len() as i32 / 2, cy - 4, title, attr, false);
        let score = format!("Score: {}", data.score);
        surface.write_string(cx - score.len() as i32 / 2, cy - 1, &score, charattr!("w,black"), false);
        let high = format!("High score: {}", data.high_score);
        surface.write_string(cx - high.len() as i32 / 2, cy, &high, charattr!("w,black"), false);
        surface.write_ascii(cx - 12, cy + 3, b"Enter: play again   Q: quit", charattr!("gray,black"), false);
    }

    fn on_key_pressed(&mut self, ctx: &mut Ctx, key: Key, _: char) {
        match key.value() {
            key!("Enter") => ctx.goto_scene(Screens::Play),
            key!("Q") => ctx.close(),
            _ => {}
        }
    }
}
