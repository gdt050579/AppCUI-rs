use appcui::scene::*;
use appcui::prelude::*;

#[derive(SceneType, Copy, Clone)]
pub enum MyScene {
    Main,
    Game,
    Result,
}

#[derive(SharedData, Default)]
pub struct MyData {
    pub best_time: u64,
    pub duration: u64,
}

pub type Ctx = appcui::scene::Context<MyData, MyScene>;