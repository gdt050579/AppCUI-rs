use super::common::*;
use appcui::prelude::*;
use appcui::scene::*;

pub struct ResultScene;

impl ResultScene {
    pub fn new() -> Self {
        Self
    }
}
impl Scene<MyData, MyScene> for ResultScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.clear(char!("' ',white,black"));
        let cx = ctx.scene_size().width as i32 / 2;
        let cy = ctx.scene_size().height as i32 / 2;
        let sec = ctx.shared_data().duration / 1000;
        let min = (sec / 60) as u8;
        let sec = (sec % 60) as u8;
        let mut buf = [b'0'; 9];
        buf[0] = min / 10 + 48;
        buf[1] = min % 10 + 48;
        buf[2] = b':';
        buf[3] = sec / 10 + 48;
        buf[4] = sec % 10 + 48;
        buf[5] = b'.';
        buf[6] = (ctx.shared_data().duration % 1000 / 100 + 48) as u8;
        buf[7] = (ctx.shared_data().duration % 100 / 10 + 48) as u8;
        buf[8] = (ctx.shared_data().duration % 10 + 48) as u8;
        surface.write_ascii(cx - 4, cy, buf.as_slice(), charattr!("white,black"), false);
        surface.write_ascii(cx - 13, cy + 2, b"Press any key to continue", charattr!("gray,black"), false);
    }
    
    fn on_key_pressed(&mut self, ctx: &mut Ctx, _: Key, _: char) {
        ctx.goto_scene(MyScene::Main);
    }
}
