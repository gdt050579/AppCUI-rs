use super::common::*;
use super::logic::*;
use appcui::prelude::*;

fn brick_char(row: usize) -> Character {
    match row {
        0 => char!("' ',back:red"),
        1 => char!("' ',back:olive"),
        2 => char!("' ',back:yellow"),
        3 => char!("' ',back:green"),
        4 => char!("' ',back:aqua"),
        _ => char!("' ',back:magenta"),
    }
}

pub struct PlayScene {
    game: Breakout,
}

impl PlayScene {
    pub fn new() -> Self {
        Self { game: Breakout::new() }
    }
    /// How many terminal cells one board cell takes (`SceneSize::Fit` gives a whole multiple).
    fn scale(size: Size) -> i32 {
        ((size.width as i32 / WIDTH).min(size.height as i32 / HEIGHT)).max(1)
    }
    fn publish(&self, ctx: &mut Ctx) {
        let data = ctx.data_mut();
        data.score = self.game.score();
        data.lives = self.game.lives();
        data.level = self.game.level();
        data.high_score = data.high_score.max(self.game.score());
    }
}

impl Scene<GameData, Screens> for PlayScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        let s = Self::scale(ctx.scene_size());
        let data = ctx.data();
        let hud = format!(
            "Score {}   Lives {}   Level {}   Best {}",
            data.score, data.lives, data.level, data.high_score
        );
        surface.write_string(1, 0, &hud, charattr!("w,black"), false);

        for row in 0..ROWS {
            for col in 0..COLS {
                if self.game.has_brick(row, col) {
                    let x = col as i32 * BRICK_W * s;
                    let y = (BRICKS_TOP + row as i32) * s;
                    surface.fill_rect(Rect::with_size(x, y, (BRICK_W * s - 1).max(1) as u16, s as u16), brick_char(row));
                }
            }
        }
        let left = (self.game.paddle_center() - PADDLE_W / 2) * s;
        surface.fill_rect(
            Rect::with_size(left, PADDLE_Y * s, (PADDLE_W * s) as u16, s as u16),
            char!("' ',back:white"),
        );
        let (bx, by) = self.game.ball();
        surface.write_char(bx * s + s / 2, by * s + s / 2, char!("O,yellow,black"));
        if !self.game.is_launched() {
            let text = b"Space: launch";
            surface.write_ascii(
                (WIDTH * s - text.len() as i32) / 2,
                (PADDLE_Y - 4) * s,
                text,
                charattr!("gray,black"),
                false,
            );
        }
    }

    fn on_enter(&mut self, ctx: &mut Ctx) {
        self.game = Breakout::new();
        ctx.data_mut().won = false;
        self.publish(ctx);
    }

    fn on_exit(&mut self, _ctx: &mut Ctx) {
        // the board is rebuilt by the next on_enter
        self.game = Breakout::new();
    }

    fn on_update(&mut self, ctx: &mut Ctx, _ticks: u64) {
        let event = self.game.step();
        self.publish(ctx);
        match event {
            Event::GameOver => {
                ctx.data_mut().won = false;
                ctx.goto_scene(Screens::End);
            }
            Event::Won => {
                ctx.data_mut().won = true;
                ctx.goto_scene(Screens::End);
            }
            _ => {}
        }
    }

    fn on_key_pressed(&mut self, _ctx: &mut Ctx, key: Key, _: char) {
        match key.value() {
            key!("Left") | key!("A") => self.game.move_paddle(-2),
            key!("Right") | key!("D") => self.game.move_paddle(2),
            key!("Space") => self.game.launch(),
            _ => {}
        }
    }

    fn on_mouse_event(&mut self, ctx: &mut Ctx, ev: &MouseEvent) {
        let s = Self::scale(ctx.scene_size());
        match ev {
            MouseEvent::Over(point) => self.game.set_paddle_center(point.x / s),
            MouseEvent::Drag(data) => self.game.set_paddle_center(data.x / s),
            MouseEvent::Released(_) => self.game.launch(),
            _ => {}
        }
    }

    fn on_resize(&mut self, _ctx: &mut Ctx, _new_size: Size) {
        self.game.clamp();
    }
}
