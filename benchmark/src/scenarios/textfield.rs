use crate::benchmark::{Benchmark, BenchmarkResult};
use crate::params::Params;
use crate::utils;
use appcui::prelude::*;

struct TestTextFieldInsertion {
    size: Size,
}
impl Benchmark for TestTextFieldInsertion {
    fn evaluate(&mut self, params: &Params, results: &mut Vec<BenchmarkResult>) {
        self.size = params.screen_size;
        let mut script = utils::script(params.show_screen);
        for i in 0..params.times {
            script += format!("Keyboard.TypeText('{}')\n", ((i % 26) as u8 + b'A') as char).as_str();
            if params.show_screen {
                script += "Screen.Paint()\n";
            }
        }
        let _ = App::new()
            .debug_script(&script)
            .size(params.screen_size)
            .window(|| {
                let mut w = window!("'TextField',l:1,t:1,r:1,b:1, Flags: Sizeable");
                w.add(textfield!("'',d:f"));
                w
            })
            .run();
        utils::update_times_for_runtime_execution(self, params.times, results);
    }
    fn name(&self) -> &'static str {
        "TextField::TypeText"
    }
    fn description(&self) -> &'static str {
        "Type various chars into a text field"
    }
    fn size(&self) -> Size {
        self.size
    }
}

pub(crate) fn create() -> Box<dyn Benchmark> {
    Box::new(TestTextFieldInsertion { size: Size::new(1, 1) })
}
