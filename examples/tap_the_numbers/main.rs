use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| Window::new("Tap the numbers", layout!("a:c,w:40,h:20"), window::Flags::Sizeable))
        .run()
}
