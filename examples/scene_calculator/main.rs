mod calculator;
mod digits_painter;
mod engine;
mod operation_painter;

use appcui::prelude::*;
use appcui::scene::SceneSize;
use calculator::{Calculator, Screens};

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(calculator::Data)
        .clear_char(Some(char!("░, gray, black")))
        .scene_size(SceneSize::Fixed(calculator::scene_size()))
        .scene(Screens::Main, Calculator::new())
        .start_scene(Screens::Main)
        .run()
}
