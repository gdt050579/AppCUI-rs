use appcui::prelude::*;

#[Window(events = PathFinderEvents)]
struct PathFinderWindow {
    selected_path: Handle<Label>,
}

impl PathFinderWindow {
    fn new() -> Self {
        let mut win = Self {
            base: window!("'PathFinder',a:c,w:70,h:8"),
            selected_path: Handle::None,
        };
        let start = format!(".{}", std::path::MAIN_SEPARATOR);
        win.add(PathFinder::new(&start, layout!("l:1,t:1,r:1,h:1"), pathfinder::Flags::None));
        win.selected_path = win.add(label!("'Type a path or choose a suggestion, then press Enter.',l:1,t:3,r:1,h:3"));
        win
    }
}

impl PathFinderEvents for PathFinderWindow {
    fn on_path_updated(&mut self, handle: Handle<PathFinder>) -> EventProcessStatus {
        let Some(finder) = self.control(handle) else {
            return EventProcessStatus::Ignored;
        };
        // Keep the label's hotkey in the prefix so ampersands in the path stay literal.
        let caption = format!("&Selected path: {}", finder.path().display());
        let label_handle = self.selected_path;
        if let Some(label) = self.control_mut(label_handle) {
            label.set_caption(&caption);
        }
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(PathFinderWindow::new).run()
}
