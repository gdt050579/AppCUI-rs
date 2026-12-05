mod main_scene;

use appcui::prelude::*;
use appcui::scene::*;
use main_scene::MainScene;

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
    App::scene_app(MyData::default())
        .scene(MyScene::Main, MainScene::new())
        .start_scene(MyScene::Main)
        .run()
}
