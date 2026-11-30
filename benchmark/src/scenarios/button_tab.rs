use crate::benchmark::{Benchmark, BenchmarkResult};
use crate::params::Params;
use crate::utils;
use appcui::prelude::*;

const BUTTON_HEIGHT: u32 = 2;

struct TestButtonTab {
    size: Size,
}
impl Benchmark for TestButtonTab {
    fn evaluate(&mut self, params: &Params, results: &mut Vec<BenchmarkResult>) {
        self.size = params.screen_size;
        let count = params.elements_count;
        let mut script = utils::script(params.show_screen);
        for _ in 0..params.times {
            script += "Keyboard.Press(Tab)\n";
            if params.show_screen {
                script += "Screen.Paint()\n";
            }
        }
        let button_width = format!("{}", count.saturating_sub(1)).chars().count() as u32 + 2;
        let client_width = params.screen_size.width.saturating_sub(4).max(button_width);
        let columns = (client_width / button_width).max(1);
        let _ = App::new()
            .debug_script(&script)
            .size(params.screen_size)
            .window(move || {
                let mut w = window!("'Buttons',l:1,t:1,r:1,b:1");
                for index in 0..count {
                    let caption = format!("{index}");
                    let column = index % columns;
                    let row = index / columns;
                    w.add(Button::new(
                        &caption,
                        Layout::absolute((column * button_width) as i32, (row * BUTTON_HEIGHT) as i32, button_width, BUTTON_HEIGHT),
                    ));
                }
                w
            })
            .run();
        utils::update_times_for_runtime_execution(self, params.times, results);
    }
    fn name(&self) -> &'static str {
        "Button::Tab"
    }
    fn description(&self) -> &'static str {
        "Move focus between buttons with the Tab key"
    }
    fn size(&self) -> Size {
        self.size
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestButtonTab { size: Size::new(1, 1) })
}
