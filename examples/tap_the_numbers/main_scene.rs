use appcui::scene::*;
use appcui::prelude::*;
use super::MyData;
use super::MyScene;

pub struct MainScene;

impl MainScene {
    pub fn new() -> Self {
        Self
    }
}
impl Scene<MyData, MyScene> for MainScene {
    fn on_paint(&self, data: &MyData, surface: &mut Surface) {
        surface.write_string(0, 0, "Main Scene", charattr!("white"), false);
    }
}