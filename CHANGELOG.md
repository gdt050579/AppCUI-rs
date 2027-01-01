# Changelog

All notable changes to AppCUI-rs are listed here, newest first.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Each version links to its GitHub release, which has
screenshots and the full notes.

## [0.5.19] - 2027-01-01

### Added
- **VirtualListBox** control: a list box for very large lists (millions of text items) that does not own
  its items (#315). It only knows the number of items and asks for the visible ones with the
  `on_items_requested` event; the application answers with `update_item` / `update_item_with`, right away
  or later (for example from a background task). Only the items around the visible ones are kept in
  memory (256 by default). Supports:
  - items with several lines (`MultiLine`) and word wrapping (`WordWrap`, re-wrapped when the list is
    resized), with a maximum item height (32 lines by default, `…` when an item is cut);
  - a color and a small (`SmallIcons`) or large (`LargeIcons`, also emoji) icon for every item, used like
    in `ListView` (only while the list has the focus);
  - check boxes (`CheckBoxes`) kept by the control for the whole list, one bit per item and only for the
    part that was changed, so they survive scrolling and invalidation. `Space`, `Insert`, `Shift+Up` /
    `Shift+Down`, `Ctrl+A` (check all / uncheck all) and a click on the check box change them;
  - placeholders for items that are still loading (`Loading ...`) or failed (`<error>`), both
    configurable, and a message for an empty list;
  - `is_item_requested`, so a slow source can skip the items the user has scrolled away from, and
    `invalidate_items` / `invalidate_all` / `set_count` when the data changes;
  - the `ScrollBars`, `AutoScroll` and `HighlightSelectedItemWhenInactive` flags;
  - the `VirtualListBoxEvents` event trait: `on_items_requested`, `on_current_item_changed`,
    `on_item_checked`, `on_all_items_checked` and `on_item_action` (`Enter` or double click).
  Created with `VirtualListBox::new` or `virtuallistbox!`.
- `virtual_list_box` example with three windows, opened from a menu: one million items, the emoji between
  U+1F90C and U+1F9FF (colors, icons, check boxes and descriptions of 1 to 3 lines), and a slow source
  that provides the items from a background task.

### Fixed
- Events raised while the layout is computed (for example from `on_resize`) are now handled and painted
  in the same step, instead of waiting for the next key or mouse event. On the Windows console, a newly
  shown control could stay unpainted (for example, items shown as `Loading ...`) until the first input.

### Documentation
- new VirtualListBox chapter, rustdoc for every public item of `ui::virtuallistbox`, and the
  `virtuallistbox!` macro.
- README and the stock controls list include the VirtualListBox.
- the list of event traits in the Event Loop chapter includes `GenericHStackedBarChartEvents`,
  `PropertyGridEvents` and `VirtualListBoxEvents`.

## [0.5.18] - 2026-12-29

### Added
- **PropertyGrid** control: shows the properties of an object as name / value rows, sorted by name
  and organized in collapsible groups, and lets the user edit them in place (#208). Supports:
  - 16 property kinds: `Bool`, `Integer`, `Unsigned`, `Float`, `String`, `Password`, `Custom`,
    `Char`, `Color`, `Key`, `Size`, `Point`, `Rectangle`, `Enum`, `Flags` and `Rating` (up to 10
    stars);
  - an editor for each kind: a text field (with a character filter) for strings, numbers, sizes and
    points; a list for enumerations; check boxes for flags; a palette (and, with `TRUE_COLORS`, an
    RGB page) for colors; four fields for rectangles; a 7-row text panel for custom properties; a
    two-part character / code editor for characters; and key capture for keys. Editors that need more
    room open a panel below the row, above it, or over it, and fall back to editing on the row;
  - number formats per property (base, digit grouping, padding, decimals, prefix and suffix) and
    `min` / `max` limits. Integers can be typed in decimal, `0x`, `0b` or `0o`, with `_` between
    digits;
  - optional properties (`None` toggle on the row, `Delete` clears the value) and read-only
    properties;
  - the `ScrollBars` and `SearchBar` flags (the search bar filters the properties by name);
  - resizing the name column with the mouse or `Ctrl+Left` / `Ctrl+Right`, and double click on the
    separator to fit the longest name;
  - error reporting: a rejected value (out of range, or an error returned by the object) is shown in
    the value column until the next key or mouse press;
  - the `PropertyGridEvents` event trait: `on_property_changed`, `on_property_selected`,
    `on_object_changed` and `on_property_update_error`;
  - `set_object`, `refresh`, `update_property` and `apply_change`, so the object stays owned by the
    window and the grid only reads it through the `Properties` trait.
  Created with `PropertyGrid::new` or `propertygrid!`.
- `Properties` trait (with `PropertyDescriptor`, `PropertyId`, `PropertyKind`, `PropertyValue`,
  `PropertyValueBuilder` and `ValueRef`) that describes an object shown in a `PropertyGrid`, and the
  `PropertyEnum` and `PropertyFlags` traits for enums and bit-flag types shown as lists of names.
- `#[derive(Properties)]` proc-macro: every field with a `#[Property(...)]` attribute becomes a property.
  The attribute accepts `name`, `group`, `type`, `readonly`, `format(...)`, `min`, `max`, `get` and
  `set` (a setter can return `()` or `Result<(), String>`). The type is worked out from the field type
  when possible, `Option<T>` fields are optional properties, properties computed by a method are
  declared on the structure, and a `PropertyId` constant is added for each property.
- `#[derive(PropertyEnum)]` proc-macro for enums with no fields, with `#[Property(name: ...)]` to rename
  a variant.
- `propertygrid!` proc-macro (`appcui_proc_macro` 0.3.18), together with the `PropertyGridEvents`
  event trait wiring for windows, modal windows and the main window.
- `Window::update_control_with(handle, &mut object, |control, object| ...)`: runs a callback over a
  control and an object given by the caller (for example a field of the window), and returns the
  result of the callback.
- `Number::as_u64()` and `Number::as_i64()`: convert a number to `u64` / `i64`, or return `None` if it is
  negative (for `as_u64`), has a fractional part, or does not fit.
- new example: `propertygrid`, a bouncing ball whose settings (position, size, speed, colors,
  characters, border, rating, a login and a stop switch) are edited in a property grid while it moves.

### Changed
- `EnumBitFlags` dependency bumped to 1.1 (its `property_flags = true` option implements
  `PropertyFlags`).
- `appcui_proc_macro` bumped to 0.3.18.
- **FormatNumber** is faster: integers are about 2x faster with digit grouping and up to 7x faster in
  hex, octal and binary. Floats with a fixed number of decimals are about as fast as before. This speeds up
  every ListView, TreeView and chart column that uses a numeric, currency, size or temperature format.
- **TextField** now uses an internal text editing component (shared with the PropertyGrid editors).
  Its behavior is the same.

### Added
- **DatePicker**: the mouse wheel changes the date by one day (or moves the highlighted date by one week
  while the calendar is open), like the `Up` and `Down` keys. By @JayChauhan2 in #372 (#364)
- **ColorPicker**: the mouse wheel changes the selected color (one row at a time while the color grid is open). By @minutechreview in #373 (#365)

### Fixed
- **DropDownList / ComboBox**: when no item is selected yet, the first mouse wheel step now selects the first
  item, like the `Up` and `Down` keys, instead of jumping to the last one. By @JayChauhan2 in #369 (#367)
- **FormatNumber**: floats with decimals no longer lose a digit to floating-point error. For example,
  `0.29` with 2 decimals was shown as `0.28`, and `-20.4°C` as `-20.3°C`. Values are still truncated, not
  rounded (`1.999` with 2 decimals is `1.99`).
- **FormatNumber**: the smallest value of a signed type, such as `i64::MIN`, no longer panics in debug builds.
- **FormatNumber**: `NaN` and infinite floats are shown as `NaN`, `inf` and `-inf` instead of `0` or
  `18446744073709551615`, and floats larger than `u64::MAX` keep all their digits instead of being capped.

### Documentation
- new PropertyGrid chapter, with a screenshot, and new Object Traits chapters for `Properties` (with
  `#[derive(Properties)]`) and for `PropertyEnum` / `PropertyFlags`.
- rustdoc for every public item of `ui::propertygrid`.
- README and the stock controls list include the PropertyGrid, and the Property Grid item on the
  roadmap is checked.
- the gallery has a PropertyGrid animation, and its "Lists, Trees and Graphs" section is renamed to
  "Data viewers & Management".
- ComboBox chapter has a new "Mouse association" section that describes the mouse wheel, and new unit tests cover it. By @Lazorisnotgood in #371 (#366)
- DropDownList chapter has a new "Mouse association" section that describes the mouse wheel, and new unit tests cover it. By @JayChauhan2 in #369 (#367)
- Selector chapter has a new "Mouse association" section that describes the mouse wheel, and new unit tests cover it when the list is closed. By @JayChauhan2 in #370 (#368)

## [0.5.17] - 2026-12-25

### Added
- **ChartLegend** control: shows markers and labels that explain the colors of a chart, on a row,
  on a column or in a grid. An entry can have a description that is shown in a tooltip when the entry
  is hovered. The legend is display only: it receives mouse hover events but never takes the focus or
  clicks. Created with `ChartLegend::new` or `chartlegend!`. By @tncraft2011-webdeveloper in #362 (#284)
- **TreeView** flag `Compact`: draws a tighter tree with one-character fold signs (`►` folded,
  `▼` expanded, `●` for items with no children) and 1-cell connectors. Compact mode can also be
  switched at runtime with `TreeView::set_compact_mode(bool)`. `treeview!` accepts `Compact`. (#352, #209)
- **NumericSelector**: the mouse wheel changes the value by one `step`, up to `max` or down to `min`.
  It is ignored with the `ReadOnly` flag and while a value is being typed. By @MeHalogen in #357 (#354)
- **TextArea**: the mouse wheel scrolls the text up or down by one line. By @fazal-bhinder in #359 (#356)
- **Password**: text can be pasted with `Ctrl+V` or `Shift+Insert`. Control characters in the pasted
  text are removed. By @jh-cmd-project in #358
- **ListView / TreeView** `CurrencyFormat::Nano` (`XNO 1,234.50`) and `CurrencyFormat::NanoSymbol`
  (`Ӿ 1,234.50`) for Nano (XNO) amounts. By @dhyabi2 in #361
- project templates for [cargo-generate](https://github.com/cargo-generate/cargo-generate), one for
  each application mode (`main-window`, `multi-window`, `frame-app`, `input-app` and `scene-app`).
  Start a new project with `cargo generate gdt050579/appcui-templates`. The templates are in the
  [appcui-templates](https://github.com/gdt050579/appcui-templates) repository.
- new example: `chartlegend`, by @tncraft2011-webdeveloper in #362.
- new example: `treeview_compact`, a window with a checkbox that turns TreeView compact mode on
  and off.

### Fixed
- **Windows Console** backend: the text after a one-cell character above `0xFFFF` (such as the ones written by
  `CharVariant::MathBold`) no longer loses characters. By @nyilasmark10-lab in #360 (#226)

### Documentation
- new ChartLegend chapter, with a screenshot, by @tncraft2011-webdeveloper in #362.
- TreeView chapter documents the `Compact` flag, `set_compact_mode(...)`, and the compact example.
- NumericSelector chapter has a new "Mouse association" section, by @MeHalogen in #357.
- Password chapter documents pasting, by @jh-cmd-project in #358.
- README lists the `chartlegend` and `treeview_compact` examples.
- README Quick Start explains how to create a project from a template. The main window snippet and the
  order of the Quick Start steps are corrected.
- Broken links in the ImageViewer and Canvas chapters are fixed, and `DropDownListType` is added to the
  Object Traits section, by @itsakina in #363 (#353)
- Typo fixes in chapters 1 and 2 by @ToBeUnkn0wn in #351

## [0.5.16] - 2026-12-22

### Added
- new feature: `TCIF` that allows tcif images to be loaded into a sprite.
- update Basic controls example with new controls: HSlider, Rating and new type of buttons
- Update the Button control with 3 new types: `Border`, `RoundBorder` and `ThickBorder`
- **RichTextField**: `KeepParserColors` keeps parser colors when the field is not focused. Hover and disabled states still use the theme colors.
- new examples: `mancala`, `breakout` and `blackjack` games based on SceneApp by @MeHalogen in #348 and #349

## [0.5.15] - 2026-12-18

### Added
- **Sparkline** control: draws the most recent values of a numeric series as a compact row of
  block characters, optionally followed by the newest value. Generic over any numeric type and
  display only: it is never focused and raises no events. Supports:
  - one column per value in a single row, with three glyph sets: `Type::Block` (8 levels,
    the default), `Type::Braille` (4 levels, `⣀⣤⣶⣿`), and `Type::HeatMap` (4 shades, `░▒▓█`);
  - cheap live updates: `add_value` drops the oldest value when the capacity (1024 by default) is
    exceeded;
  - the scales of the other charts (`FitData`, `FromZero`, `FromZeroMinRange`, `Fixed`), computed
    from the visible values only. The default is `FitData`, while the other charts start with
    `FromZero`;
  - number formatting and a minimum width for the value text (`ShowValue` flag). The text is
    the newest value by default, or the mean of the visible bars (`DisplayedValue::VisibleAverage`) or
    of every stored value (`DisplayedValue::Average`);
  - a custom bar color;
  - gaps: NaN and infinite values are drawn as empty columns.
  Created with `Sparkline::new` or `sparkline!` (#342).
- **Rating** control: a one-line, focusable row of glyphs that lets the user pick a whole-number
  score from 0 to `max` (at most 10), by @mir-ashiq in #328 (closes #326). Supports:
  - four styles: `Type::Stars` (`★★★☆☆`, the default), `Type::Circles` (`●●●○○`), `Type::Hearts`
    (`♥♥♥♡♡`) and `Type::Asterix` (`***--`, plain ASCII);
  - the `ShowValue` (writes ` 3/5` after the glyphs), `Spaced` (one space between glyphs) and
    `ReadOnly` (display only: not focusable, ignores keys and mouse) flags;
  - keyboard input: the arrow keys change the score by one, `Home` / `Backspace` / `Delete` clear
    it, `End` sets the maximum, and a digit sets the score directly;
  - mouse input: click or drag to set the score, click the current score to clear it, use the wheel
    to change it by one, and hover to preview it;
  - the `on_value_changed` event (`RatingEvents`), raised only when the user changes the score.
    `set_value`, `set_max` and `clear` raise no event.
  Created with `Rating::new`, `Rating::with_type` or `rating!`.
- `sparkline!` and `rating!` proc-macros (`appcui_proc_macro` 0.3.15), together with the
  `RatingEvents` event trait wiring for windows, modal windows and the main window.
- new examples: `sparkline`, `rating`, `survey_form` (a form with radio boxes, check boxes, a slider
  and a text area, by @tlq5l in #337) and `opensave_dialogs` (the open and save file dialogs, by
  @tlq5l in #338).
- documentation: `Sparkline` and `Rating` chapters, and both controls in the stock controls list and
  in the README.

### Changed
- `appcui_proc_macro` bumped to 0.3.15.

## [0.5.14] - 2026-12-13

### Added
- **Immediate-mode widgets**: a new `appcui::immediate` module with lightweight building blocks
  for applications that paint the whole surface themselves (`SceneApp`, `FrameApp` and
  `InputApp`). They are not controls: the application keeps them as ordinary fields, places each
  one at a fixed rectangle (in scene / screen coordinates), passes input to `process(...)` and
  draws it with `paint(surface)`. Anything that involves several widgets (focus, radio groups)
  stays with the application.
  - behaviours: `Button`, `Toggle`, `Radio`, `Display` and `Edit` (single-line text input with
    focus, `with_filter(fn(char) -> bool)` and `with_max_len(n)`). Each is generic over its
    painter and dereferences to it, so painter settings (text, colours) are reachable through the
    widget;
  - `process(...)` takes a `Key`, a `(Key, char)` pair or a `MouseEvent` and returns a result:
    `clicked()`, `changed()` / `checked()`, `selected()`, `submitted()` / `focus_requested()`,
    plus `hovered()` and `should_repaint()` for every widget, so an `InputApp` can repaint only
    when something changed. `MouseEvent::Leave` (for example when a dialog opens on top) clears
    the hover and drops a press in progress;
  - the `Painter` trait (a closure `Fn(&mut Surface, Size, State)` is a painter too), `State` (the
    widget's flags and, for `Edit`, its text) and `StateAttr` (colours for the normal, hovered,
    pressed and inactive states). There is no default style: every widget is created with a
    painter;
  - ready-made painters in `immediate::painters`: `TextButtonPainter`, `FrameButtonPainter`,
    `OnOffPainter`, `CheckBoxPainter`, `RadioBoxPainter`, `TextPainter` and `TextEditPainter`.
  - a book section, Immediate widgets: what they are, painters and `StateAttr`, the five
    behaviours, the ready-made painters, writing a painter (the calculator's bit-tile
    buttons), and using them in `SceneApp`, `FrameApp` and `InputApp`.
- `Timer.Tick(n)` debug script command: delivers `n` ticks (1..=100000) to every running timer, so
  `FrameApp`, `SceneApp` and controls that use timers can be tested frame by frame. Tick values
  match a real run (they restart from 1 after `start`, keep their count across `pause` /
  `resume`), `on_start`, `on_pause` and `on_resume` are delivered, and a timer paused by another
  timer's tick gets no further ticks in the same round.
- `Timer.Assert(state, slot)` and `Timer.Assert(state, all)` debug script commands: check that the
  timer in a slot, or every timer, is `running`, `paused` or `stopped`. An empty slot counts as
  `stopped`, and `running` / `paused` with `all` fail when there is no timer. A failed check lists
  every timer (slot, state, tick and owner control), which is how to find a timer's slot.
- new examples: `scene_calculator`, a calculator scene built from immediate widgets and two custom
  painters, and `frameapp_timer`, a clock and stopwatch `FrameApp`.
- `Context::repaint()` for scenes: requests a paint before the next frame, for example when a
  mouse move (`MouseEvent::Over`) changes a widget at a low `.fps(...)`. Documented in the Scene
  App chapter and in rustdoc.
- `FrameAppRepaint` trait (in the prelude), implemented for every `FrameApp`: `self.repaint()`
  requests a paint before the next frame. A frame app does not paint from `on_key_event` or
  `on_mouse_event`, so this is how input shows up at once at a low `.fps(...)`. Documented in the
  Frame App chapter and in rustdoc.

### Changed
- In debug scripts, timers no longer run on their own threads: time only passes through
  `Timer.Tick(n)`, which makes scripts independent of the speed of the machine. Before this,
  timer events were never delivered to applications running a debug script.

## [0.5.13] - 2026-12-07

### Added
- **SceneApp**: a new application mode, `App::scene_app(shared_data)`, for games, menus, kiosks and
  visualisations. The application is a set of scenes; exactly one is visible and active at a time
  and receives all callbacks, and it paints the terminal itself. Everything lives in the new
  `appcui::scene` module (re-exported by the prelude):
  - `Scene<D, S>` trait with `on_init`, `on_enter`, `on_exit`, `on_close`, `on_update`,
    `on_key_pressed`, `on_mouse_event`, `on_resize` and a required `on_paint`;
  - `Context<D, S>`: `data()` / `data_mut()` for the shared data, `goto_scene(...)`,
    `scene_size()` and `close()`. `goto_scene` and `close` take effect after the current callback
    returns;
  - `SharedData` and `SceneType` traits, with the `#[derive(SharedData)]` and
    `#[derive(SceneType)]` proc-macros (`appcui_proc_macro`);
  - `SceneSize`: `Terminal`, `Fixed(Size)`, `Fit(Size)` (largest whole multiple of a base size) and
    `AspectRatio(w, h)`. The scene is centered, drawing is clipped to it, and mouse positions are
    scene-local;
  - builder options: `scene`, `start_scene`, `fps` (1..=120, default 30), `scene_size`,
    `clear_char`, `auto_close` (`Escape` closes the app, on by default) and the usual terminal
    options. `run()` returns `ErrorKind::InvalidParameter` / `InitializationFailure` for an
    incomplete or invalid setup (missing start scene, missing or duplicate scene, zero size);
  - closing (`ctx.close()`, `Escape`, desktop close) calls `on_exit` on the active scene, then
    `on_close` on every scene that was entered.
- new example: `tap_the_numbers`, a small three-scene game that uses `SceneSize::AspectRatio`.
- documentation: rustdoc for the `scene` module and every `SceneAppBuilder` method.

### Fixed
- Mouse wheel events are no longer dropped while a mouse button is held down on a control. The
  control that has the mouse locked (the one that received `MouseEvent::Pressed`) now receives
  `MouseEvent::Wheel` the same way it receives `Drag` and `Released`, even when the cursor is
  over another control. This makes "drag to select, then scroll to extend the selection" possible.
  Wheel events are still ignored while the AppBar or CommandBar has the mouse locked. Closes #322.

## [0.5.12] - 2026-12-04
 
### Added
- **HStackedBarChart** control: horizontal stacked bar chart where each row (a stack) is made of
  several segments, with positive values growing to the right of zero and negative values to the
  left (closes #254). Generic over any numeric type; stacks are built with `BarsStackBuilder` (or
  from plain values / arrays), the same types used by `VStackedBarChart`. Supports:
  - scale modes (`FromZero`, `FitData`, `Fixed`, `FromZeroMinRange`, `Percentage`);
  - Y axis labels (none, index, stack labels, or custom spans) and an X axis with grid and step;
  - vertical scrolling by keyboard (`Home`/`End`, `Ctrl+Up`/`Ctrl+Down`), scrollbar and mouse wheel;
  - selection of a whole stack (`Up`/`Down`, double click) or of a segment (`Left`/`Right`, click),
    and the `DimBarsOnSelection` flag;
  - hover tooltips, number and percentage formatting, and `ShowZeroLineOnXAxis`;
  - the `on_stack_selected` / `on_cell_selected` / `on_clear_selection` events
    (`HStackedBarChartEvents`).
  Created with `HStackedBarChart::new` or `hstackedbarchart!`.
- `hstackedbarchart!` proc-macro (`appcui_proc_macro` 0.3.12), together with the
  `HStackedBarChartEvents` event trait wiring for windows, modal windows and the main window.
- `Screen.Repaint()` debug script command: repaints the virtual screen without printing it.
- `BENCHMARKS` feature: collects run and screen update timings, available through
  `App::statistics()`.
- `benchmark` tool (new workspace member, not published) with scenarios for surfaces, controls and
  real terminal backends, and the predefined `normal`, `full-screen`, `complex` and `extreme`
  suites (#181).
- new examples: `hstackedbarchart` and `hstackbarchart_editor`.
- documentation: a `HStackedBarChart` chapter and gallery entry, a Benchmarks chapter, a Benchmarks
  section in the README, and more rustdoc for `MainWindow` and the proc-macros.
- **Settings block** for debug scripts: an optional `{ ... }` block at the very start of a script
  that is read once, before any command runs. Entries are `key = value`, separated by commas or new
  lines (a trailing comma is allowed), and comment lines (`//`, `#`, `;`) are accepted inside it:
  - `screen.visible` (`true` | `false`, default `true`): when `false`, `Screen.Paint` does nothing;
  - `screen.output` (`ansi` | `text`, default `ansi`): `text` prints the screen and the `[Error]`
    lines without any escape sequences (useful when the output goes to a file);
  - `assert.policy` (`panic` | `print` | `ignore`, default `panic`): what happens when a
    `Screen.Assert`, `Cursor.Assert` or `Clipboard.Assert` fails. `ignore` skips all assertion
    work (no hash is computed).
  In scripts built with `format!`, the braces of the block must be escaped as `{{` and `}}`.
- documentation: a "Settings" section in the debug scenarios chapter.
### Changed
- **Breaking:** the debug backend script language (`App::new().debug_script(...)`) was redesigned
  so that every command is `Class.Verb(args)`. The old names are **no longer accepted**:
  | Old command | New command |
  | --- | --- |
  | `Mouse.Hold` | `Mouse.Press` |
  | `Mouse.Wheel` | `Mouse.Scroll` |
  | `Key.Pressed` | `Keyboard.Press` |
  | `Key.TypeText` | `Keyboard.TypeText` |
  | `Key.Modifier` | `Keyboard.SetModifiers` |
  | `Paint` | `Screen.Paint` |
  | `CheckHash` | `Screen.Assert` |
  | `CheckCursor(x,y)` / `CheckCursor(hidden)` | `Cursor.Assert(x,y)` / `Cursor.Assert(hidden)` (`false` is no longer accepted, use `hidden`) |
  | `CheckClipboardText` | `Clipboard.Assert` |
  | `Resize` | `Terminal.Resize` |
  `Mouse.Click`, `Mouse.DoubleClick`, `Mouse.Move`, `Mouse.Drag`, `Mouse.Release`,
  `Clipboard.SetText` and `Clipboard.Clear` keep their names.
- **Breaking:** the script-wide commands `Paint.Enable(...)` and `Error.Disable(...)`
  were removed. They are replaced by a settings block (see **Added**):
  | Old command | New setting |
  | --- | --- |
  | `Paint.Enable(false)` | `screen.visible = false` |
  | `Paint.Enable(true)` | `screen.visible = true` (the default) |
  | `Error.Disable(true)` | `assert.policy = print` (the boolean sense is inverted: migrate by hand) |
  | `Error.Disable(false)` | `assert.policy = panic` (the default) |
- Command parameters that are words (mouse buttons, scroll directions and booleans) are now case
  insensitive.
- The event recorder (`record_events`) writes scripts with the new command names.
- The CrossTerm backend reuses its screen buffer on resize instead of allocating a new one.
- `appcui_proc_macro` bumped to 0.3.12.
### Fixed
- Typos in several debug script error messages.
- documentation: typos and wording in several event loop chapters (by @klaudiakosior in #318).

## [0.5.11] - 2026-11-26
 
### Added
- **Terminal restore on panic**: a panic hook restores the terminal (screen, cursor, mouse reporting,
  palette) before the panic message is printed. On a normal exit the same restore path runs.
  Each backend provides its own restorer: Windows Console, Windows VT, Termios, NCurses and
  CrossTerm. New example: `panic` (closes #300).
- **Palettes** for the 16 named colors (closes #306):
  - `Palette` (`Terminal`, `BuiltIn`, `Custom`) and `ColorPalette` (`built_in()`, `from_pairs(...)`)
    in `appcui::backend`;
  - the `palette(...)` and `palette_as_rgb(...)` application builder methods;
  - supported by Windows Console, Windows VT, Termios and CrossTerm (NCurses and the Web Terminal
    ignore the palette). Termios and CrossTerm reset the palette with OSC 104 on exit;
  - new examples: `palette` and `palette_gray`.
- **MainWindow**: a borderless window with no title and no close button that fills the desktop and
  is used with `App::main_window(...)`. Adds the `MainWindowControl` marker trait, the
  `#[MainWindow]` proc-macro attribute and the event-trait wiring for all controls (#313).
- `window::Type::Borderless`: a title bar without a surrounding frame and without inner margins.
  The title is left-aligned and the toolbar items (tag, hotkey, buttons) are placed on the right
  (closes #311, #312).
- `window::Flags::NoTitle`: hides the title text while keeping the frame, close button, tag and
  hotkey. `window!` accepts `Borderless` and `NoTitle`.
- `Themes::HighContrast`, a high-contrast predefined theme (black surfaces, white text, yellow and
  aqua accents) by @emreocell in #303 (#309).
- documentation: a `MainWindow` chapter, palette sections in the application and backend chapters,
  a refreshed event-loop `Window` chapter and a `HighContrast` entry in the predefined themes.
### Changed
- **Breaking:** `App::single_window` is renamed `App::main_window`, and `SingleWindowAppBuilder`
  is renamed `MainWindowAppBuilder`. The window must implement `MainWindowControl`
  (use `MainWindow` or `#[MainWindow]`).
- **Breaking:** `color_schema(bool)` is removed from the application builders; use `palette(...)`
  and `palette_as_rgb(...)`. `palette_as_rgb(true)` with `Palette::Terminal` makes `run()` return
  `ErrorKind::InvalidParameter`.
- Window tab, hotkey and title colors are now computed per window type (including `Borderless`).
- Internal: Windows console code split into `console` and `console_restorer`;
  `Backend::on_close` replaced by `take_restorer`.
- `appcui_proc_macro` bumped to 0.3.11.
### Fixed
- The Windows console palette is restored on exit (only the palette, not the whole console state).
- Several Termios and CrossTerm fixes found while adding palette support.
- Various compiler and Clippy warnings.

## [0.5.10] - 2026-11-20

### Added
- **VStackedBarChart** control: vertical stacked bar chart where each column (a stack) is made of
  several bars (segments) stacked on top of each other, with positive values growing upward and
  negative values downward from a zero line. Generic over any numeric type. Stacks are built with
  `BarsStackBuilder` (or from plain values / arrays) and each bar has a value, an optional label,
  an optional color and its own draw mode (`Fill`, `Rectangle`, `FilledRectangle`).
  Supports:
  - scale modes (`FromZero`, `FitData`, `Fixed`, `FromZeroMinRange`, `Percentage`);
  - X axis labels (none, stack labels, index, or custom spans) and a Y axis with grid and step;
  - horizontal scrolling by keyboard (`Left`/`Right`, `Home`/`End`, `Ctrl+Left`/`Ctrl+Right`),
    scrollbars and the mouse wheel, with the same behavior as `VBarChart`;
  - selection of a bar or of a whole stack by keyboard, mouse click (bar) and double click (stack),
    kept visible without focus, with a `theme.chart.selection_border` frame and the
    `DimBarsOnSelection` flag;
  - hover tooltips, number formatting and `ShowZeroLineOnYAxis`;
  - the `on_stack_selected` / `on_cell_selected` / `on_clear_selection` events
    (`VStackedBarChartEvents`).
  Created with `VStackedBarChart::new` or `vstackedbarchart!`.
- `vstackedbarchart!` proc-macro (`appcui-proc-macro` 0.3.10), together with the
  `VStackedBarChartEvents` event trait wiring for `#[Window(events = ...)]` and modal windows.
- Public types `BarsStack`, `BarsStackBuilder`, `StackBar`, `StackBarBuilder`, `StackBarDrawMode`
  and `StackBarScale`.
- **Sprite**: a rectangular block of `Character`s with no origin or clip area, to be drawn onto a
  surface. Methods: `Sprite::new`, `size`, `get`, `set`, `clear`, `resize` and `edit` (draw into a
  sprite using the regular `Surface` API). New method `Surface::draw_sprite(x, y, &sprite)`
  (respects the surface origin and clip area).
- new examples: `vstackedbarchart`, `vstackbarchart_editor`, `progressbar` (by
  @vishwakmandaram in #304, closes #263), 
- new example: `file_navigator` (by @emreocell in #302)
- documentation: chapters for `VStackedBarChart`, `Sprite` and for the proc-macros
  (including how to debug macro output), a refreshed `Window` guide with real screenshots
  (by @harshit3355 in #296), and a new gallery entry.

### Fixed
- The error message for `#[Window(events = WrongTrait)]` now refers to the `events` attribute
  instead of `overwrite` (by @peso in #297).

### Changed
- Internal clean-ups: Clippy fixes in the examples (`connect_four`, `game_2048`, `pacman`) and
  in `UsageChart` (the percentage computation no longer risks a division by zero), and the shared
  stacked-bar code moved into `ui/components`.

## [0.5.9] - 2026-11-14

- Termios is the default backend on Linux and on macOS. NCurses is optional (`NCURSES` feature) on Unix. CrossTerm stays optional (`CROSSTERM` feature) and is not a default feature.
- `NCURSES` feature by @peso in #291

## [0.5.8] - 2026-11-13

### Added
- **HeatMap** control: a grid of cells with values, labels, and colors. Supports scale modes,
  axes, per-cell appearance where you can edit the way each cell is drawn. Created with
  `HeatMap::new` or `heatmap!`.
- `examples/heatmap` and `examples/heatmap_editor`.
- new example: `booking_form` by @shu-chen-dot-ca in #288
- Color::to_rgb() / as_rgb() / from_rgb() apis


## [0.5.7] - 2026-10-31

### Added
- **UsageChart** control: one horizontal bar divided into segments that share a total.
  Each segment has a `u64` value, a label, a fill (`Solid`, shades, `Braille`, `Checkerboard`,
  grids, `CrossHatch`, `Dashed`, diagonals, `Notched`, or a custom character) and an optional
  color. The width of a segment is its share of `TotalUsage` (`Auto`, or a fixed total that
  leaves the rest of the bar empty). Segments stay in the order they were added, or are sorted
  by value or by label. Hover tooltips show the label, the value, the percentage, or a
  combination, with a configurable number format. Also supports `Margins`,
  `DimSegmentsOnSelection`, selection by mouse or keyboard that stays visible without focus,
  and the `on_usage_segment_selected` / `on_clear_selection` events. Created with
  `UsageChart::new` or `usagechart!`.
- `examples/usagechart` and `examples/usagechart_editor`.

## [0.5.6] - 2026-10-24

### Added
- **LineChart** control: plots one or more numeric series (any integer or floating-point type)
  over a shared X axis. Each series has its own label, color and line mode (`Braille`, a direct
  box-drawing line, or an orthogonal line with a routing direction), and every point can override
  its color and marker (small, or a 5x3 framed marker that lines attach to). Supports scale modes,
  chart-level names for the X positions (with an index, names or span X axis), per-point notes in
  tooltips, Y axis with grid, value formatting, horizontal scrolling, per-point selection by mouse
  or keyboard, `GroupHover`, `DimPointsOnSelection`, `ShowZeroLineOnYAxis`, and the
  `on_point_selected` / `on_clear_selection` events. Created with `LineChart::new` or `linechart!`.
- `BarDrawMode::FramedPoint`: a 5x3 marker (empty frames, frames with a bullet, braille circles,
  filled, or a custom character), available in `VBarChart`, `HBarChart` and `LineChart`.
- `chart.hover` theme color, used by `LineChart` with `GroupHover`.
- `examples/linechart` and `examples/linechart_editor`.

### Fixed
- `Point` without a marker kind in `vbarchart!` / `hbarchart!` (for example `dm: Point`) now uses
  `Bullet`; before, it generated code that did not compile.

## [0.5.5] - 2026-10-21

### Added
- **PieChart** control (#255): shows a series of values as parts of a whole. Supports circle,
  ellipse, square, rectangle and triangle shapes (each with an optional rounded version for the
  last three), a hole in the middle (donut) sized as a percentage or in characters, and several
  renderers (half blocks, Braille, solid, shades, grids, diagonals or a custom character). Labels
  can be drawn inside the slices or around the chart, and show the label, value, percentage, or
  label with value or percentage. Also supports a configurable start angle and direction,
  selection by mouse or keyboard, hover tooltips, `DimSlicesOnSelection`, and the `on_slice_selected`
  / `on_clear_selection` events. Created with `PieChart::new` or `piechart!`.
- **PaletteTile**: an image of palette indexes (`u8` storage, switching to `u16` automatically
  when more colors are needed) that can be drawn with small blocks, large blocks, Braille or a
  custom character, using `Surface::draw_palette_tile`.
- `examples/piechart` and `examples/piechart_editor`.
- NumericSelector example by @AnushreeKasturi in #272
- Conway's Game of Life example by @AnushreeKasturi in #276
- Charvariant by @gdt050579 in #280

### New Contributors
- @AnushreeKasturi made their first contribution in #272

## [0.5.4] - 2026-10-10

### Added
- **HBarChart** control: one horizontal bar per value of a numeric series (any integer or
  floating-point type). Supports scale modes (`FromZero`, `FromZeroMinRange`, `FitData`, `Fixed`),
  labels beside the bars (index, per-bar label or spans), per-bar height, spacing, color and draw
  mode, X axis with grid, value formatting, selection and hover events, vertical scrolling,
  `DimBarsOnSelection` and `ShowZeroLineOnXAxis`. Created with `HBarChart::new` or `hbarchart!`.
- `examples/hbarchart` and `examples/hbarchart_editor`.

### Changed
- `Bar`, `BarBuilder`, `BarScale`, `BarDrawMode` and `BarSpan` are shared by `HBarChart` and `VBarChart`.

## [0.5.3] - 2026-10-04

### Added
- **VBarChart** control: one vertical bar per value of a numeric series. Supports the same scale
  modes, X-axis labels (index, per-bar label or spans), per-bar thickness, spacing, color and draw
  mode, Y axis with grid, value formatting (decimal, hex, octal, binary), selection and hover events,
  horizontal scrolling, `DimBarsOnSelection` and `ShowZeroLineOnYAxis`. Created with
  `VBarChart::new` or `vbarchart!`.

## [0.5.2] - 2026-09-27

### Added
- **MarkdownComposer** control: editable markdown formatted as you type (bold, italic, inline and
  fenced code, bullets, quotes, links, e-mail addresses), with markers hidden unless `ShowMarkers`
  is set. Copying a selection produces valid markdown, and deleting keeps it valid.
- Suggestion lists opened by a trigger character, a built-in list of over 850 emoji, and optional
  replacement of emoticons and `:emoji_names:` (`Emoticons` flag).
- `ReadOnly` flag, `on_validate` (Ctrl+Enter) and `on_text_changed` events, and the
  `markdown_composer!` macro.

## [0.5.1] - 2026-09-07

### Added
- Polyline drawing support (#248).
- Wide-character discovery (#250).

### Changed
- Documentation for every public method, trait, enum and struct.

## [0.5.0] - 2026-09-04

### Added
- **FrameApp** mode: the whole screen as a canvas, redrawn at a fixed rate. Intended for games,
  animations and simulations.
- **InputApp** mode: the whole screen as a canvas, redrawn only in response to keyboard and mouse
  input. Intended for viewers, turn-based games and custom-drawn tools.
- New examples for both modes, including a clock and a memory card game.

## [0.4.18] - 2026-08-29

### Added
- RGB colors in proc-macros (#244).

### Fixed
- Menu navigation overflowing a fixed 128-entry array (#243).
- ListView selected-item count underflowing for pre-checked items (#234).
- Bug #222 (#233) and other fixes (#235–#242).

## [0.4.17] - 2026-08-06

### Added
- **HSlider** control: a horizontal slider with five styles (Standard, ProgressBar, Inline, Ruler,
  Blocks), the `ShowValue`, `Ticks` and `ValueAsMarker` flags, keyboard and mouse input, a tooltip
  while dragging, the `on_value_changed` event, theming (`HSliderTheme`) and the `hslider!` macro.

### Changed
- The `Number` trait moved to `ui::common`.

## [0.4.16] - 2026-08-02

### Added
- `MergeBorder` flag for ListView and TreeView.

### Changed
- Checked and fixed for Rust 1.97.1, Clippy 0.1.97 and Cargo 1.97.1.

## [0.4.15] - 2026-07-26

### Added
- **HyperLink** control: hover underline, tooltip, activation by click or Enter, the
  `HyperLinkEvents::on_open` event, the `hyperlink!` macro, theme support, documentation and tests.

## [0.4.14] - 2026-07-24

### Added
- Automatic junctions between box-drawing characters.

## [0.4.13] - 2026-07-09

### Added
- **BufferView** (hex viewer and editor) control: Hex, Dec, Oct, Float, Bin and character views;
  byte, word, dword and qword grouping; endianness; selection; labels and annotations for buffer
  regions; editing in several formats; search; code pages; fixed or automatic column count.

## [0.4.12] - 2026-06-06

### Added
- Ctrl+A (select all) in TextArea.

### Fixed
- Several TextArea bugs.

## [0.4.11] - 2026-05-06

### Added
- Undo and redo in TextField.

## [0.4.10] - 2026-05-05

### Added
- Full GraphView editing: API to add and remove nodes and edges, Ctrl+click on the surface to add a
  node, right-click and drag between nodes to add an edge, and multi-selection with Ctrl+click.

## [0.4.9] - 2026-05-02

### Added
- Editable GraphView: add and remove nodes and edges, and change their value, color and layout.

## [0.4.8] - 2026-04-23

### Added
- **RichTextField** control: a TextField with per-character styling and full undo/redo history (#199).

## [0.4.7] - 2026-03-08

### Fixed
- TAB characters are now parsed correctly in TextArea.

## [0.4.6] - 2025-12-15

### Added
- Auto-scaling fonts for the web terminal, contributed by @cristinel24 (#196).

### Changed
- Crossterm is now the default backend on Linux, contributed by @selairi (#195).

### Fixed
- Crossterm painting errors caused by wide characters, contributed by @selairi (#193).
- `get_os_roots` on the web terminal (#196).

## [0.4.5] - 2025-10-25

### Added
- The terminal is restored or cleared when the application exits (#192).

### Fixed
- Several Termios backend bugs.

## [0.4.4] - 2025-10-17

### Added
- 3D styles for Button and Panel (#187, #188).
- RadioBox types (#186).

### Changed
- ThreeStateBox methods aligned with Button, CheckBox and RadioBox (#189).

## [0.4.3] - 2025-10-11

### Added
- Window styles (#184).

### Fixed
- Crossterm performance and modifier-key handling, contributed by @selairi (#185).

## [0.4.2] - 2025-10-04

### Added
- Game examples: PacMan, Tetris, 2048, Chess and Connect Four.
- Additional `BitTile` methods.

### Fixed
- Bug #180.

### Changed
- Documentation improvements.

## [0.4.1] - 2025-09-27

### Added
- **TimePicker** control.
- `BitTile` and `Glyph` graphics types for image manipulation.
- Gallery improvements.

### Fixed
- Mouse-reporting escape sequences, contributed by @Julien-cpsn (#174).

## [0.4.0] - 2025-09-21

### Added
- **AppBar**, replacing the previous `MenuBar`. It holds `MenuButton`, `Separator`, `Label`,
  `SwitchButton`, `Button` and `ToggleButton` items, each of which can be enabled or disabled, have a
  tooltip, and sit on the left or right side of the bar. Suggested by @Julien-cpsn (#175).

### Changed
- `MenuBar` replaced by `AppBar` (see above).

The 0.4.0 release also collects the work done since the project started (pull requests #7–#175):
most stock controls, the Windows, NCurses, Termios, Crossterm and web backends, true-color support,
background tasks, dialogs, themes, the layout builder and the gallery. The
[0.4.0 release notes](https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.0) list every pull
request and its author.

[0.5.19]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.19
[0.5.18]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.18
[0.5.17]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.17
[0.5.16]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.16
[0.5.15]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.15
[0.5.14]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.14
[0.5.13]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.13
[0.5.12]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.12
[0.5.11]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.11
[0.5.10]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.10
[0.5.9]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.9
[0.5.8]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.8
[0.5.7]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.7
[0.5.6]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.6
[0.5.5]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.5
[0.5.4]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.4
[0.5.3]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.3
[0.5.2]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.2
[0.5.1]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.1
[0.5.0]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.5.0
[0.4.18]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.18
[0.4.17]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.17
[0.4.16]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.16
[0.4.15]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.15
[0.4.14]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.14
[0.4.13]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.13
[0.4.12]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.12
[0.4.11]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.11
[0.4.10]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.10
[0.4.9]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.9
[0.4.8]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.8
[0.4.7]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.7
[0.4.6]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.6
[0.4.5]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.5
[0.4.4]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.4
[0.4.3]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.3
[0.4.2]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.2
[0.4.1]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.1
[0.4.0]: https://github.com/gdt050579/AppCUI-rs/releases/tag/v0.4.0
