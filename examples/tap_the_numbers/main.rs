mod common;
mod main_scene;
mod game_scene;
mod result_scene;

use appcui::prelude::*;
use common::*;
use main_scene::MainScene;
use game_scene::GameScene;
use result_scene::ResultScene;



fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(MyData::default())
        .clear_char(Some(char!("' ', white, black")))
        .scene(MyScene::Main, MainScene::new())
        .scene(MyScene::Game, GameScene::new())
        .scene(MyScene::Result, ResultScene::new())
        .start_scene(MyScene::Main)
        .run()
}
