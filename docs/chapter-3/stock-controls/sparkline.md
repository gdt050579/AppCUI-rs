# Sparkline

A `Sparkline` draws the most recent values of a numeric series as a compact row of characters, optionally followed by the newest value. It shows the trend of a series where a [LineChart](linechart.md) does not fit: next to a label, in a status panel, or in a dashboard tile. The value type `T` is any numeric type that implements `Number`: `i8`, `i16`, `i32`, `i64`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `usize`, `isize`, `f32`, or `f64`.

```text
CPU     ▂▃▂▅▇█▆▃    42%
Memory  ⣀⣤⣤⣶⣿⣿    61%
```

Create one with `Sparkline::new` (a layout and initialization flags) or with the `sparkline!` macro. With `Sparkline::new`, name the numeric type on the variable or with a turbofish:

```rs
let a: Sparkline<i32> = Sparkline::new(layout!("x:1,y:1,w:20"), sparkline::Flags::None);
let b = Sparkline::<f64>::new(layout!("x:1,y:2,w:20"), sparkline::Flags::ShowValue);
```

The macro takes the numeric type as its first parameter:

```rs
let a = sparkline!("i32,x:1,y:1,w:20");
let b = sparkline!("type:f32,values:[1.5,2.0,1.0],flags:ShowValue,x:1,y:2,w:20");
let c = sparkline!("u32,scale:Fixed(0,100),nf:{dec,suffix:'%'},flags:ShowValue,x:1,y:3,w:20");
```

A new sparkline has no values. It stores at most 1024 values, scales them with `BarScale::FitData`, and uses the first chart color of the theme. Integer values are formatted with thousands separators. Floating-point values are formatted with two decimals.

A Sparkline supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name           | Type    | Positional parameter | Purpose                                                                                                     |
| ------------------------ | ------- | -------------------- | ----------------------------------------------------------------------------------------------------------- |
| `type` or `class`        | String  | **Yes** (first)      | Numeric type of the values (`i32`, `f64`, ...). Mandatory                                                   |
| `values` or `data`       | List    | **No**               | Initial values, written as literals of the numeric type (`[10, 20]` for `i32`, `[1.0, 2.5]` for `f64`)       |
| `scale`                  | String  | **No**               | How values map onto the levels of a column. See [Scale](#scale)                                               |
| `style`                  | String  | **No**               | Characters used for the bars: `Block` (default), `Braille`, or `HeatMap`. See [Glyphs](#glyphs)               |
| `displayed-value`        | String  | **No**               | Number written by `ShowValue`: `Last` (default), `VisibleAverage`, or `Average`. See [Value text](#value-text) |
| `capacity`               | Integer | **No**               | Maximum number of stored values (at least 1)                                                                |
| `numeric-format` or `nf` | Dict    | **No**               | Format of the value text                                                                                    |
| `value-width` or `vw`    | Integer | **No**               | Minimum width reserved for the value text (0 to 255)                                                        |
| `attr` or `color`        | Dict    | **No**               | Color of the bars                                                                                           |
| `flags`                  | Flags   | **No**               | Initialization flags                                                                                        |

## Flags

* `sparkline::Flags::ShowValue` or `ShowValue` (for macro initialization) — draws the displayed value to the right of the bars.

## How values are drawn

Every value takes one column, and the newest value is in the rightmost one. If there are more values than columns, only the newest ones are drawn; the others are kept (up to the capacity) and show up when the control gets wider. If there are fewer values than columns, the empty columns are on the left.

The control is always one row tall. A larger height in the layout is clamped to one row.

## Glyphs

`style` chooses the characters. The same values are available from `set_type` as `sparkline::Type`.

* `Block` or `block` — 8 block characters, from a thin bar to a full cell: `▁▂▃▄▅▆▇█`. This is the default.
* `Braille` or `braille` — 4 Braille characters, filling the cell from the bottom (2, 4, 6, then all 8 dots): `⣀⣤⣶⣿`.
* `HeatMap` or `heat-map` — 4 shades, from light to solid: `░▒▓█`.

The same values with the three styles:

```text
▁▂▁▄▆█▇▃
⣀⣀⣀⣤⣶⣿⣶⣤
░░░▒▓█▓▒
```

The lowest value is drawn as the smallest character, not as an empty column: an empty column always means that there is no data.

**Missing data.** For `f32` and `f64`, NaN and infinite values are gaps. They take one column, are drawn empty, and are ignored by the scale. Integer types have no gap value.

```rs
sensor.add_value(f32::NAN); // the sensor did not answer
```

## Scale

`scale` chooses how values become heights. The same values are available from `set_scale` as `sparkline::BarScale<T>`.

* `FitData` or `fit` — the smallest and the largest visible values stretch over the full height. This is the default. Equal values are drawn at half height.
* `FromZero` or `zero` — the range also includes zero.
* `FromZeroMinRange(min, max)` or `zero-min-range(min, max)` — same as `FromZero`, and the range also includes `min` and `max`.
* `Fixed(min, max)` or `fix(min, max)` — uses a fixed range. Values outside it are drawn at the nearest edge. If `min` is not smaller than `max`, every value is drawn at half height.

> **Important:** the default scale is `FitData`, while the other charts ([LineChart](linechart.md), [VBarChart](vbarchart.md), [HBarChart](hbarchart.md)) start with `FromZero`. `FitData` makes the trend visible, but it can also make small changes look large: a value that moves between 50 and 51 uses the full height. Use `Fixed` for values with known limits, such as percentages, or when several sparklines have to be compared.

The range is computed from the visible values only, so an old spike stops flattening the chart once it leaves the visible area.

Negative values are supported. A bar grows from the bottom of the cell, not from a zero line.

## Value text

With `ShowValue`, the displayed value is written on the same row, aligned to the right, with at least one empty cell between it and the bars. `displayed-value` chooses which number, and the same values are available from `set_displayed_value` as `sparkline::DisplayedValue`.

* `Last` or `last` — the newest value. This is the default.
* `VisibleAverage` or `visible-average` — the mean of the finite values drawn as bars.
* `Average` or `average` — the mean of every finite stored value, including values that have scrolled off the left. The bars still show only the visible window.

The space reserved for the text is the larger of the value width (6 cells by default) and the length of the text. Choose a value width that fits every expected value, so that the bars do not shift when the length of the text changes. For `VisibleAverage`, a text longer than the value width narrows the set of bars being averaged; a shorter text does not widen it again.

* If there is no room for the text and at least one bar, the text is not drawn and the bars use the full width. The number is never truncated.
* If there are no values, the space stays empty.
* If the displayed value is a gap, or every value in the mean is a gap, the text is `-`. Gaps are left out of both means.

Values are converted to `f64` before they are formatted, so integers above 2<sup>53</sup> lose some precision. An integer sparkline has no decimals by default, so the average of 10 and 11 is written as `10` until the format asks for decimals.

## Events

A sparkline emits no events.

## Methods

Besides the [Common methods for all Controls](../common_methods.md), a sparkline also has the following additional methods:

| Method                   | Purpose                                                                                                   |
| ------------------------ | --------------------------------------------------------------------------------------------------------- |
| `add_value(...)`         | Appends a value. Drops the oldest one if the capacity is exceeded                                         |
| `add_values(...)`        | Appends several values, in order                                                                          |
| `set_values(...)`        | Replaces all values                                                                                       |
| `clear()`                | Removes all values. The settings are kept                                                                 |
| `values()`               | Iterates over the stored values, from the oldest to the newest                                            |
| `last_value()`           | Returns the newest value, or `None` if there are no values                                                |
| `count()`                | Returns the number of stored values                                                                       |
| `capacity()`             | Returns the maximum number of stored values                                                               |
| `set_capacity(...)`      | Sets the maximum number of stored values (0 is treated as 1). Drops the oldest values if needed           |
| `set_scale(...)`         | Sets how values map to heights                                                                            |
| `set_type(...)`          | Sets the characters used for the bars (`Type::Block`, `Type::Braille`, or `Type::HeatMap`)               |
| `set_displayed_value(...)` | Sets the number written by `ShowValue` (`DisplayedValue::Last`, `DisplayedValue::VisibleAverage`, or `DisplayedValue::Average`) |
| `set_number_format(...)` | Sets the format of the value text                                                                         |
| `set_value_width(...)`   | Sets the minimum width reserved for the value text                                                        |
| `set_attr(...)`          | Sets the color of the bars. `None` uses the theme color. A disabled sparkline uses the inactive color     |

These methods do not repaint the screen by themselves. The screen is repainted when the event handler that calls them returns `EventProcessStatus::Processed`.

## Key association

A sparkline does not receive any input and as such it has no key associated with it. It is never focused and is skipped by `Tab`.

## Example

The following code adds a new value every second. A larger example is available in [examples/sparkline](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/sparkline).

```rs
use appcui::prelude::*;
use std::time::Duration;

#[Window(events = TimerEvents)]
struct Monitor {
    cpu: Handle<Sparkline<u32>>,
}

impl Monitor {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Monitor,a:c,w:44,h:5"),
            cpu: Handle::None,
        };
        w.add(label!("CPU,x:1,y:1,w:6"));
        let mut cpu = Sparkline::<u32>::new(layout!("x:8,y:1,w:32,h:1"), sparkline::Flags::ShowValue);
        cpu.set_scale(sparkline::BarScale::Fixed { min: 0, max: 100 });
        cpu.set_number_format(FormatNumber::new(10).suffix("%"));
        w.cpu = w.add(cpu);
        if let Some(timer) = w.timer() {
            timer.start(Duration::from_secs(1));
        }
        w
    }
}

impl TimerEvents for Monitor {
    fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
        let h = self.cpu;
        if let Some(cpu) = self.control_mut(h) {
            cpu.add_value(((ticks * 37) % 101) as u32); // replace with a real reading
        }
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(Monitor::new).run()
}
```
