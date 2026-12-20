use appcui::{
    dialogs::{OpenFileDialogFlags, SaveFileDialogFlags},
    prelude::*,
};

#[Window(events = ButtonEvents)]
struct MyWin {
    b_open: Handle<Button>,
    b_save: Handle<Button>,
    info: Handle<Label>,
}

impl MyWin {
    fn new() -> Self {
        let mut win = MyWin {
            base: window!("'Open/Save dialogs',a:c,w:70,h:8"),
            b_open: Handle::None,
            b_save: Handle::None,
            info: Handle::None,
        };

        win.info = win.add(label!("'No file selected',x:1,y:1,w:66,h:2"));
        win.b_open = win.add(button!("&Open,x:22,y:4,w:11"));
        win.b_save = win.add(button!("&Save,x:35,y:4,w:11"));

        win
    }

    fn update_result(&mut self, text: &str) {
        let handle = self.info;
        if let Some(label) = self.control_mut(handle) {
            label.set_caption(text);
        }
    }

    fn show_open_dialog(&mut self) {
        match dialogs::open(
            "Open",
            "",
            dialogs::Location::Current,
            Some("Images = [jpg, jpeg, png, bmp], Documents = [txt, md, pdf]"),
            OpenFileDialogFlags::Icons | OpenFileDialogFlags::CheckIfFileExists,
        ) {
            Some(path) => self.update_result(&format!("Open: {}", path.display())),
            None => self.update_result("Open: cancelled"),
        }
    }

    fn show_save_dialog(&mut self) {
        match dialogs::save(
            "Save As",
            "untitled.txt",
            dialogs::Location::Last,
            None,
            SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
        ) {
            Some(path) => self.update_result(&format!("Save: {}", path.display())),
            None => self.update_result("Save: cancelled"),
        }
    }
}

impl ButtonEvents for MyWin {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.b_open {
            self.show_open_dialog();
            return EventProcessStatus::Processed;
        }
        if handle == self.b_save {
            self.show_save_dialog();
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
