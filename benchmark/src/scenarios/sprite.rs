use crate::{
    benchmark::{Benchmark, TestsList},
    params::Params,
};
use appcui::prelude::*;

struct TestSpriteWriteChar {
    sprite: Sprite,
}
impl Benchmark for TestSpriteWriteChar {
    fn init(&mut self, params: &Params) {
        self.sprite = Sprite::new(params.screen_size.width, params.screen_size.height);
    }
    fn run(&mut self, _params: &Params) {
        let size = self.sprite.size();
        for x in 0..size.width {
            for y in 0..size.height {
                self.sprite.set(x, y, char!("A,white,black"));
            }
        }
    }
    fn name(&self) -> &'static str {
        "Sprite::set"
    }
    fn description(&self) -> &'static str {
        "Fill a sprite with a character"
    }
    fn size(&self) -> Size {
        self.sprite.size()
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestSpriteWriteChar { sprite: Sprite::new(1, 1) })
}
