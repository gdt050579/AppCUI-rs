# Behaviours

A behaviour is what the widget does with input. The painter only draws. The five behaviours are `Button`, `Toggle`, `Radio`, `Edit`, and `Display`. Each one is generic over its painter, starts visible and enabled, and dereferences to that painter.

Create one with `new`. Move it with `set_rect`. Show or hide it with `set_visible`. Turn input on or off with `set_enabled`. Draw it with `paint`.

## Methods on every widget

| Method                            | Effect                                                                                                                            |
| --------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `rect()` / `set_rect(r)`          | The hit area and the paint area. Changing it leaves hover and press as they are until the next mouse event.                       |
| `is_visible()` / `set_visible(v)` | A hidden widget draws nothing and ignores input. Hiding clears hover and press. Checked, selected, focused, and text values stay. |
| `is_enabled()` / `set_enabled(v)` | A disabled widget ignores input and is drawn with the inactive color. Disabling clears hover and press. The other values stay.    |
| `paint(surface)`                  | Draws the widget when it is visible. See [Painters and StateAttr](painters.md).                                                   |

`Button`, `Toggle`, `Radio`, and `Edit` also have `process`. `Display` does not: it only paints.

## Mouse handling

`process` takes a `Key`, a `(Key, char)` pair, or a `MouseEvent`. Pass the mouse event by value: `widget.process(*ev)`.

Keys, `MouseEvent::Enter`, and `MouseEvent::Wheel` leave a button, toggle, radio, or display unchanged. An edit uses keys only when it is focused; that is described [below](#edit-behaviour).

| Event                       | Effect                                                                                                                                              |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Over(point)`               | Hover is set from whether `point` is inside the rectangle.                                                                                          |
| `Pressed` and `DoubleClick` | Press and hover are set when the point is inside, and cleared when it is outside.                                                                   |
| `Drag`                      | While a press is in progress, hover follows the pointer, including outside the rectangle. A drag that did not start on this widget changes nothing. |
| `Released`                  | A click is reported when a press is in progress and the point is inside. The press is then cleared. Hover follows the release point.                |
| `Leave`                     | Hover and press are cleared. The press does not become a click.                                                                                     |

A hidden or disabled widget ignores the event. `clicked`, `hovered`, and `should_repaint` on that result are `false`.

`hovered()` on the result is the pointer state after this event. A key does not move the pointer, so it reports the hover the widget already had.

`should_repaint()` is `true` when hover, press, or the widget's own value changed. The next `paint` would look different. See [Using them in an app](apps.md) for when that becomes a frame.

## Button Behaviour

A button reports a click. It has no checked flag and no focus.

`Button::new(rect, painter)` stores the painter. `process` returns `ButtonProcessResult`:

| Method             | Meaning                                                          |
| ------------------ | ---------------------------------------------------------------- |
| `clicked()`        | This event finished a click (press inside, then release inside). |
| `hovered()`        | The pointer is inside the button after this event.               |
| `should_repaint()` | Hover or press changed.                                          |

```rs
use appcui::immediate::painters::TextButtonPainter;
use appcui::immediate::{Button, StateAttr};
use appcui::prelude::*;

let attr = StateAttr::new(charattr!("white,blue"))
    .with_hovered(charattr!("black,yellow"))
    .with_pressed(charattr!("white,red"));
let mut button = Button::new(
    Rect::with_size(1, 1, 10, 3),
    TextButtonPainter::new("Save", attr),
);

// in on_mouse_event:
let result = button.process(*ev);
if result.clicked() {
    button.set_text("Saved");
}
```

`set_text` is a method of the painter. It is called on the button because the button dereferences to the painter.

## Toggle Behaviour

A toggle flips between checked and clear on each click. `Toggle::new(rect, painter, checked)` sets the initial state. `is_checked()` reads it. `set_checked(v)` writes it without going through `process`; the next `paint` shows the new state.

`process` returns `ToggleProcessResult`:

| Method             | Meaning                                            |
| ------------------ | -------------------------------------------------- |
| `changed()`        | This event flipped the checked state.              |
| `checked()`        | The state after this event.                        |
| `hovered()`        | The pointer is inside the toggle after this event. |
| `should_repaint()` | Hover, press, or the checked state changed.        |

[`CheckBoxPainter`](stock_painters.md#checkboxpainter-painter) and [`OnOffPainter`](stock_painters.md#onoffpainter-painter) read the flag from `State::checked`. The painter does not store it.

```rs
let result = power.process(*ev);
if result.changed() {
    // result.checked() is the new state
}
```

## Radio Behaviour

A radio becomes selected when it is clicked. It does not clear its neighbours. `Radio::new(rect, painter, selected)` sets the initial state. `is_selected()` reads it. `set_selected(false)` clears it.

`process` returns `RadioProcessResult`:

| Method             | Meaning                                                                                                                     |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------- |
| `selected()`       | This event selected a radio that was clear. A click on one that is already selected leaves it selected and returns `false`. |
| `hovered()`        | The pointer is inside the radio after this event.                                                                           |
| `should_repaint()` | Hover, press, or the selected state changed.                                                                                |

When `selected()` is `true`, call `set_selected(false)` on the others. The painter reads `State::checked`, which follows `is_selected()`. [`RadioBoxPainter`](stock_painters.md#radioboxpainter-painter) draws `(•)` or `( )` from that flag.

```rs
let mut choice = None;
for (i, radio) in radios.iter_mut().enumerate() {
    if radio.process(*ev).selected() {
        choice = Some(i);
    }
}
if let Some(i) = choice {
    for (j, radio) in radios.iter_mut().enumerate() {
        radio.set_selected(j == i);
    }
}
```

## Edit Behaviour

A single-line text field. The characters live on the edit, not on the painter. `text()` and `set_text(...)` are methods of the edit. Color methods such as `set_attr` belong to the painter and are called on the edit through dereference.

`Edit::new(rect, painter, text)` stores the initial text and leaves the field unfocused. Chain the two builders before the edit is used:

| Method            | Effect                                                                                                                                                                                                                                                  |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `with_max_len(n)` | Keeps at most `n` Unicode scalar values. The current text is cut to that prefix immediately. Later `set_text` is cut the same way. Further keystrokes are refused once the field is full. `0` leaves it empty.                                          |
| `with_filter(f)`  | `f` is `fn(char) -> bool`. A closure that captures nothing is accepted; a closure that captures a variable is not. Only keystrokes are filtered. `set_text` and text already stored are kept as given. The default accepts every non-control character. |

There is no caret movement. Characters are inserted and deleted at the end. [`TextEditPainter`](stock_painters.md#texteditpainter-painter) draws the tail that fits and shows a caret while the edit is focused.

You own focus. `process` does not call `set_focused`.

`process` returns `EditProcessResult`:

| Method              | Meaning                                                                                                                                                   |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `focus_requested()` | A click (the release) landed on this edit and it was not focused. The flag is unchanged until you call `set_focused`.                                     |
| `changed()`         | A character was inserted or deleted.                                                                                                                      |
| `submitted()`       | Enter was pressed while the edit was focused, visible, and enabled. The text and the focus stay as they are. Enter alone leaves `should_repaint()` false. |
| `hovered()`         | The pointer is inside the edit after this event.                                                                                                          |
| `should_repaint()`  | Hover, press, or the text changed.                                                                                                                        |

Mouse handling matches a button. The click that asks for focus does not insert a character.

Keys run only when the edit is focused, visible, and enabled, so the same key can be offered to every edit. Only the focused one changes its text.

* Ctrl or Alt ignores the key. Shift is allowed.
* Backspace deletes one Unicode scalar value.
* Enter sets `submitted()`. The character that arrived with Enter is not inserted.
* Any other key inserts `ch` when it is not a control character, the filter accepts it, and the field is below its maximum length.

Pass `(key, ch)` from the key callback. A bare `Key` still handles Backspace and Enter, and inserts nothing.

```rs
fn on_key_pressed(&mut self, _: &mut Context<Data, Screens>, key: Key, ch: char) {
    let result = self.edit.process((key, ch));
    if result.submitted() {
        self.commit(self.edit.text());
    }
}

fn on_mouse_event(&mut self, _: &mut Context<Data, Screens>, ev: &MouseEvent) {
    if self.edit.process(*ev).focus_requested() {
        self.edit.set_focused(true);
        self.other.set_focused(false);
    }
}
```

`clear()` removes every character and leaves focus, the length limit, and the filter as they are.

## Display Behaviour

A display paints a value and has no `process` method. Use it for a title or a read-only number. Update it through the painter (`display.set_text("12")`) or hide it with `set_visible(false)`.

`set_enabled(false)` still sets the inactive state, so a painter that reads `StateAttr` can draw a dim color. [`TextPainter`](stock_painters.md#textpainter-painter) ignores that flag; call `set_attr` when that label should fade.

```rs
let title = Display::new(
    Rect::with_size(0, 0, 5, 1),
    TextPainter::new("Hello", charattr!("gray,black")),
);
```
