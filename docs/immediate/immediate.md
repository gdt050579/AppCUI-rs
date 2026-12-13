# Immediate widgets

An immediate widget is a value your application stores, places, and draws. You keep it as a field, give it a rectangle, pass each input event to `process`, and call `paint` from the frame that draws the terminal.

Use them in a [Scene app](../chapter-2/scene_app.md), a [Frame app](../chapter-2/frame_app.md), or an [Input app](../chapter-2/input_app.md). Those modes have no window and no control tree. The widgets in `appcui::immediate` are the buttons, checks, radios, labels, and single-line fields for that kind of screen.

`use appcui::prelude::*;` does **not** import this module. The prelude's `Button` is the [window control](../chapter-3/stock-controls/button.md). Import the widget by its path:

```rs
use appcui::immediate::painters::TextButtonPainter;
use appcui::immediate::{Button, StateAttr};
use appcui::prelude::*;
```

The explicit `Button` import is the immediate widget. `Rect`, `Surface`, `Key`, `MouseEvent`, and `charattr!` still come from the prelude.

## What you do with one

1. Create it with a `Rect` and a [painter](painters.md).
2. On each key or mouse event, call `process` and read the result.
3. In `on_paint`, call `paint(surface)`.

The widget does not register itself anywhere. A screen with five buttons is five fields, and `on_paint` calls `paint` on each of them. `examples/scene_calculator` is a full scene built this way.

## Not controls

|                    | Immediate widget                                                        | [Control](../chapter-3/controls.md)    |
| ------------------ | ----------------------------------------------------------------------- | -------------------------------------- |
| Where it lives     | A field of the scene, frame, or input app                               | A child of a window                    |
| Where it is placed | A `Rect` in the same coordinates as the mouse events you forward        | A layout inside its parent             |
| Who paints it      | You, from `on_paint`, via `widget.paint(surface)`                       | The framework, during the control pass |
| Who receives input | You forward the event to `widget.process(...)`                          | The framework delivers it              |
| Focus              | You set it. Only [`Edit`](behaviours.md#edit-behaviour) has a focused flag | The window moves focus                 |
| Several radios     | You clear the others when one reports `selected`                        | A `RadioBox` group does that itself    |
| Colors             | The [painter](painters.md) you passed to `new`                          | The current theme                      |
| In code            | `appcui::immediate::Button`                                             | `Button` from the prelude              |

Nothing in this module emits a control event, joins a desktop, or reads a theme.

## Rules

* The rectangle and the mouse positions use one coordinate space. In a scene that is smaller than the terminal, that space is the scene. See [Scene size](../chapter-2/scene_app.md#enum-scenesize).
* `paint` does nothing while the widget is hidden. Otherwise it clips the surface to the rectangle, moves the origin to the rectangle's top-left, and calls the painter. The painter draws in local coordinates, with `(0, 0)` at that corner. Afterwards origin and clip are reset to the surface's base values (the scene, or the whole screen), not to an origin or clip you set before. Draw anything of your own that uses `set_origin` or a clip before or after the widgets, or set it again.
* A widget dereferences to its painter, so `button.set_text("Save")` updates the caption. The widget stores the behavior (clicked, checked, focused, the edit text). The painter stores the caption and the colors.
* Every widget is created with a painter. There is no built-in palette.
* A hidden or disabled widget ignores `process`. Hiding or disabling clears hover and press. Checked, selected, focused, and text values stay as they are. A disabled widget is drawn with the inactive color of its [`StateAttr`](painters.md#struct-stateattr).
* A click is a press inside the rectangle followed by a release inside it. `DoubleClick` arms the widget the same way a press does. Releasing outside is not a click. `MouseEvent::Leave` clears hover and cancels a press.
* `process` accepts a `Key`, a `(Key, char)` pair, or a `MouseEvent`. Pass `*ev` from a mouse callback. Pass `(key, ch)` from a key callback when an edit should receive letters: the character on a bare `Key` is `'\0'`.
* You keep focus and radio groups. An edit reports `focus_requested` and leaves its focused flag unchanged. A radio reports `selected` for the one that was clicked and leaves the others unchanged.
* `should_repaint` on the result is `true` when that call changed something the next paint should show (hover, press, a toggle, a new character). How that becomes a real paint depends on the app mode. See [Using them in an app](apps.md).

## The module

| Item                                           | Role                                                                 | Chapter                                  |
| ---------------------------------------------- | -------------------------------------------------------------------- | ---------------------------------------- |
| `Painter`, `State`, `StateAttr`                | How a widget is drawn, and the colors for each state                 | [Painters and StateAttr](painters.md)    |
| `Button`, `Toggle`, `Radio`, `Edit`, `Display` | What the widget does with input                                      | [Behaviours](behaviours.md)              |
| `immediate::painters`                          | Captions, frames, switches, check boxes, radios, labels, text fields | [Ready-made painters](stock_painters.md) |
| Your own `Painter`                             | A glyph, a digit face, or any other drawing                          | [Writing a painter](custom_painter.md)   |
| `Scene` / `FrameApp` / `InputApp`              | Where `process` and `paint` are called                               | [Using them in an app](apps.md)          |
| `.debug_script(...)`                           | Click, type, and check the screen from a unit test                   | [Testing](testing.md)                    |
