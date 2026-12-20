mod benchmark;
mod params;
mod scenarios;
mod utils;

use appcui::graphics::Size;
use benchmark::TestsList;
use params::Params;

fn init_benchmark_list(all: bool) -> TestsList {
    let mut benchmark_list = TestsList::new();
    benchmark_list.add(scenarios::surface_write_char::create(), None);
    benchmark_list.add(scenarios::surface_write_transparent_char::create(), None);
    benchmark_list.add(scenarios::sprite::create(), None);
    benchmark_list.add(scenarios::desktop::create(), None);
    benchmark_list.add(scenarios::nested_panels::create(), None);
    benchmark_list.add(scenarios::overlapping_windows::create(), None);
    benchmark_list.add(scenarios::window_and_controls::create(), None);
    benchmark_list.add(scenarios::textfield::create(), None);
    benchmark_list.add(scenarios::window_drag::create(), None);
    benchmark_list.add(scenarios::button_tab::create(), None);
    if all {
        benchmark_list.add(scenarios::term_all_changes::create(), None);
    }
    benchmark_list
}
fn list_benchmarks(params: &Params, lst: &TestsList) {
    println!("Available benchmarks:");
    for test in lst.list() {
        if test.scenario.name().to_lowercase().contains(&params.filter) {
            println!("* {:30} - {}", test.scenario.name(), test.scenario.description());
        }
    }
    println!();
    println!("Available suites:");
    println!("* normal      - Screen size: 120x30   , average elements per app: 20");    
    println!("* full-screen - Screen size: 200x60   , average elements per app: 50");
    println!("* complex     - Screen size: 300x100  , average elements per app: 250");
    println!("* extreme     - Screen size: 1000x1000, average elements per app: 1000");
}
fn run_benchmark(params: &Params, lst: &mut TestsList) {
    let mut results = Vec::new();
    for test in lst.list_mut() {
        if test.scenario.name().to_lowercase().contains(&params.filter) {
            println!("* Running benchmark: {} ({} times)", test.scenario.name(), params.times);
            let p = test.params.as_ref().unwrap_or(params);
            test.scenario.evaluate(p, &mut results);
        }
    }
    benchmark::print_results(&results, params);
}
fn run_normal_suite() {
    let mut benchmark_list = init_benchmark_list(false);
    let params = Params {
        times: 1000,
        filter: String::new(),
        screen_size: Size::new(120, 30),
        show_screen: false,
        elements_count: 20,
        output_file: None,
        backend: None,
        use_terminal_screen_size: false,
    };
    run_benchmark(&params, &mut benchmark_list);
}
fn run_full_screen_suite() {
    let mut benchmark_list = init_benchmark_list(false);
    let params = Params {
        times: 1000,
        filter: String::new(),
        screen_size: Size::new(200, 60),
        show_screen: false,
        elements_count: 50,
        output_file: None,
        backend: None,
        use_terminal_screen_size: false,
    };
    run_benchmark(&params, &mut benchmark_list);
}
fn run_complex_suite() {
    let mut benchmark_list = init_benchmark_list(false);
    let params = Params {
        times: 1000,
        filter: String::new(),
        screen_size: Size::new(300, 100),
        show_screen: false,
        elements_count: 250,
        output_file: None,
        backend: None,
        use_terminal_screen_size: false,
    };
    run_benchmark(&params, &mut benchmark_list);
}
fn run_extreme_suite() {
    let mut benchmark_list = init_benchmark_list(false);
    let params = Params {
        times: 1000,
        filter: String::new(),
        screen_size: Size::new(1000, 1000),
        show_screen: false,
        elements_count: 1000,
        output_file: None,
        backend: None,
        use_terminal_screen_size: false,
    };
    run_benchmark(&params, &mut benchmark_list);
}
fn run_suite(name: &str) {
    match name {
        "full-screen" => run_full_screen_suite(),
        "complex" => run_complex_suite(),
        "extreme" => run_extreme_suite(),
        "normal" => run_normal_suite(),
        _ => {
            println!("Error: unknown suite: {}", name);
        }
    }
}
fn show_help() {
    println!("Usage: benchmark command [arguments]");
    println!("Where command is one of the following:");
    println!("  help            - Show this help message");
    println!("  list [options]  - List all available benchmarks");
    println!("  run [options]   - Run a benchmark");
    println!("  suite <name>    - Run a predefined suite of benchmarks");
    println!();
    println!("Arguments:");
    println!("  --filter <text>                 - a text to filter the list of benchmarks");
    println!("  --times <count>                 - The number of times to run the benchmark (default: 10)");
    println!("  --screen-size <width>x<height>  - The size of the screen (default: 180x60)");
    println!("  --show-screen                   - shows the output of the debug script");
    println!("  --elements-count <count>        - The number of elements (e.g. buttons, labels, etc.) to create (default: 50)");
    println!("  --output-file <file>            - The file to write the results to");
    println!("  --backend <backend name>        - The backend to use for the benchmark (e.g. windows-console, windows-vt, termios, ncurses, crossterm)");
    println!("  --use-terminal-screen-size       - Use the terminal current screen size (default: false)");
}
fn main() {
    let mut args = std::env::args().collect::<Vec<String>>();
    args.remove(0);
    for arg in &mut args {
        arg.make_ascii_lowercase();
    }
    if args.is_empty() {
        show_help();
        return;
    }
    if args[0] == "suite" {
        if args.len() < 2 {
            println!("Error: suite name is required");
            return;
        }
        run_suite(&args[1]);
        return;
    }
    let params = match Params::new(&args) {
        Ok(params) => params,
        Err(error) => {
            println!("Error: {}", error);
            return;
        }
    };
    let mut benchmark_list = init_benchmark_list(true);
    match args[0].as_str() {
        "help" => show_help(),
        "list" => list_benchmarks(&params, &benchmark_list),
        "run" => run_benchmark(&params, &mut benchmark_list),
        _ => {
            println!("Error: unknown command: {}", args[0]);
        }
    }
}
