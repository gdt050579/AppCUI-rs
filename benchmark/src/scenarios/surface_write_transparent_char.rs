use crate::{benchmark::Benchmark, params::Params};
use appcui::prelude::*;
struct TestSurfaceWriteTransparentChar {
    surface: Surface,
}
impl Benchmark for TestSurfaceWriteTransparentChar {
    fn init(&mut self, params: &Params) {
        self.surface = Surface::new(params.screen_size.width, params.screen_size.height);
    }
    fn run(&mut self, _params: &Params) {
        let size = self.surface.size();
        for x in 0..size.width as i32 {
            for y in 0..size.height as i32 {
                self.surface
                    .write_char(x, y, Character::new(0, Color::Transparent, Color::Transparent, CharFlags::None));
            }
        }
    }
    fn name(&self) -> &'static str {
        "Surface::WriteTransparentChar"
    }
    fn description(&self) -> &'static str {
        "Write 1M transparent chars to a surface"
    }
    fn size(&self) -> Size {
        self.surface.size()
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestSurfaceWriteTransparentChar { surface: Surface::new(1, 1) })
}
