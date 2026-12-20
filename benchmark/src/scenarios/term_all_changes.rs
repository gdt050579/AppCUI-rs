use crate::benchmark::{Benchmark, BenchmarkResult};
use crate::params::Params;
use crate::utils;
use appcui::prelude::*;
use std::time::Duration;

#[Desktop(events    = [DesktopEvents, TimerEvents], overwrite = OnPaint)]
struct FullRenderDeskop {
    idx: u64,
    limit: u64,
}

impl FullRenderDeskop {
    fn new(limit: u64) -> Self {
        Self {
            base: Desktop::new(),
            idx: 0,
            limit,
        }
    }
}

impl OnPaint for FullRenderDeskop {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let w = surface.size().width as i32;
        let h = surface.size().height as i32;
        let mut ch = char!("A,white,black");
        let mut idx = self.idx;
        for x in 0..w {
            for y in 0..h {
                ch.code = (idx % 26 + 65) as u8 as char;
                idx += 1;
                surface.write_char(x, y, ch);
            }
        }
    }
}

impl DesktopEvents for FullRenderDeskop {
    fn on_start(&mut self) {
        if let Some(timer) = self.timer() {
            timer.start(Duration::from_millis(1));
        }
    }
}

impl TimerEvents for FullRenderDeskop {
    fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
        self.idx = ticks;
        if ticks>self.limit {
            App::close();
            self.timer().unwrap().stop();
        }
        EventProcessStatus::Processed
    }
}

struct TestEntireScreenUpdate {
    size: Size,
}

impl Benchmark for TestEntireScreenUpdate {
    fn evaluate(&mut self, params: &Params, results: &mut Vec<BenchmarkResult>) {
        self.size = params.screen_size;
        let mut app = App::new().desktop(FullRenderDeskop::new(params.times as u64));
        if !params.use_terminal_screen_size {
            app = app.size(params.screen_size);
        }
        if let Some(backend) = params.backend {
            app = app.backend(backend);
        }
        let _ = app.run();
        self.size = App::statistics().terminal_size;
        utils::update_times_for_runtime_execution(self, params.times, results);
    }
    fn name(&self) -> &'static str {
        "Terminal::EntireScreenUpdate"
    }
    fn description(&self) -> &'static str {
        "Update the entire screen every 1ms"
    }
    fn size(&self) -> Size {
        self.size
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestEntireScreenUpdate { size: Size::new(1, 1) })
}