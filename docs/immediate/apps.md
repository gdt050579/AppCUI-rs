# Using them in an app

The three modes that paint the terminal themselves are [Scene](../chapter-2/scene_app.md), [Frame](../chapter-2/frame_app.md), and [Input](../chapter-2/input_app.md). The widget calls are the same in all three. What changes is how a change on screen becomes the next paint.

Keep the widgets as fields. Create them in `new` (or `on_init` for a scene) with a rectangle in the coordinate space of that mode. In the mouse callback, pass `*ev` to every widget that should see it. In the key callback, pass `(key, ch)`. In `on_paint`, call `paint` on each visible widget. `on_paint` takes `&self`, so change the widgets in the input callback, not while drawing.

`examples/scene_calculator` is a scene that does this with a power switch, a title, a numeric edit, and two rows of buttons.

## Forwarding one event

Call `process` on every widget, even when an earlier one already handled the event. A widget outside the pointer ignores the positions, and a drag that started on a button has to keep receiving `Drag` and `Released` or the press stays stuck. Read the result after each call.

```rs
fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
    let mut repaint = false;
    let power = self.power.process(*ev);
    if power.changed() {
        self.set_power(power.checked());
    }
    repaint |= power.should_repaint();

    let mut action = None;
    for (button, act) in self.keys.iter_mut() {
        let result = button.process(*ev);
        repaint |= result.should_repaint();
        if result.clicked() {
            action = Some(*act);
        }
    }
    if let Some(action) = action {
        self.act(action);
    }
    if repaint {
        ctx.repaint();
    }
}
```

`should_repaint` is per widget. Combine them when you decide whether to paint: one hovered button is enough.

A radio group is the same loop, then a second pass. When one radio returns `selected()`, call `set_selected(false)` on the others. See [Radio](behaviours.md#struct-radio).

An edit that returns `focus_requested()` gets `set_focused(true)`. Clear focus on the edit that had it. Keys go to every edit as `(key, ch)`; only the focused one inserts text. See [Edit](behaviours.md#struct-edit).

## SceneApp

Mouse positions are scene coordinates when the scene is [fixed, fitted, or an aspect ratio](../chapter-2/scene_app.md#enum-scenesize). Place the rectangles in that same space.

A key, and any mouse event other than `MouseEvent::Over`, already requests a paint. `Over` waits for the next frame. Hover is an `Over`. At the default of 30 frames per second the next frame arrives quickly. At `.fps(1)` a hover color waits a full second unless you ask:

```rs
fn on_mouse_event(&mut self, ctx: &mut Context<Data, Screens>, ev: &MouseEvent) {
    let result = self.button.process(*ev);
    if result.clicked() {
        self.clicks += 1;
        self.button.set_text(&format!("Clicked {}", self.clicks));
    }
    if result.should_repaint() {
        ctx.repaint();
    }
}

fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
    self.button.paint(surface);
}
```

`ctx.repaint()` requests a paint on the next loop turn, before the frame timer. Calling it for a press or a release is harmless: those events already schedule a paint. Calling it for `Over` is what makes the hovered color show up at once. `repaint` is described with the rest of [`Context`](../chapter-2/scene_app.md#struct-context).

`on_key_pressed` receives `key` and `ch`. A key already requests a paint. Call `ctx.repaint()` as well when the key should show before the next frame at a low frame rate, for example an edit that inserts a character while `.fps(1)`.

```rs
fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, key: Key, ch: char) {
    if self.edit.process((key, ch)).should_repaint() {
        ctx.repaint();
    }
}
```

Enter on an edit sets `submitted()` and leaves `should_repaint()` false, because the text did not change. If that submit updates another widget, call `ctx.repaint()` yourself.

## FrameApp

A frame app does not paint from `on_key_event` or `on_mouse_event`. The next timer tick paints, after `on_update`. Call `self.repaint()` when the input should show before that tick. `repaint` comes from `FrameAppRepaint`, which is implemented for every `FrameApp` and is in the prelude. See [Requesting a paint](../chapter-2/frame_app.md#requesting-a-paint).

```rs
fn on_mouse_event(&mut self, ev: &MouseEvent) {
    let result = self.button.process(*ev);
    if result.clicked() {
        self.clicks += 1;
        self.button.set_text(&format!("Clicked {}", self.clicks));
    }
    if result.should_repaint() {
        self.repaint();
    }
}

fn on_key_event(&mut self, key: Key, ch: char) {
    if self.edit.process((key, ch)).should_repaint() {
        self.repaint();
    }
}

fn on_paint(&self, surface: &mut Surface) {
    self.button.paint(surface);
    self.edit.paint(surface);
}
```

At 30 frames per second the next tick is soon. At `.fps(1)` a click or a hover waits for that tick unless `repaint` is called. There is no `Context` here: the method is `self.repaint()`.

## InputApp

An input app has no timer. The surface is painted at start, after a resize, and when a handler returns `EventProcessStatus::Processed`. Returning `Ignored` leaves the current frame on screen. See [InputApp mode](../chapter-2/input_app.md).

Return `Processed` when `should_repaint()` is true, or when the event changed something else you draw (a score, a second widget updated from a submit).

```rs
fn on_mouse_event(&mut self, ev: &MouseEvent) -> EventProcessStatus {
    let result = self.button.process(*ev);
    if result.clicked() {
        self.clicks += 1;
        self.button.set_text(&format!("Clicked {}", self.clicks));
    }
    if result.should_repaint() {
        EventProcessStatus::Processed
    } else {
        EventProcessStatus::Ignored
    }
}

fn on_key_event(&mut self, key: Key, ch: char) -> EventProcessStatus {
    let result = self.edit.process((key, ch));
    if result.submitted() {
        self.commit();
        return EventProcessStatus::Processed;
    }
    if result.should_repaint() {
        EventProcessStatus::Processed
    } else {
        EventProcessStatus::Ignored
    }
}

fn on_paint(&self, surface: &mut Surface) {
    self.button.paint(surface);
    self.edit.paint(surface);
}
```

A mouse move that does not enter or leave a widget reports `should_repaint() == false`. Return `Ignored` for that event so the app does not redraw the whole surface on every pixel of travel.
