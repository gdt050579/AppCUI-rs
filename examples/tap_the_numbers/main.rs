mod common;
mod game_scene;
mod main_scene;
mod result_scene;

use appcui::prelude::*;
use common::*;
use game_scene::GameScene;
use main_scene::MainScene;
use result_scene::ResultScene;

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(MyData::new())
        .clear_char(Some(char!("░, gray, black")))
        .scene_size(appcui::scene::SceneSize::AspectRatio(34, 20))
        .scene(MyScene::Main, MainScene::new())
        .scene(MyScene::Game, GameScene::new())
        .scene(MyScene::Result, ResultScene::new())
        .start_scene(MyScene::Main)
        .on_close_request(|_: &mut MyData| -> ActionRequest {
            if dialogs::validate("Exit", "Exit the game ?") {
                ActionRequest::Allow
            } else {
                ActionRequest::Deny
            }
        })
        .run()
}
