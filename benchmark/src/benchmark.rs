use crate::params::Params;
use appcui::prelude::*;
pub(crate) trait Benchmark {
    fn init(&mut self, _params: &Params) {}
    fn run(&mut self, _params: &Params) {}
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn size(&self) -> Size;
    fn evaluate(&mut self, params: &Params, results: &mut Vec<BenchmarkResult>) {
        self.init(params);
        let start = std::time::Instant::now();
        for _ in 0..params.times {
            self.run(params);
        }
        let end = std::time::Instant::now();
        results.push(BenchmarkResult::new(
            self.name(),
            self.description(),
            end.duration_since(start).as_millis(),
            params.times as usize,
            self.size(),
        ));
    }
}
pub(crate) struct Test {
    pub(crate) scenario: Box<dyn Benchmark>,
    pub(crate) params: Option<Params>,
}
pub(crate) struct TestsList {
    list: Vec<Test>,
}
impl TestsList {
    pub(crate) fn new() -> Self {
        Self { list: Vec::new() }
    }
    pub(crate) fn add(&mut self, benchmark: Box<dyn Benchmark>, params: Option<Params>) {
        self.list.push(Test { scenario: benchmark, params });
    }
    pub(crate) fn list(&self) -> &[Test] {
        &self.list
    }
    pub(crate) fn list_mut(&mut self) -> &mut [Test] {
        &mut self.list
    }  
    pub(crate) fn apply_params(&mut self, params: &Params) {
        for test in self.list_mut() {
            if test.params.is_none() {
                test.params = Some(params.clone());
            }
        }
    }
}
#[derive(Debug, Clone)]
pub(crate) struct BenchmarkResult {
    name: String,
    description: String,
    size: Size,
    duration: u128,
    times: usize,
}
impl BenchmarkResult {
    pub(crate) fn new(name: &str, description: &str, duration: u128, times: usize, size: Size) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            size,
            duration,
            times,
        }
    }
}

pub(crate) fn print_results(result: &[BenchmarkResult], _params: &Params) {
    print_text_results(result);
}

fn print_text_results(result: &[BenchmarkResult]) {
    println!();
    println!("Benchmark Results:");
    println!(" +--------------------------------+-------------+-----------+----------------------------------------------");
    println!(" | Test Name                      |  Duration   | Scr. Size | Description ");
    println!(" +--------------------------------+-------------+-----------+----------------------------------------------");
    for r in result {
        let t = r.duration as f64 / r.times as f64;
        let size = format!("{}x{}", r.size.width, r.size.height);
        let name = if r.name.len() > 30 {
            r.name[..27].to_string() + "..."
        } else {
            r.name.to_string()
        };
        println!(" | {:30} | {:8.2} ms | {:9} | {}", name, t, size, r.description);
    }
    println!(" +--------------------------------+-------------+-----------+----------------------------------------------");
}