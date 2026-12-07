use appcui::prelude::*;

#[Window(events = ToggleButtonEvents)]
struct MyWin {
    styles: [Handle<ToggleButton>; 3],
    alignments: [Handle<ToggleButton>; 3],
    lb: Handle<Label>,
}

impl MyWin {
    fn new() -> Self {
        let mut win = MyWin {
            base: window!("'ToggleButton example',a:c,w:50,h:13"),
            styles: [Handle::None; 3],
            alignments: [Handle::None; 3],
            lb: Handle::None,
        };
        win.lb = win.add(label!("'',x:1,y:0,w:46,h:2"));

        // independent toggle buttons: each one can be switched on or off
        let mut p = panel!("'Independent',x:1,y:3,w:46,h:3");
        win.styles[0] = p.add(togglebutton!("Bold,'Bold text',x:1,y:0,w:10,selected:true"));
        win.styles[1] = p.add(togglebutton!("Italic,'Italic text',x:12,y:0,w:10"));
        win.styles[2] = p.add(togglebutton!("Underline,'Underlined text',x:23,y:0,w:10"));
        win.add(p);

        // a group of toggle buttons: only one can be selected at a time
        let mut p = panel!("'Single selection',x:1,y:7,w:46,h:4");
        win.alignments[0] = p.add(togglebutton!(
            "Left,'Align to left',x:1,y:0,w:10,h:2,type:Underlined,group:true,selected:true"
        ));
        win.alignments[1] = p.add(togglebutton!("Center,'Align to center',x:12,y:0,w:10,h:2,type:Underlined,group:true"));
        win.alignments[2] = p.add(togglebutton!("Right,'Align to right',x:23,y:0,w:10,h:2,type:Underlined,group:true"));
        win.add(p);

        win.update_label();
        win
    }
    fn update_label(&mut self) {
        let mut styles = String::new();
        for handle in self.styles {
            if let Some(tb) = self.control(handle) {
                if tb.is_selected() {
                    if !styles.is_empty() {
                        styles.push_str(", ");
                    }
                    styles.push_str(tb.caption());
                }
            }
        }
        if styles.is_empty() {
            styles.push_str("none");
        }
        let mut alignment = String::from("none");
        for handle in self.alignments {
            if let Some(tb) = self.control(handle) {
                if tb.is_selected() {
                    alignment = tb.caption().to_string();
                }
            }
        }
        let text = format!("Style: {styles}\nAlignment: {alignment}");
        let h = self.lb;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(&text);
        }
    }
}

impl ToggleButtonEvents for MyWin {
    fn on_selection_changed(&mut self, _handle: Handle<ToggleButton>, _selected: bool) -> EventProcessStatus {
        self.update_label();
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
