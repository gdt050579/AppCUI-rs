# AppCUI-rs

<img src="https://raw.githubusercontent.com/gdt050579/AppCUI-rs/main/docs/chapter-1/img/logo.png" align="center" />

```                                                              
⯈ 𝗔𝗽𝗽𝗖𝗨𝗜-𝗿𝘀 🖳
```

<div align="right">
  <details>
    <summary>🌐 Language</summary>
    <div>
      <div align="center">
        <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=en">English</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=zh-CN">简体中文</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=zh-TW">繁體中文</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=ja">日本語</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=ko">한국어</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=hi">हिन्दी</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=th">ไทย</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=fr">Français</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=de">Deutsch</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=es">Español</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=it">Italiano</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=ru">Русский</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=pt">Português</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=nl">Nederlands</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=pl">Polski</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=ar">العربية</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=fa">فارسی</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=tr">Türkçe</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=vi">Tiếng Việt</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=id">Bahasa Indonesia</a>
        | <a href="https://openaitx.github.io/view.html?user=gdt050579&project=AppCUI-rs&lang=as">অসমীয়া</a>
      </div>
    </div>
  </details>
</div>

---

![Windows Build Status](https://github.com/gdt050579/AppCUI-rs/actions/workflows/windows.yml/badge.svg)
![Linux Build Status](https://github.com/gdt050579/AppCUI-rs/actions/workflows/linux.yml/badge.svg)
![macOS Build Status](https://github.com/gdt050579/AppCUI-rs/actions/workflows/macos.yml/badge.svg)
![Code Coverage](https://gist.githubusercontent.com/gdt050579/f7d7e7d56b2725a3b33a265e8a9d8e9c/raw/coverage.svg)
![License](https://img.shields.io/github/license/gdt050579/AppCUI-rs)
[![Crates.io](https://img.shields.io/crates/v/appcui.svg)](https://crates.io/crates/appcui)
[![Docs.rs](https://docs.rs/appcui/badge.svg)](https://docs.rs/appcui)
[![Gallery](https://img.shields.io/badge/Gallery-See%20Examples-blue)](https://gdt050579.github.io/AppCUI-rs/gallery/screenshots.html)


AppCUI-rs is a fast, cross-platform Rust library for building modern, text-based user interfaces (TUIs) with rich widgets, themes, and full Unicode support—an alternative to ncurses and other terminal UI frameworks.
* [Book](https://gdt050579.github.io/AppCUI-rs/)
* [Documentation](https://docs.rs/appcui)
* [Gallery](https://gdt050579.github.io/AppCUI-rs/gallery/screenshots.html)
* [Changelog](CHANGELOG.md)

## 📸 Screenshots 

<img src="https://github.com/gdt050579/AppCUI-rs/raw/main/docs/chapter-1/img/appcui-rs-demo.gif" align="center" />

👉 **Check out the [Gallery](https://gdt050579.github.io/AppCUI-rs/gallery/screenshots.html) for full demos of all controls!**


## ✨ Features
- [x] multiple out-of-the-box controls (buttons, labels, text boxes, check boxes, radio buttons, list views, virtual list boxes, tree views, buffer view, hexview, progress bar, graph view, bar charts, stacked bar charts, pie charts, line charts, sparklines, usage charts, heatmaps, combo boxes, date/time pickers, color pickers, tabs, accordions, rating, property grid, etc.).
- [x] powerful layout system that allows you to position controls using absolute coordinates, relative coordinates, docking, alignment, anchors, or pivot positioning (see more [here](https://gdt050579.github.io/AppCUI-rs/chapter-3/layout.html)) 
- [x] menus and toolbars
- [x] multi-platform support (Windows via the console API and virtual terminal, Linux and macOS via termios, with optional ncurses and crossterm backends)
- [x] multi-threading support to allow background tasks
- [x] timers
- [x] mouse support
- [x] clipboard support
- [x] color themes
- [x] color palettes (16 named colors and 24-bit RGB colors)
- [x] support for Unicode characters
- [x] predefined dialogs (message box, input box, color picker, save & open dialogs, folder navigator, etc.)
- [x] true-color support (24 bits per pixel) for terminals that support it.
- [x] load [TCIF](https://crates.io/crates/tcif) images (Terminal Cell Image Format) into a sprite, when the `TCIF` feature is enabled (see [Sprites](https://gdt050579.github.io/AppCUI-rs/chapter-2/surface/sprite.html#loading-a-tcif-image))
- [x] retained mode and immediate mode support (through Frame-based and Input-based modes)

## 📦 Out-of-the-box controls and widgets

AppCUI-rs ships with a rich set of controls and widgets for building terminal user interfaces. The full list of stock controls is documented [here](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock_controls.html).

### Basic controls
- **Button** — clickable action trigger
- **ToggleButton** — button with pressed/unpressed state
- **Label** — static, non-interactive text
- **CheckBox** — toggle on/off
- **RadioBox** — mutually exclusive choice within a group
- **ThreeStateBox** — tri-state checkbox (checked/unchecked/unknown)
- **Toolbar** - for window controls (with buttons, checkboxes, radioboxes)

### Containers - Group and organize other controls.
- **Panel** — simple rectangular grouping container
- **Tab** — switch between multiple pages of content
- **Accordion** — collapsible/expandable panels
- **Window** — top-level movable/resizable frame
- **Desktop** — root container hosting windows
- **Modal dialog** — blocking dialog window

### Separators
- **HSplitter / VSplitter** — resizable dividers between regions (horizontal & vertical)
- **HLine / VLine** — static visual separator lines (horizontal & vertical)

### Selectors - Choose from a set of values you provide.
- **Selector** — generic single-value enum selector
- **DropDownList** — dropdown list of typed items
- **ComboBox** — editable dropdown selection
- **ListBox** — scrollable list selection
- **NumericSelector** — pick a number within a range
- **KeySelector** — capture a keyboard key/shortcut
- **HSlider** — value slider
- **Rating** — rating control

### Pickers - Choose from a built-in domain.
- **DatePicker** — select a date
- **TimePicker** — select a time
- **ColorPicker** — select a color
- **CharPicker** — pick a character/glyph
- **PathFinder** — browse and select a filesystem path

### Data viewers - Display and navigate structured or large data sets.
- **ListView** — tabular, multi-column data
- **VirtualListBox** — very large lists (millions of text items) whose items are provided on demand
- **TreeView** — hierarchical data
- **BufferView** — raw binary/byte (hex) inspection (also a HexViewer or BinaryDataViewer)
- **Markdown** — rendered Markdown content
- **GraphView** — nodes-and-edges graph rendering
- **ImageViewer** — display images
- **PropertyGrid** — edit properties of an object

### Charts - Plot numeric series.
- **VBarChart** — vertical bar chart for a numeric series (scale, axes, and per-bar appearance)
- **HBarChart** — horizontal bar chart for a numeric series (scale, axes, and per-bar appearance)
- **PieChart** — pie chart for a numeric series (scale, axes, and per-slice appearance)
- **LineChart** — line chart for a numeric series (scale, axes, and per-point appearance)
- **Sparkline** — one-row trend of the most recent values (block, Braille, or heatmap glyphs), for labels and status panels
- **UsageChart** — horizontal bar split into segments that share one total (per-segment fill and a hover tooltip)
- **ChartLegend** — markers and labels that explain the colors of a chart, on a row, a column or a grid
- **HeatMap** — grid of cells with values, labels, and colors
- **VStackedBarChart** — stacked vertical bar chart for a numeric series (scale, axes, and per-bar appearance)
- **HStackedBarChart** — stacked horizontal bar chart for a numeric series (scale, axes, and per-bar appearance)

### Text
- **TextField** — single-line text input
- **RichTextField** — text with formatting/styling
- **Password** — masked text input
- **TextArea** — multi-line text input
- **MarkdownComposer** — edit Markdown with formatting applied as you type

### Navigation
- **Menu** — classic dropdown menus (including buttons, checkboxes, radioboxes, separators, sub-menus)
- **CommandBar** — key-bound command strip
- **PopupMenu** — contextual popup menu

### Drawing
- **Canvas** — free-form drawing surface

### Other
- **HyperLink** — clickable link
- **ToolTip** — hover hint text
- **ProgressBar** — task progress indicator


## 🖥️ Backends

AppCUI supports various backends depending on the operating system:

* **Windows Console** - Win32 console API. This is the default on Windows.
* **Windows VT** - ANSI sequences for modern Windows terminals
* **Termios** - ANSI sequences and the termios API. This is the default on Linux and macOS.
* **NCurses** - ncurses API for Linux and macOS. Enable the `NCURSES` feature; it is not selected by default.
* **Web Terminal** - browser terminal (WebGL). This is the default on WebAssembly.
* **CrossTerm** - the `crossterm` crate. Enable the `CROSSTERM` feature; it is not selected by default.

More on the supported backends can be found [here](https://gdt050579.github.io/AppCUI-rs/chapter-2/backends.html)


## 🎛️ Modes

Every AppCUI program starts in one of five modes. In the first two, you place controls and the framework paints them. In the last three, you paint the whole surface yourself.

* **Multi-window** — `App::new()`. A desktop that hosts one or more windows that can overlap, move and resize. [Details](https://gdt050579.github.io/AppCUI-rs/chapter-2/multi_window.html)
* **Main window** — `App::main_window(...)`. A single `#[MainWindow]` that fills the terminal, with no title, border or buttons. Closing it ends the application. [Details](https://gdt050579.github.io/AppCUI-rs/chapter-2/main_window.html)
* **Frame app** — `App::frame_app(...)`. Implement `FrameApp` and paint every frame (30 FPS by default). Good for games and animations. [Details](https://gdt050579.github.io/AppCUI-rs/chapter-2/frame_app.html)
* **Input app** — `App::input_app(...)`. Implement `InputApp` and repaint only when input is processed. Good for editors and menus. [Details](https://gdt050579.github.io/AppCUI-rs/chapter-2/input_app.html)
* **Scene app** — `App::scene_app(...)`. Several scenes share one data value and paint every frame. Good for multi-screen games. [Details](https://gdt050579.github.io/AppCUI-rs/chapter-2/scene_app.html)

```rust
App::main_window(MyWindow::new).run()?;   // one full-screen window
```

|                        | Multi-window            | Main window                           | Frame app             | Input app             | Scene app                          |
| ---------------------- | ----------------------- | ------------------------------------- | --------------------- | --------------------- | ---------------------------------- |
| Constructor            | `App::new()`            | `App::main_window(...)`               | `App::frame_app(...)` | `App::input_app(...)` | `App::scene_app(...)`              |
| UI Model               | Retained                | Retained                              | Immediate             | Immediate             | Immediate                          |
| Who paints             | Framework               | Framework                             | You                   | You                   | You                                |
| Windows                | Many, movable           | One, fixed, full screen               | None                  | None                  | None (scenes)                      |
| Stock controls, themes | Yes                     | Yes                                   | No                    | No                    | No                                 |
| App bar, command bar   | Yes                     | Yes                                   | No                    | No                    | No                                 |
| Custom desktop         | Yes                     | No                                    | No                    | No                    | No                                 |
| Screen updates         | On UI events            | On UI events                          | Every frame           | On processed input    | Every frame                        |
| Exit                   | `Esc` or `App::close()` | `Esc` (`on_cancel`) or `App::close()` | `Esc` (`.auto_close`) | `Esc` (`.auto_close`) | `Esc` or `Context::close()`        |
| Typical use            | Several-window apps     | A single full-screen tool             | Games, animations     | Editors, menus        | Multi-screen games                 |

`ModalWindow` dialogs work in every mode (in a ModalWindow you can use all existing UI controls)

Each mode has a ready-made project template. See [Start from a template](#start-from-a-template).

## 🚀 Quick Start

### Start from a template

The fastest way to start is with [cargo-generate](https://github.com/cargo-generate/cargo-generate) and one of the [AppCUI templates](https://github.com/gdt050579/appcui-templates):

```bash
cargo install cargo-generate
cargo generate gdt050579/appcui-templates
```

Pick a template, enter a project name and answer a few questions, then run `cargo run` in the new folder. There is one template for each mode:

| Template       | Mode         | Good for                                 |
| -------------- | ------------ | ---------------------------------------- |
| `main-window`  | Main window  | One full-screen tool, with a command bar |
| `multi-window` | Multi-window | A desktop with menus and several windows |
| `frame-app`    | Frame app    | Animations and simple one-screen games   |
| `input-app`    | Input app    | Editors and menus that redraw on input   |
| `scene-app`    | Scene app    | Games and tools with several screens     |

You can also name the template and the project directly:

```bash
cargo generate gdt050579/appcui-templates main-window --name my-app
```

Each generated project includes a UI test that you can run with `cargo test`.

### Start from scratch

Add the following to your `Cargo.toml`:

```toml
[dependencies]
appcui = "0.5"
```

Then create a new Rust project and add the following code:

```rust
use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = Window::new(
                "Test",
                LayoutBuilder::new().alignment(Alignment::Center).width(30).height(9).build(),
                window::Flags::Sizeable,
            );
            win.add(Label::new(
                "Hello World !",
                LayoutBuilder::new().alignment(Alignment::Center).width(13).height(1).build(),
            ));
            win
        })
        .run()
}
```

Or a more compact version using proc-macros:

```rs
use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("Test,a:c,w:30,h:9");
            win.add(label!("'Hello World !',a:c,w:13,h:1"));
            win
        })
        .run()
}
```

Then run the project with `cargo run`. You should see a window with the title `Test` and the text `Hello World !` in the center.

Alternatively, you can use the frame-based or input-based mode to create applications that can access the screen directly (without needing the entire UI architecture):

```rs
use appcui::prelude::*;

struct HelloWorld;
impl InputApp for HelloWorld {
    fn on_paint(&self, surface: &mut Surface) {
        surface.write_string(0, 0, "Hello World !", charattr!("white"), false);
    }
}
fn main() -> Result<(), appcui::system::Error> {
    App::input_app(HelloWorld {}).run()
}
```

## 🧪 Examples

AppCUI-rs comes with a set of examples to help you get started. You can find them in the [examples](examples) folder, including:
- **Games** such as [Tic Tac Toe](examples/tic-tac-toe/), [Snake](examples/snake/), [Flappy Bird](examples/flappy), [Minesweeper](examples/minesweeper/), [Ram it](examples/ramit/), [PacMan](examples/games/), [Chess](examples/games/), [Connect Four](examples/games/), [2048](examples/games/), [Memory](examples/memory/), [Tetris](examples/games/), [Mancala](examples/mancala/)
- **Utilities** such as [Calculator](examples/calculator/), [CSV Viewer](examples/csv_viewer/), [Temperature Converter](examples/temperature_convertor/), [HexViewer](examples/hexview/), or a [Timer](examples/timer/)
- **Animations** such as [Matrix](examples/matrix/), [Game of Life](examples/game_of_life/), [Fractals](examples/fractals/), [Plasma](examples/plasma/) or [Spiral](examples/spiral/)
- **Controls**/**Widgets** such as [Button](examples/buttons/), [CheckBox](examples/checkboxes/), [ComboBox](examples/combobox/), [DatePicker](examples/datepicker/), [ListView](examples/listview/), [TreeView](examples/treeview/), [TreeView Compact](examples/treeview_compact/), [Vertical Bar Chart](examples/vbarchart_editor/), [Markdown Composer](examples/markdown_composer/) and many more.
- **Dialogs** such as [Notification](examples/notification_dialogs/) or [Input](examples/input_dialog/)

## 🛠️ A more complex example

An example that creates a window with a button that, when pressed, increases a counter.

```rust
use appcui::prelude::*;

// Create a window that handles button events and has a counter
#[Window(events = ButtonEvents)]
struct CounterWindow {
    counter: i32
}

impl CounterWindow {
    fn new() -> Self {
        let mut w = Self {
            // set up the window title and position
            base: window!("'Counter window',a:c,w:30,h:5"),
            // initial counter is 1
            counter: 1            
        };
        // add a single button with the caption "1" (like the counter)
        w.add(button!("'1',d:b,w:20"));
        w
    }
}
impl ButtonEvents for CounterWindow {
    // When the button is pressed, this function will be called
    // with the handle of the button that was pressed
    // Since we only have one button, we don't need to store its handle 
    // in the struct, as we will receive the handle via the on_pressed method
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        // increase the counter
        self.counter += 1;
        // create a text that contains the new counter
        let text = format!("{}",self.counter);
        // acquire a mutable reference to the button using its handle
        if let Some(button) = self.control_mut(handle) {
            // set the caption of the button to the new text
            button.set_caption(&text);
        }
        // Tell the AppCUI framework that we have processed this event
        // This allows AppCUI to repaint the button
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    // create a new application, add a CounterWindow, and start the event loop
    App::new().window(|| CounterWindow::new()).run()
}
```

## 📊 Benchmarks

AppCUI-rs is fast. You can see the benchmarks [here](https://gdt050579.github.io/AppCUI-rs/benchmarks/benchmarks.html).
- `~1 nano second` per cell to build a frame (a 200x60 screen repaints in `0.1 milli seconds or less`)
- `95-97%` of a frame's time is the terminal, not AppCUI
- The backend matters, and so does the terminal it runs in

## 🛣️ Roadmap

- [x] Basic set of widgets and support for Windows, Linux, and macOS
- [x] WebGL / WebAssembly support
- [x] Frame-based mode support (ideal for game development)
- [x] Input-based mode support (for applications that require user input)
- [ ] OpenGL / SDL / Vulkan support
- [ ] Editor support (syntax highlighting, code folding, etc.)
- [x] Rich Text support (rich text editing, formatting, etc.)
- [ ] Sixel support for terminal graphics
- [x] Property Grid control

## 🤝 Contributing

Contributions, issues, and feature requests are welcome!  
Check out [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

Join the discussion in [GitHub Discussions](https://github.com/gdt050579/AppCUI-rs/discussions).
