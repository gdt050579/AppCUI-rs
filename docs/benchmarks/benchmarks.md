# Benchmarks

## Architecture considerations

AppCUI never draws directly on the terminal. Every control paints into an **internal screen** that lives in memory (a `Surface`), and a **backend** then writes that screen to the real terminal. Keeping these two steps apart is what makes it possible to run the same application on different terminals, but it also means that "how fast is AppCUI?" is really several different questions.

```
   keyboard / mouse / timer / resize events
                     │
                     ▼
          ┌──────────────────────┐
          │  Controls and layout │   
          └──────────┬───────────┘
                     │  paint
                     ▼
          ┌──────────────────────┐
          │    Internal screen   │   
          │      (Surface)       │   
          └──────────┬───────────┘
                     │  backend.update_screen(&surface)
                     ▼
          ┌──────────────────────┐
          │       Backend        │   
          │  (surface -> output) │
          └──────────┬───────────┘
                     │  escape sequences, or API calls
                     ▼
          ┌──────────────────────┐
          │  Terminal / console  │   
          └──────────────────────┘
```

### The internal screen

The internal screen is a rectangular grid with the same size as the terminal. Every cell stores a character code, a foreground color, a background color and a set of flags (bold, underline, ...). Controls never see the terminal, they only paint into this grid.

AppCUI is **event driven**. It does not redraw continuously: when something requests a repaint (an input event, a timer tick, a resize, ...), the whole control tree is painted into the internal screen and the backend is called once with the finished result. If nothing happens, nothing is painted and nothing is written to the terminal. This matters for benchmarking, because there is no frame loop to measure: a benchmark has to generate events (or timer ticks) to force repaints.

### The backend

The backend turns the internal screen into something that the terminal understands. The way it does that is different for each backend. For example:

| Backend           | How the screen reaches the terminal                                                                                                       |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `windows_vt`      | ANSI / VT escape sequences, written to the console. It currently writes the whole screen on every update.                                 |
| `windows_console` | No escape sequences. It fills an array of console cells and writes the whole region with the Windows console API (`WriteConsoleOutputW`). |
| `crossterm`       | Uses the `crossterm` library. It keeps a copy of what it has already painted and only sends the cells that have changed.                  |
| `termios`         | ANSI / VT escape sequences on Unix terminals. Like `windows_vt`, it currently writes the whole screen on every update.                    |
| `debug`           | No terminal at all. It is driven by a script and is used for tests and benchmarks.                                                        |

> The "writes the whole screen" and "only sends changed cells" behaviors describe the current implementations and can change between versions.

### Different computations

Because of this split, the time needed to show a frame is the sum of three different costs that depend on different things:

| Step                | What it does                                                                  | Depends on                                                                                                                                                                      |
| ------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Build the screen | Process events, compute layouts, paint the controls into the internal screen. | The controls on screen and how complex they are. It is **independent of the backend and of the terminal**.                                                                      |
| 2. Send the screen  | The backend converts the internal screen into output and writes it.           | The screen size, how many cells changed, the backend (and what it sends), how it writes.                                                                                        |
| 3. Show the screen  | The terminal parses the output and renders it.                                | The terminal. AppCUI does not control it, but it affects step 2: when the terminal is slower than the application, the write blocks, and the time shows up in the backend call. |

These costs are measured in different ways:

* **Step 1** is measured with the `debug` backend. It produces no output, so the result isolates AppCUI itself: layout, event handling and painting.
* **Steps 2 and 3** can only be measured together, with a real backend running in a real terminal. When AppCUI is built with the `BENCHMARKS` feature, the runtime measures the time spent inside `backend.update_screen(...)` and the number of times it was called. That is what the ` > Update Screen` row of the benchmark tool reports.

The following sections use this split: **AppCUI performance** covers step 1, and **Backend performance** covers steps 2 and 3.

## AppCUI performance

## Backend performance

## Benchmark tool

The `benchmark` project (in the `benchmark` folder of the repository) is a command line tool that runs a set of scenarios and prints how long each of them takes. It is a normal member of the cargo workspace and uses AppCUI with the `BENCHMARKS` feature (which collects the timing statistics) and the `CROSSTERM` feature (so that the `crossterm` backend can be selected).

### Building and running

Always use a release build. Timings from a debug build measure unoptimized code and are not meaningful.

```
cargo run --release -p benchmark -- <command> [arguments]
```

or, after building it once, run the executable directly (`target/release/benchmark` on Linux and macOS, `target\release\benchmark.exe` on Windows):

```
benchmark <command> [arguments]
```

Running it without arguments prints the help text.

> All arguments are converted to lowercase before they are parsed, including file names. On case-sensitive file systems, use lowercase names for `--output-file`.

### Commands

| Command          | What it does                                                                            |
| ---------------- | --------------------------------------------------------------------------------------- |
| `help`           | Shows the help text.                                                                    |
| `list [options]` | Lists the available benchmarks (and suites). `--filter` can be used to narrow the list. |
| `run [options]`  | Runs the benchmarks that match the options and prints a results table.                  |
| `suite <name>`   | Runs a predefined group of benchmarks with fixed parameters (see below).                |

### Options

| Option                           | Default         | Description                                                                                                                                                                     |
| -------------------------------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--filter <text>`                | empty (all)     | Runs only the benchmarks whose name contains `<text>` (case insensitive). For example `--filter window` runs `Window::Drag`, `Window::Controls` and `Window::Overlapping`.      |
| `--times <count>`                | 10              | How many times the benchmark is repeated (iterations, repaints or frames, depending on the scenario). Must be greater than 0. Use a few hundred or more for stable results.     |
| `--screen-size <width>x<height>` | 180x60          | The size of the screen, between 1 and 1000 for each dimension.                                                                                                                  |
| `--elements-count <count>`       | 50              | The number of elements (buttons, labels, ...) that scenarios with many controls create. Must be greater than 0.                                                                 |
| `--show-screen`                  | off             | Scenarios driven by a debug script also print the screen after each step. Useful to check what a scenario does. It slows the run down a lot, so do not use it for measurements. |
| `--output-file <file>`           | none            | Writes the results table to the file instead of printing it. Progress messages are still printed to the console.                                                                |
| `--backend <name>`               | the default one | The backend used by scenarios that run on a real terminal. Valid names: `windows-console` and `windows-vt` (Windows only), `termios` (Unix only) and `crossterm`.               |
| `--use-terminal-screen-size`     | off             | Does not change the size of the terminal. The scenario uses the current size of the terminal instead of `--screen-size`, and the table reports the size that was actually used. |

`--backend` and `--use-terminal-screen-size` are only used by scenarios that run on a real terminal (currently `Terminal::EntireScreenUpdate`).

### Scenarios

The scenarios fall into three groups, matching the architecture described above:

| Group                                                         | Scenario                        | Description                                                        |
| ------------------------------------------------------------- | ------------------------------- | ------------------------------------------------------------------ |
| Surface only (no application)                                 | `Surface::WriteChar`            | Write normal chars to a surface.                                   |
|                                                               | `Surface::WriteTransparentChar` | Write transparent chars to a surface.                              |
|                                                               | `Sprite::Fill`                  | Fill a sprite with a character.                                    |
| Application on the debug backend (script driven, no terminal) | `Desktop::ForceRepaint`         | An empty desktop.                                                  |
|                                                               | `Panel::Nested`                 | Nested panels inside a window.                                     |
|                                                               | `Window::Overlapping`           | Windows overlapping each other on a screen.                        |
|                                                               | `Window::Controls`              | Windows with different controls (list, buttons, checkboxes, etc.). |
|                                                               | `TextField::TypeText`           | Type various chars into a text field.                              |
|                                                               | `Window::Drag`                  | Drag a window from one position to another and back.               |
|                                                               | `Button::Tab`                   | Move focus between buttons with the Tab key.                       |
| Application on a real backend and terminal                    | `Terminal::EntireScreenUpdate`  | Update the entire screen every 1 ms.                               |

The first two groups never write to a terminal, so they measure AppCUI itself (step 1 in the architecture section). `Terminal::EntireScreenUpdate` is the only scenario that writes to the terminal it is started in, so it also measures the backend and the terminal (steps 2 and 3). It takes over the terminal, so do not touch or resize the window while it runs.

### Suites

A suite runs all the scenarios of the first two groups with fixed parameters (1000 repetitions). `Terminal::EntireScreenUpdate` is not part of any suite.

| Suite         | Screen size | Elements per application |
| ------------- | ----------- | ------------------------ |
| `full-screen` | 200x60      | 50                       |
| `complex`     | 300x100     | 250                      |
| `extreme`     | 1000x1000   | 1000                     |

### Reading the results

The results are printed as a table (or written to the `--output-file`):

```
Benchmark outputs:
 +--------------------------------+-------------+-----------+----------------------------------------------
 | Test Name                      |  Duration   | Scr. Size | Description
 +--------------------------------+-------------+-----------+----------------------------------------------
 | Terminal::EntireScreenUpdate   |     3.02 ms | 420x100   | Update the entire screen every 1ms
 |  > Update Screen               |     2.88 ms | 420x100   | The time taken to update the screen
 +--------------------------------+-------------+-----------+----------------------------------------------
```

* **Duration** is an average per repetition, in milliseconds. For scenarios that start an application, it is the total time the application ran divided by `--times`, so it includes the start-up and the first paint. With a small `--times` this inflates the average, which is another reason to use a larger value.
* ` > Update Screen` is printed under every scenario that starts an application. It is the total time spent in `backend.update_screen(...)` divided by the number of screen updates (which can differ slightly from `--times`). For scenarios on the debug backend this is only the cost of the (empty) debug backend. For `Terminal::EntireScreenUpdate` it is the time the backend and the terminal need to take one frame.
* **Scr. Size** is the size of the screen used by the scenario. For `Terminal::EntireScreenUpdate` it is the real size of the terminal.

The results depend on the machine, so only compare numbers that were obtained on the same machine, with the same terminal, font and window size, and the same `--times`.

### Notes on `Terminal::EntireScreenUpdate`

This scenario starts a timer with a 1 ms interval and changes every cell of the screen on each tick, so that every frame has to be sent to the terminal in full. Keep in mind that:

* The ticks cannot come faster than the timer resolution of the operating system. On Windows the default resolution is around 15.6 ms, so the `Duration` column stays close to 16 ms however fast the backend is.
* Compare ` > Update Screen` with `Duration`. If the first one is much smaller, the application is mostly waiting for the next tick and the run is limited by the timer. If it is close to `Duration` (for example above 90%), frames are produced back-to-back and the number reflects how fast the backend and the terminal can take a frame.
* The size of the terminal matters. A larger screen means more work per frame, which makes it easier to go past the timer limit. Use `--use-terminal-screen-size` on terminals where the application cannot resize the window, and use the same font and window size for runs that you want to compare.

### Examples

List all benchmarks and suites:

```
benchmark list
```

Run every scenario whose name contains `window`, 500 times each, at 200x60:

```
benchmark run --filter window --times 500 --screen-size 200x60
```

Run a predefined suite:

```
benchmark suite full-screen
```

Measure the real terminal with the `crossterm` backend, using the size of the current window, and save the results:

```
benchmark run --filter terminal --times 1000 --backend crossterm --use-terminal-screen-size --output-file crossterm.txt
```
