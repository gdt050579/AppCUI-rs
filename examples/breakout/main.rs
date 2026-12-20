//! Breakout, built only with `App::scene_app`: no windows and no controls.
//!
//! Break all the bricks with the ball. The ball starts on the paddle and is
//! launched with `Space`; where it hits the paddle sets the bounce angle. You
//! have three lives, and every level has a new brick layout and a faster ball.
//! Clear level 5 to win. The high score is kept while the application runs.
//!
//! Controls:
//! * `Left` / `Right` or `A` / `D`: move the paddle
//! * mouse move: the paddle follows the mouse
//! * `Space` (or a mouse click): launch the ball
//! * `Enter`: start (menu) or play again (end screen)
//! * `Q`: quit from the menu and the end screen
//! * `Escape`: quit
//!
//! The rules are in `logic.rs`, without any UI code, and have unit tests
//! (`cargo test --example breakout`).
mod common;
mod end_scene;
mod logic;
mod menu_scene;
mod play_scene;

use appcui::prelude::*;
use common::*;
use end_scene::EndScene;
use menu_scene::MenuScene;
use play_scene::PlayScene;

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(GameData::new())
        .scene_size(appcui::scene::SceneSize::Fit(Size::new(logic::WIDTH as u32, logic::HEIGHT as u32)))
        .fps(60)
        .clear_char(Some(char!("' ', gray, black")))
        .scene(Screens::Menu, MenuScene::new())
        .scene(Screens::Play, PlayScene::new())
        .scene(Screens::End, EndScene::new())
        .start_scene(Screens::Menu)
        .run()
}
