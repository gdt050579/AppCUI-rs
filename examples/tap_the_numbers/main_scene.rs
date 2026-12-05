use appcui::scene::*;
use appcui::prelude::*;
use super::common::*;

pub struct MainScene {
    over_start: bool
}

impl MainScene {
    pub fn new() -> Self {
        Self {
            over_start: false
        }
    }
}
impl Scene<MyData, MyScene> for MainScene {
    fn on_paint(&self, ctx: &Ctx, surface: &mut Surface) {
        surface.write_string(0, 0, "Main Scene", charattr!("white"), false);
    }
}