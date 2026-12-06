use appcui::scene::*;
use appcui::prelude::*;

#[derive(SceneType, Copy, Clone)]
pub enum MyScene {
    Main,
    Game,
    Result,
}

#[derive(SharedData)]
pub struct MyData {
    pub best_time: u64,
    pub duration: u64,
}
impl MyData {
    pub fn new() -> Self {
        Self {
            best_time: u64::MAX,
            duration: 0,
        }
    }
}

pub type Ctx = appcui::scene::Context<MyData, MyScene>;