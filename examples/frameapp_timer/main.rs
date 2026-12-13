#[path = "../timer/digits.rs"]
mod digits;

mod clock_painter;
mod stopwatch;

use appcui::immediate::painters::FrameButtonPainter;
use appcui::immediate::{Button, Display, StateAttr};
use appcui::prelude::*;
use clock_painter::ClockPainter;
use stopwatch::Stopwatch;

const FPS: u32 = 30;
const WINDOW_WIDTH: u32 = 36;
const WINDOW_HEIGHT: u32 = 13;

struct Timer {
    clock: Display<ClockPainter>,
    start: Button<FrameButtonPainter>,
    pause: Button<FrameButtonPainter>,
    resume: Button<FrameButtonPainter>,
    stopwatch: Stopwatch,
    window: Rect,
}

impl Timer {
    fn new() -> Self {
        let text = StateAttr::new(charattr!("white,black"))
            .with_hovered(charattr!("yellow,black"))
            .with_pressed(charattr!("black,white"))
            .with_inactive(charattr!("gray,black"));
        let frame = StateAttr::new(charattr!("silver,black"))
            .with_hovered(charattr!("yellow,black"))
            .with_pressed(charattr!("black,white"))
            .with_inactive(charattr!("gray,black"));
        let button = |caption: &str| Button::new(Rect::new(0, 0, 0, 0), FrameButtonPainter::new(caption, text, frame, LineType::Single));
        let mut t = Self {
            clock: Display::new(Rect::new(0, 0, 0, 0), ClockPainter::new()),
            start: button("Start"),
            pause: button("Pause"),
            resume: button("Resume"),
            stopwatch: Stopwatch::new(FPS),
            window: Rect::new(0, 0, 0, 0),
        };
        t.layout(Size::new(WINDOW_WIDTH, WINDOW_HEIGHT));
        t.update_buttons();
        t
    }

    fn layout(&mut self, terminal: Size) {
        let x = (terminal.width.saturating_sub(WINDOW_WIDTH) / 2) as i32;
        let y = (terminal.height.saturating_sub(WINDOW_HEIGHT) / 2) as i32;
        self.window = Rect::with_point_and_size(Point::new(x, y), Size::new(WINDOW_WIDTH, WINDOW_HEIGHT));
        self.clock.set_rect(Rect::with_point_and_size(Point::new(x + 2, y + 1), Size::new(32, 7)));
        let button_rect = |column: i32| Rect::with_point_and_size(Point::new(x + 2 + column * 11, y + 9), Size::new(10, 3));
        self.start.set_rect(button_rect(0));
        self.pause.set_rect(button_rect(1));
        self.resume.set_rect(button_rect(2));
    }

    fn update_buttons(&mut self) {
        self.pause.set_enabled(self.stopwatch.is_running());
        self.resume.set_enabled(self.stopwatch.is_paused());
        self.clock.set_time(self.stopwatch.seconds(), self.stopwatch.is_paused());
    }
}

impl FrameApp for Timer {
    fn on_resize(&mut self, new_size: Size) {
        self.layout(new_size);
    }

    fn on_update(&mut self, ticks: u64) {
        self.stopwatch.update(ticks);
        self.update_buttons();
    }

    fn on_key_event(&mut self, key: Key, _ch: char) {
        match key.value() {
            key!("S") => self.stopwatch.start(),
            key!("P") if self.pause.is_enabled() => self.stopwatch.pause(),
            key!("R") if self.resume.is_enabled() => self.stopwatch.resume(),
            _ => {}
        }
        self.update_buttons();
    }

    fn on_mouse_event(&mut self, ev: &MouseEvent) {
        if self.start.process(*ev).clicked() {
            self.stopwatch.start();
        }
        if self.pause.process(*ev).clicked() {
            self.stopwatch.pause();
        }
        if self.resume.process(*ev).clicked() {
            self.stopwatch.resume();
        }
        self.update_buttons();
    }

    fn on_paint(&self, surface: &mut Surface) {
        surface.clear(char!("' ',white,black"));
        surface.fill_rect(self.window, char!("' ',white,black"));
        surface.draw_rect(self.window, LineType::Double, charattr!("white,black"));
        let title = " Timer ";
        let title_x = self.window.left() + (self.window.width() as i32 - title.len() as i32) / 2;
        surface.write_string(title_x, self.window.top(), title, charattr!("white,black"), false);
        self.clock.paint(surface);
        self.start.paint(surface);
        self.pause.paint(surface);
        self.resume.paint(surface);
        let hint = "S: start   P: pause   R: resume   Esc: exit";
        let hint_x = self.window.left() + (self.window.width() as i32 - hint.len() as i32) / 2;
        surface.write_string(hint_x, self.window.bottom() + 1, hint, charattr!("gray,black"), false);
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::frame_app(Timer::new()).fps(FPS).run()
}
