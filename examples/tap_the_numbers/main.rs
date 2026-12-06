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
    App::scene_app(MyData::new())
        .clear_char(Some(char!("░, gray, black")))
        //.scene_size(appcui::scene::SceneSize::Fixed(Size::new(34, 20)))
        .scene_size(appcui::scene::SceneSize::AspectRatio(34, 20))
        .scene(MyScene::Main, MainScene::new())
        .scene(MyScene::Game, GameScene::new())
        .scene(MyScene::Result, ResultScene::new())
        .start_scene(MyScene::Main)
        .run()
}
