mod common;
mod main_scene;
mod game_scene;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use game_scene::GameScene;



fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(MyData::default())
        .scene(MyScene::Main, MainScene::new())
        .scene(MyScene::Game, GameScene::new())
        .start_scene(MyScene::Main)
        .run()
}
