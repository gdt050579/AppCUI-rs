use super::common::*;
use appcui::prelude::*;

pub struct MenuScene;

impl MenuScene {
    pub fn new() -> Self {
        Self
    }
}

impl Scene<GameData, Screens> for MenuScene {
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
        surface.write_ascii(cx - 4, cy - 4, b"BREAKOUT", charattr!("r,black"), false);
        surface.write_ascii(cx - 9, cy - 1, b"Enter: start the game", charattr!("w,black"), false);
        surface.write_ascii(cx - 9, cy, b"Q: quit", charattr!("w,black"), false);
        surface.write_ascii(cx - 14, cy + 3, b"Left/Right or A/D or mouse: move", charattr!("gray,black"), false);
        surface.write_ascii(cx - 14, cy + 4, b"Space: launch the ball", charattr!("gray,black"), false);
        if ctx.data().high_score > 0 {
            let text = format!("High score: {}", ctx.data().high_score);
            surface.write_string(cx - text.len() as i32 / 2, cy + 7, &text, charattr!("green,black"), false);
        }
    }

    fn on_key_pressed(&mut self, ctx: &mut Ctx, key: Key, _: char) {
        match key.value() {
            key!("Enter") => ctx.goto_scene(Screens::Play),
            key!("Q") => ctx.close(),
            _ => {}
        }
    }
}
