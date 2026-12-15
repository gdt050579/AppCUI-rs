use appcui::prelude::*;

#[Window(events = ButtonEvents)]
struct SurveyForm {
    usage_every_day: Handle<RadioBox>,
    usage_weekly: Handle<RadioBox>,
    usage_monthly: Handle<RadioBox>,
    usage_rarely: Handle<RadioBox>,
    os_windows: Handle<CheckBox>,
    os_linux: Handle<CheckBox>,
    os_macos: Handle<CheckBox>,
    rating: Handle<HSlider<i32>>,
    comments: Handle<TextArea>,
    submit: Handle<Button>,
}

impl SurveyForm {
    fn new() -> Self {
        let mut win = SurveyForm {
            base: window!("'Survey',a:c,w:76,h:24"),
            usage_every_day: Handle::None,
            usage_weekly: Handle::None,
            usage_monthly: Handle::None,
            usage_rarely: Handle::None,
            os_windows: Handle::None,
            os_linux: Handle::None,
            os_macos: Handle::None,
            rating: Handle::None,
            comments: Handle::None,
            submit: Handle::None,
        };

        let mut usage = panel!("'How often do you use the terminal?',x:1,y:1,w:45,h:9");
        win.usage_every_day = usage.add(radiobox!("'&Every day',x:1,y:1,w:41,select:true"));
        win.usage_weekly = usage.add(radiobox!("'A few times a &week',x:1,y:2,w:41"));
        win.usage_monthly = usage.add(radiobox!("'&Once a month',x:1,y:3,w:41"));
        win.usage_rarely = usage.add(radiobox!("'&Rarely',x:1,y:4,w:41"));
        win.add(usage);

        let mut os = panel!("'Which OS do you use?',x:47,y:1,w:27,h:6");
        win.os_windows = os.add(checkbox!("'&Windows',x:1,y:1,w:23"));
        win.os_linux = os.add(checkbox!("'&Linux',x:1,y:2,w:23"));
        win.os_macos = os.add(checkbox!("'&macOS',x:1,y:3,w:23"));
        win.add(os);

        let mut rating_panel = panel!("'Rating (1-10)',x:1,y:11,w:45,h:6");
        win.rating = rating_panel.add(hslider!("i32,1,10,1,x:1,y:2,w:41,h:1,flags:ShowValue"));
        win.add(rating_panel);

        let mut comments_panel = panel!("'Comments',x:47,y:8,w:27,h:13");
        win.comments = comments_panel.add(textarea!("x:1,y:1,w:24,h:10"));
        win.add(comments_panel);

        win.submit = win.add(button!("'&Submit',x:1,y:18,w:12,h:1"));
        win
    }

    fn submit(&mut self) {
        let usage = [
            self.usage_every_day,
            self.usage_weekly,
            self.usage_monthly,
            self.usage_rarely,
        ]
        .iter()
        .find_map(|h| {
            self.control(*h)
                .filter(|r| r.is_selected())
                .map(|r| r.caption().to_string())
        })
        .unwrap_or_else(|| String::from("(none)"));

        let mut systems = Vec::new();
        for h in [self.os_windows, self.os_linux, self.os_macos] {
            if let Some(c) = self.control(h) {
                if c.is_checked() {
                    systems.push(c.caption().to_string());
                }
            }
        }
        let systems = if systems.is_empty() {
            String::from("none")
        } else {
            systems.join(", ")
        };

        let rating = self.control(self.rating).map(|s| s.value()).unwrap_or(1);

        let comment = self
            .control(self.comments)
            .map(|t| t.text().trim().to_string())
            .unwrap_or_default();
        let comment = if comment.is_empty() {
            String::from("(empty)")
        } else {
            comment
        };

        let summary = format!(
            "Terminal usage: {}\nOperating systems: {}\nRating: {}\nComments: {}",
            usage, systems, rating, comment
        );
        dialogs::message("Survey answers", &summary);
    }
}

impl ButtonEvents for SurveyForm {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.submit {
            self.submit();
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(SurveyForm::new).run()
}
