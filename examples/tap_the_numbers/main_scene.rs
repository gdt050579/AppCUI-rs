use super::common::*;
use appcui::prelude::*;

pub struct MainScene {
    over_start: bool,
}

impl MainScene {
    pub fn new() -> Self {
        Self { over_start: false }
    }
}
impl Scene<MyData, MyScene> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        let size = ctx.scene_size();
        surface.draw_rect(
            Rect::with_point_and_size(Point::ORIGIN, size),
            LineType::SingleRound,
            charattr!("y,black"),
        );
        surface.write_ascii((size.width / 2) as i32 - 7, 2, b"Tap The Numbers", charattr!("r,black"), false);
        let cx = (size.width / 2) as i32;
        let cy = (size.height / 2) as i32;
        let attr = if self.over_start {
            charattr!("w,black")
        } else {
            charattr!("aqua,black")
        };
        surface.draw_rect(Rect::with_alignment(cx, cy, 8, 3, RectAlignment::Center), LineType::SingleRound, attr);
        surface.write_ascii(cx - 2, cy, b"Play", attr, false);
    }

    fn on_mouse_event(&mut self, ctx: &mut Context<MyData, MyScene>, ev: &MouseEvent) {
        let size = ctx.scene_size();
        let cx = (size.width / 2) as i32;
        let cy = (size.height / 2) as i32;
        let r = Rect::with_alignment(cx, cy, 8, 3, RectAlignment::Center);
        match ev {
            MouseEvent::Over(point) => self.over_start = r.contains(*point),
            MouseEvent::Released(dt) if r.contains(Point::new(dt.x, dt.y)) => {
                ctx.goto_scene(MyScene::Game);
            }
            _ => {}
        }
    }

    fn on_key_pressed(&mut self, ctx: &mut Context<MyData, MyScene>, key: Key, _: char) {
        if key.value() == key!("Q") {
            ctx.close();
        }
    }
}
