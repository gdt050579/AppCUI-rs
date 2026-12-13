# Painters and StateAttr

A painter draws one widget. The widget clips the surface to its rectangle, moves the origin to the top-left of that rectangle, calls `paint`, then restores both. Coordinates inside `paint` are local: `(0, 0)` is the widget's top-left cell, and `size` is the rectangle's size in character cells.

The trait, `State`, and `StateAttr` live in `appcui::immediate`. The ready-made painters live in [`appcui::immediate::painters`](stock_painters.md).

## Trait `Painter`

```rs
pub trait Painter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State);
}
```

`state` carries the flags, and for an [`Edit`](behaviours.md#struct-edit) the current text. A hidden widget never calls `paint`, so `state.visible()` is `true` on this path.

Any function or closure with that signature implements `Painter`. The `Painter` trait has to be in scope at the call to `new`, or the closure is not accepted. The closure is stored by value inside the widget and may capture its environment.

```rs
use appcui::immediate::{Button, Painter, State};
use appcui::prelude::*;

let button = Button::new(
    Rect::with_size(0, 0, 3, 1),
    |surface: &mut Surface, _: Size, state: State| {
        let ch = if state.pressed() { '#' } else { '.' };
        surface.write_char(0, 0, Character::with_char(ch));
    },
);
```

A painter that needs its own caption or colors is a struct. See [Writing a painter](custom_painter.md) and the [ready-made painters](stock_painters.md).

## Struct `State`

`State` is what the widget passes into `paint`. You do not construct it. Read it from the painter.

| Method      | `true` when                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `visible()` | The widget is shown. This is `true` inside `paint`.                                                                                                                              |
| `enabled()` | The widget accepts input. [`StateAttr::get`](#struct-stateattr) returns the inactive color while this is `false`.                                                                |
| `hovered()` | The pointer is inside the rectangle.                                                                                                                                             |
| `pressed()` | A press that started inside the widget is still held. This stays `true` when the pointer drags outside. Hover follows the pointer, so a drag outside is pressed and not hovered. |
| `focused()` | The application called `Edit::set_focused(true)`. Other widgets leave this clear.                                                                                                |
| `checked()` | A [`Toggle`](behaviours.md#struct-toggle) is checked, or a [`Radio`](behaviours.md#struct-radio) is selected. Both store that flag here.                                         |
| `text()`    | `Some(text)` for an edit, including `Some("")` when the field is empty. `None` for every other widget.                                                                           |

Focus and the checked flag do not choose a color. A check mark, a radio mark, or an ON/OFF switch reads `checked()` and uses a second `StateAttr` for that part. A text field reads `focused()` to decide whether to show a caret.

## Struct `StateAttr`

`StateAttr` holds four colors: normal, hovered, pressed, and inactive. `get(state)` picks one.

| Condition                                                             | Color    |
| --------------------------------------------------------------------- | -------- |
| The widget is disabled                                                | inactive |
| The pointer is inside and the button is held                          | pressed  |
| The pointer is inside and the button is up                            | hovered  |
| Anything else, including a press whose pointer has left the rectangle | normal   |

`StateAttr::new(attr)` copies one `CharAttribute` into all four. The `with_*` methods replace one of them.

```rs
let attr = StateAttr::new(charattr!("white,blue"))
    .with_hovered(charattr!("black,yellow"))
    .with_pressed(charattr!("white,red"))
    .with_inactive(charattr!("gray,black"));
```

`charattr!("white,blue")` is white text on a blue background. The same strings are used throughout the stock painters.

A label that should not react to the mouse can store a single `CharAttribute` instead. [`TextPainter`](stock_painters.md#struct-textpainter) does that and ignores `State`. To fade it when something else is disabled, call `set_attr` yourself.
