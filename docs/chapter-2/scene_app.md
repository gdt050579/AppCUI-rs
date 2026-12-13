# Scene App Mode

A scene app is an AppCUI application made of several full-screen scenes that share one data value and paint on a timer. There are no windows, menus, or stock controls. Pass the shared data to `App::scene_app(...)`. The result is a [`SceneAppBuilder`](application.md#builder) that you configure and then start with `.run()`.

The types that describe a scene live in `appcui::scene`. `use appcui::prelude::*;` re-exports that module, the builder, and the `SceneType` and `SharedData` derives.

```rs
use appcui::prelude::*;

#[derive(SharedData)]
struct Data;

#[derive(SceneType, Copy, Clone)]
enum Screens {
    Main,
}

struct Main;
impl Scene<Data, Screens> for Main {
    fn on_paint(&self, _ctx: &Context<Data, Screens>, surface: &mut Surface) {
        surface.write_string(0, 0, "Hello World !", charattr!("white"), false);
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(Data)
        .scene(Screens::Main, Main)
        .start_scene(Screens::Main)
        .run()
}
```

Only `on_paint` is required on [`Scene`](#trait-scene). Register every variant of the scene enum before `.run()`, and name the first scene with `.start_scene(...)`. The loop is: enter the start scene, then at the configured frame rate `on_update(ticks)` followed by `on_paint`. Keyboard and mouse events are delivered between ticks. Pressing `Escape` closes the application by default.

Use this mode when a game or tool has more than one screen (a title, a level, a result) and those screens share a score, a configuration, or any other value. A single screen that only paints can stay a [FrameApp](frame_app.md).

## Module `appcui::scene`

| Item                              | Kind   | Role                                                     |
| --------------------------------- | ------ | -------------------------------------------------------- |
| [`SharedData`](#trait-shareddata) | trait  | Marker for the value passed to `App::scene_app`.         |
| [`SceneType`](#trait-scenetype)   | trait  | Identity of each scene. One value per screen.            |
| [`Scene`](#trait-scene)           | trait  | Callbacks for one screen.                                |
| [`SceneSize`](#enum-scenesize)    | enum   | How large the scene rectangle is inside the terminal.    |
| [`Context`](#struct-context)      | struct | Shared data, the current size, scene changes, and close. |

`SceneAppBuilder` itself is `appcui::system::SceneAppBuilder`, returned by `App::scene_app`.

## Trait `SharedData`

`SharedData` has no methods. It marks the struct that every scene can read and write. Derive it, or write `impl SharedData for MyData {}`. The derive accepts a struct.

```rs
#[derive(SharedData)]
struct Score {
    points: u32,
    best: u32,
}
```

That value is moved into the application by `App::scene_app(score)`. Scenes reach it with `ctx.data()` and `ctx.data_mut()`. It is one value for the whole process, not a copy per scene.

## Trait `SceneType`

`SceneType` names the scenes. Derive it on a unit enum together with `Copy` and `Clone`. The derive does not add `Copy` or `Clone`; the trait requires both, so they belong on the same `derive`.

```rs
#[derive(SceneType, Copy, Clone)]
enum Screens {
    Title,
    Play,
    Result,
}
```

Variants have no fields. Indices follow declaration order.

| Item                     | Value for the enum above |
| ------------------------ | ------------------------ |
| `Screens::COUNT`         | `3`                      |
| `Screens::Title.index()` | `0`                      |
| `Screens::Play.index()`  | `1`                      |
| `Screens::Result.name()` | `"Result"`               |
| `Screens::from_index(1)` | `Some(Screens::Play)`    |
| `Screens::from_index(3)` | `None`                   |

| Method                              | Role                                                 |
| ----------------------------------- | ---------------------------------------------------- |
| `COUNT`                             | Number of variants.                                  |
| `index(&self) -> usize`             | Position of this variant in `0..COUNT`.              |
| `name(&self) -> &'static str`       | Variant name, used in errors from `.run()`.          |
| `from_index(index) -> Option<Self>` | Variant at that index, or `None` outside `0..COUNT`. |

`.scene(...)` must be called once for each variant. `.run()` checks that every index from `0..COUNT` has a scene.

## Enum `SceneSize`

`.scene_size(...)` selects the scene rectangle. The default is `SceneSize::Terminal`. [`Context::scene_size`](#struct-context) reports the resulting size in character cells.

| Variant                                 | Scene rectangle                                                                                                                                                                                                                                                                                                                                           |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `SceneSize::Terminal`                   | The whole terminal. Paint coordinates and mouse positions match the terminal. A resize changes the scene size.                                                                                                                                                                                                                                            |
| `SceneSize::Fixed(size)`                | Exactly `size`, centered in the terminal. A terminal resize does not change it. `width` and `height` must be greater than 0.                                                                                                                                                                                                                              |
| `SceneSize::Fit(size)`                  | The largest integer multiple of `size` that fits in the terminal, centered. The scale is `min(terminal_width / width, terminal_height / height)` (integer division) and is at least `1`. The scene size is `(width * scale, height * scale)`. When the terminal is smaller than `size`, the scale stays `1`. `width` and `height` must be greater than 0. |
| `SceneSize::AspectRatio(width, height)` | The largest rectangle with the ratio `width:height` that fits in the terminal, centered. `width` and `height` are the ratio, not a character count. Both must be greater than 0. The fitted size is that ratio scaled by `min(terminal_width / width, terminal_height / height)`, rounded to whole cells, and at least 1×1.                               |

`Fixed`, `Fit`, and `AspectRatio` center the rectangle. The surface origin and clip become that rectangle, so `(0, 0)` in `on_paint` is the top-left of the scene. Mouse positions in `Over`, `Pressed`, `Released`, `DoubleClick`, and `Drag` use the same origin. `Enter`, `Leave`, and `Wheel` carry no position.

A width or height of `0` makes `.run()` return `ErrorKind::InvalidParameter`.

## Struct `Context`

Every `Scene` callback receives `Context<D, S>`. `D` is the shared data. `S` is the scene enum. `on_paint` receives `&Context`, so change data from the other callbacks.

| Method                            | Effect                                                     |
| --------------------------------- | ---------------------------------------------------------- |
| `data(&self) -> &D`               | Borrows the shared data.                                   |
| `data_mut(&mut self) -> &mut D`   | Mutably borrows the shared data.                           |
| `scene_size(&self) -> Size`       | Current scene rectangle, in character cells.               |
| `goto_scene(&mut self, scene: S)` | Enters `scene` after the current callback returns.         |
| `close(&mut self)`                | Closes the application after the current callback returns. |
| `repaint(&mut self)`              | Requests a paint before the next frame.                    |

`goto_scene` runs `on_exit` on the scene that is leaving, then `on_init` on the target the first time it is entered, then `on_enter` on every visit. Switching to the scene that is already current does nothing.

`goto_scene` during `on_init`, `on_enter`, `on_exit`, or `on_close` is rejected. A debug build panics. A release build drops the request. Call it from `on_update`, `on_key_pressed`, `on_mouse_event`, or `on_resize`.

`close` runs `on_exit` on the current scene, then `on_close` on every scene that has been entered, in index order.

`repaint` requests a paint on the next loop turn, before the frame timer. A key, and any mouse event other than `MouseEvent::Over`, already requests that paint. `Over` waits for the next frame. Call `repaint` from `on_mouse_event` when a mouse move should update the screen sooner, for example to show a tooltip. With a low frame rate such as `.fps(1)`, the wait until the next frame is long enough to notice. At the default of 30 frames per second the next frame arrives soon enough.

## Trait `Scene`

```rs
pub trait Scene<D: SharedData, S: SceneType> {
    fn on_init(&mut self, ctx: &mut Context<D, S>) {}
    fn on_enter(&mut self, ctx: &mut Context<D, S>) {}
    fn on_exit(&mut self, ctx: &mut Context<D, S>) {}
    fn on_close(&mut self, ctx: &mut Context<D, S>) {}
    fn on_update(&mut self, ctx: &mut Context<D, S>, ticks: u64) {}
    fn on_key_pressed(&mut self, ctx: &mut Context<D, S>, key: Key, ch: char) {}
    fn on_mouse_event(&mut self, ctx: &mut Context<D, S>, ev: &MouseEvent) {}
    fn on_resize(&mut self, ctx: &mut Context<D, S>, size: Size) {}
    fn on_paint(&self, ctx: &Context<D, S>, surface: &mut Surface);
}
```

| Method           | Called when                                                                                                                                                           |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `on_init`        | The first time this scene becomes current, before `on_enter`. Later visits skip it.                                                                                   |
| `on_enter`       | Every time this scene becomes current, including the first visit (after `on_init`).                                                                                   |
| `on_exit`        | When this scene stops being current, and again when the application closes.                                                                                           |
| `on_close`       | When the application closes, if this scene was entered at least once. Scenes are closed in index order, after the current scene's `on_exit`.                          |
| `on_update`      | Once per frame, before `on_paint`. `ticks` is the number of timer ticks since the application started.                                                                |
| `on_key_pressed` | When a key is pressed. If `.auto_close(true)` (the default), `Escape` closes the application before this method is called. See [Keyboard](keyboard.md).               |
| `on_mouse_event` | When a mouse event occurs (move, press, release, drag, or wheel). See [Mouse](mouse.md). Positions are scene-local when the size is `Fixed`, `Fit`, or `AspectRatio`. |
| `on_resize`      | When `scene_size()` changes. A terminal resize updates `Terminal`, `Fit`, and `AspectRatio`. `Fixed` keeps its size, so a terminal resize does not call this method.  |
| `on_paint`       | After `on_update`, and after the optional fill from `.clear_char(...)`. This method is `&self`.                                                                       |

## Additional constructor methods

Besides the methods described in [Builder](application.md#builder), a scene app builder has:

| Method                   | Default               | Role                                                                                                                          |
| ------------------------ | --------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `.fps(count)`            | `30`                  | Frame rate, clamped to `1..=120`. The timer interval is `1000 / fps` milliseconds.                                            |
| `.auto_close(enabled)`   | `true`                | Close when `Escape` is pressed. When `false`, `Escape` is forwarded to `on_key_pressed`.                                      |
| `.clear_char(ch)`        | `None`                | Character used to fill the terminal before each paint. `None` resets clip and origin and leaves the previous frame on screen. |
| `.scene_size(size)`      | `SceneSize::Terminal` | Scene rectangle. See [SceneSize](#enum-scenesize).                                                                            |
| `.scene(variant, scene)` |                       | Registers the `Scene` implementation for one variant. Call it once per variant.                                               |
| `.start_scene(variant)`  |                       | Scene entered at startup. Required.                                                                                           |
| `.run()`                 |                       | Builds the application and starts the loop. Returns `Result<(), Error>`.                                                      |

The builder also has the shared terminal methods: `.size(...)`, `.title(...)`, `.backend(...)`, `.log_file(...)`, `.palette(...)`, `.palette_as_rgb(...)`, `.restore_screen(...)`, and `.debug_script(...)`.

This builder does not have `.window(...)`, `.desktop(...)`, `.app_bar()`, `.command_bar()`, `.theme(...)`, or `.timers_count(...)`. A scene app owns the whole surface. The frame timer is internal and is not one of the desktop timers.

`.run()` fails before the terminal opens when the setup is incomplete:

| Condition                                                                | `ErrorKind`             |
| ------------------------------------------------------------------------ | ----------------------- |
| `.start_scene(...)` was not called                                       | `InvalidParameter`      |
| The start variant has no `.scene(...)`                                   | `InvalidParameter`      |
| The same variant was passed to `.scene(...)` twice                       | `InvalidParameter`      |
| A scene index is outside `0..COUNT`                                      | `InvalidParameter`      |
| `SceneSize::Fixed`, `Fit`, or `AspectRatio` has a width or height of `0` | `InvalidParameter`      |
| A variant has no `.scene(...)`                                           | `InitializationFailure` |

A second application in the same process also returns `InitializationFailure`.

## Lifecycle

1. `.run()` checks the registrations and the scene size, creates the terminal, and stores the shared data.
2. The scene rectangle is computed from the terminal size.
3. The start scene receives `on_init`, then `on_enter`.
4. The frame timer starts, unless `close()` was requested during that enter.
5. Each tick calls `on_update`, then paints (optional clear, then `on_paint`).
6. Keys and mouse events call `on_key_pressed` or `on_mouse_event`. A key, and any mouse event other than `Over`, also requests a paint. `Over` waits for the next frame. Call [`Context::repaint`](#struct-context) from that callback when the screen should update sooner.
7. `goto_scene` requested from those callbacks runs `on_exit` on the old scene, `on_init` on the new scene if it has never been entered, then `on_enter`.
8. On close (`Escape` when auto-close is on, `Context::close()`, or the terminal closing): `on_exit` on the current scene, then `on_close` on every scene that was entered, in index order.

A scene keeps its own fields across visits. `on_init` runs once, so one-time setup belongs there. Per-visit setup belongs in `on_enter`.

## Remarks

* `on_paint` takes `&self` and `&Context`. Mutate the scene in `on_update`, `on_enter`, or the input callbacks. Mutate the shared data with `data_mut()` from those same callbacks.
* `on_key_pressed` and `on_mouse_event` do not return `EventProcessStatus`. The next timer tick paints anyway.
* Buttons, checks, and text fields are [immediate widgets](../immediate/immediate.md). `MouseEvent::Over` does not request a paint; call `ctx.repaint()` when a hover should show before the next frame. See [Using them in an app](../immediate/apps.md).
* There can be only one application per process.

## Example

Two scenes share a visit counter. `Enter` on the title scene opens the play scene. Any key there returns to the title. `Q` on the title closes the application.

```rs
use appcui::prelude::*;

#[derive(SharedData)]
struct Score {
    visits: u32,
}

#[derive(SceneType, Copy, Clone)]
enum Screens {
    Title,
    Play,
}

struct Title;
impl Scene<Score, Screens> for Title {
    fn on_paint(&self, ctx: &Context<Score, Screens>, surface: &mut Surface) {
        let text = format!("Visits: {}  (Enter to play, Q to quit)", ctx.data().visits);
        surface.write_string(1, 1, &text, charattr!("white"), false);
    }

    fn on_key_pressed(&mut self, ctx: &mut Context<Score, Screens>, key: Key, _: char) {
        if key.value() == key!("Enter") {
            ctx.goto_scene(Screens::Play);
        } else if key.value() == key!("Q") {
            ctx.close();
        }
    }
}

struct Play;
impl Scene<Score, Screens> for Play {
    fn on_enter(&mut self, ctx: &mut Context<Score, Screens>) {
        ctx.data_mut().visits += 1;
    }

    fn on_paint(&self, ctx: &Context<Score, Screens>, surface: &mut Surface) {
        let text = format!("Visit {}", ctx.data().visits);
        surface.write_string(1, 1, &text, charattr!("aqua"), false);
        surface.write_string(1, 3, "Any key returns", charattr!("gray"), false);
    }

    fn on_key_pressed(&mut self, ctx: &mut Context<Score, Screens>, _: Key, _: char) {
        ctx.goto_scene(Screens::Title);
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::scene_app(Score { visits: 0 })
        .clear_char(Some(char!("' ', white, black")))
        .scene_size(SceneSize::AspectRatio(16, 9))
        .scene(Screens::Title, Title)
        .scene(Screens::Play, Play)
        .start_scene(Screens::Title)
        .fps(30)
        .run()
}
```

`examples/tap_the_numbers` is a larger scene app: a title scene, a play scene, and a result scene, with `SceneSize::AspectRatio` and a shared best time.
