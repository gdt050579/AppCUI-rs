mod main_scene;

use main_scene::MainScene;
use appcui::prelude::*;
use appcui::scene::*;

#[derive(SceneType, Copy, Clone)]
enum MyScene {
    Main,
    Game,
    Result,
}

#[derive(SharedData, Default)]
struct MyData {
    best_time: Option<f64>,
}

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(MyData::default()).scene(MyScene::Main, MainScene::new()).run()
}
