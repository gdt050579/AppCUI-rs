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
    pub best_time: Option<f64>,
}

pub type Ctx = appcui::scene::Context<MyData, MyScene>;