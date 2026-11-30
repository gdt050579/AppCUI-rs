use crate::benchmark::{Benchmark, BenchmarkResult};
use crate::params::Params;
use crate::utils;
use appcui::prelude::*;

const WINDOW_WIDTH: u32 = 40;
const WINDOW_HEIGHT: u32 = 12;
/// Columns into the title bar. Far enough from the left corner and the close button.
const TITLE_GRAB_X: i32 = 2;

/// Window top-left at A and at B, plus the title-bar point used to drag between them.
fn drag_positions(screen: Size) -> (i32, i32, u32, u32, i32, i32, i32, i32) {
    let width = WINDOW_WIDTH.min(screen.width.max(1));
    let height = WINDOW_HEIGHT.min(screen.height.max(1));
    let max_x = (screen.width as i32 - width as i32).max(0);
    let max_y = (screen.height as i32 - height as i32).max(0);
    let ax = 1.min(max_x);
    let ay = 1.min(max_y);
    let bx = max_x;
    let by = max_y;
    let grab = TITLE_GRAB_X.min((width as i32 - 1).max(0));
    (ax, ay, width, height, ax + grab, ay, bx + grab, by)
}

struct TestWindowDrag {
    size: Size,
}
impl Benchmark for TestWindowDrag {
    fn evaluate(&mut self, params: &Params, results: &mut Vec<BenchmarkResult>) {
        self.size = params.screen_size;
        let (x, y, width, height, ax, ay, bx, by) = drag_positions(params.screen_size);
        let drag_to = format!("Mouse.Drag({ax},{ay},{bx},{by})\n");
        let drag_back = format!("Mouse.Drag({bx},{by},{ax},{ay})\n");
        let mut script = utils::script(params.show_screen);
        for _ in 0..params.times {
            script += &drag_to;
            if params.show_screen {
                script += "Screen.Paint()\n";
            }
            script += &drag_back;
            if params.show_screen {
                script += "Screen.Paint()\n";
            }
        }
        let _ = App::new()
            .debug_script(&script)
            .size(params.screen_size)
            .window(move || Window::new("Drag", Layout::absolute(x, y, width, height), window::Flags::None))
            .run();
        utils::update_times_for_runtime_execution(self, params.times, results);
    }
    fn name(&self) -> &'static str {
        "Window::Drag"
    }
    fn description(&self) -> &'static str {
        "Drag a window from one position to another and back"
    }
    fn size(&self) -> Size {
        self.size
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestWindowDrag { size: Size::new(1, 1) })
}
