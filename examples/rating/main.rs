use appcui::prelude::*;

#[Window(events = RatingEvents)]
struct MyWin {
    lb: Handle<Label>,
}

impl MyWin {
    fn new() -> Self {
        let mut win = MyWin {
            base: window!("'Rating',a:c,w:40,h:8"),
            lb: Handle::None,
        };
        win.add(rating!("value:3,max:5,flags:ShowValue+Spaced,x:1,y:2,w:16"));
        win.lb = win.add(label!("'Score: 3/5',x:1,y:1,w:20"));
        win
    }
}

impl RatingEvents for MyWin {
    fn on_value_changed(&mut self, _: Handle<Rating>, value: u8) -> EventProcessStatus {
        let handle = self.lb;
        if let Some(label) = self.control_mut(handle) {
            label.set_caption(format!("Score: {value}/5").as_str());
        }
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
