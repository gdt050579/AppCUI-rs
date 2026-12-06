use super::common::*;
use appcui::prelude::*;
use rand::Rng;
use std::time::Instant;

#[derive(Default, Copy, Clone)]
pub struct Number {
    pub rect: Rect,
    pub value: u8,
}

pub struct GameScene {
    numbers: [Number; 25],
    over_id: Option<usize>,
    next_number: u8,
    start_time: Instant,
    duration: u64,
}

impl GameScene {
    pub fn new() -> Self {
        Self {
            numbers: [Number::default(); 25],
            over_id: None,
            next_number: 0,
            start_time: Instant::now(),
            duration: 0,
        }
    }
}
impl GameScene {
    fn get_number_id(&self, point: Point) -> Option<usize> {
        for (id, number) in self.numbers.iter().enumerate() {
            if number.rect.contains(point) {
                return Some(id);
            }
        }
        None
    }
    fn reposition(&mut self, ctx: &mut Ctx) {
        let size = ctx.scene_size();
        let w = (size.width / 5).max(4); // at least 4
        let h = ((size.height.saturating_sub(4)) / 5).max(3); // at least 3
        let s_x = (size.width as i32 - (w * 5) as i32) / 2;
        let s_y = (size.height as i32 - (h * 5) as i32) / 2;
        for x in 0..5 {
            for y in 0..5 {
                let id = x + y * 5;
                self.numbers[id].rect = Rect::with_size(x as i32 * w as i32 + s_x, y as i32 * h as i32 + s_y, w as u16, h as u16);
            }
        }
    }
}
impl Scene<MyData, MyScene> for GameScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ', gray, black"));
        let over_id = self.over_id.unwrap_or(usize::MAX);
        for (id, number) in self.numbers.iter().enumerate() {
            if number.value == 0 {
                continue;
            }
            let attr = if id == over_id { charattr!("aqua,black") } else { charattr!("w,black") };
            surface.draw_rect(number.rect, LineType::SingleRound, attr);
            let mut buf = [number.value / 10 + 48, number.value % 10 + 48];
            if number.value < 10 {
                buf[0] = 32;
            }
            let c = number.rect.center();
            surface.write_ascii(c.x - 1, c.y, &buf, charattr!("w,black"), false);
        }
        let sec = self.duration / 1000;
        let min = (sec / 60) as u8;
        let sec = (sec % 60) as u8;
        let mut buf = [b'0'; 9];
        buf[0] = min / 10 + 48;
        buf[1] = min % 10 + 48;
        buf[2] = b':';
        buf[3] = sec / 10 + 48;
        buf[4] = sec % 10 + 48;
        buf[5] = b'.';
        buf[6] = (self.duration % 1000 / 100 + 48) as u8;
        buf[7] = (self.duration % 100 / 10 + 48) as u8;
        buf[8] = (self.duration % 10 + 48) as u8;
        surface.write_ascii(
            (ctx.scene_size().width as i32 - 9) / 2,
            1,
            buf.as_slice(),
            charattr!("green,black"),
            false,
        );
    }
    fn on_enter(&mut self, ctx: &mut Context<MyData, MyScene>) {
        self.reposition(ctx);
        for (index, number) in self.numbers.iter_mut().enumerate() {
            number.value = index as u8 + 1;
        }
        // shuffle
        for i in 0..25 {
            let j = rand::thread_rng().gen_range(0..25);
            let value = self.numbers[i].value;
            self.numbers[i].value = self.numbers[j].value;
            self.numbers[j].value = value;
        }
        self.over_id = None;
        self.next_number = 1;
        self.start_time = Instant::now();
    }
    fn on_mouse_event(&mut self, ctx: &mut Context<MyData, MyScene>, ev: &MouseEvent) {
        match ev {
            MouseEvent::Over(point) => self.over_id = self.get_number_id(*point),
            MouseEvent::Released(dt) => {
                if let Some(id) = self.get_number_id(Point::new(dt.x, dt.y)) {
                    if self.numbers[id].value == self.next_number {
                        self.numbers[id].value = 0;
                        self.next_number += 1;
                        if self.next_number > 25 {
                            ctx.data_mut().duration = self.start_time.elapsed().as_millis() as u64;
                            ctx.data_mut().best_time = ctx.data_mut().best_time.min(ctx.data_mut().duration);
                            ctx.goto_scene(MyScene::Result);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    fn on_update(&mut self, _: &mut Context<MyData, MyScene>, _: u64) {
        self.duration = self.start_time.elapsed().as_millis() as u64;
    }
    fn on_resize(&mut self, ctx: &mut Context<MyData, MyScene>, _: Size) {
        self.reposition(ctx);
    }
}
