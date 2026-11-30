use crate::benchmark::{Benchmark, BenchmarkResult};
use appcui::prelude::*;

pub(crate) fn script(show_screen: bool) -> String {
    let mut script = "DisableChecks\n".to_string();
    if show_screen {
        script += "Paint.Enable(true)\n";
    } else {
        script += "{ screen.visible = false }\n";
    }
    script
}
pub(crate) fn basic_paint_script(times: u32, show_screen: bool) -> String {
    let mut script = script(show_screen);
    if show_screen {
        script += "Screen.Paint()\n".repeat(times as usize).as_str();
    } else {
        script += "Screen.Repaint()\n".repeat(times as usize).as_str();
    }
    script
}

pub(crate) fn update_times_for_runtime_execution<T>(obj: &mut T, times: u32, results: &mut Vec<BenchmarkResult>)
where
    T: Benchmark,
{
    let stats = App::statistics();
    results.push(BenchmarkResult::new(
        obj.name(),
        obj.description(),
        stats.run_time.as_millis(),
        times as usize,
        obj.size(),
    ));
    results.push(BenchmarkResult::new(
        " > Update Screen",
        "The time taken to update the screen",
        stats.update_screen_time.as_millis(),
        stats.update_screen_count,
        obj.size(),
    ));
}
