mod common;
mod main_scene;

use appcui::prelude::*;
use appcui::scene::*;
use common::*;
use main_scene::MainScene;



fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(MyData::default())
        .scene(MyScene::Main, MainScene::new())
        .start_scene(MyScene::Main)
        .run()
}
