# Ready-made painters

`appcui::immediate::painters` holds painters for the usual captions, frames, switches, check marks, radio marks, labels, and text fields. Pass one to `Button::new`, `Toggle::new`, `Radio::new`, `Edit::new`, or `Display::new`. The widget dereferences to it, so `set_text` and `set_attr` are called on the widget.

Colors that follow hover, press, and the inactive state are a [`StateAttr`](painters.md#struct-stateattr). The checked flag is not a color: the switch, the check box, and the radio read [`State::checked`](painters.md#struct-state) and paint a different glyph.

| Painter              | Usual widget | What it draws                                     |
| -------------------- | ------------ | ------------------------------------------------- |
| `TextButtonPainter`  | `Button`     | A centered caption on a solid background.         |
| `FrameButtonPainter` | `Button`     | A centered caption inside a border.               |
| `OnOffPainter`       | `Toggle`     | `◖ON\|OFF◗` and a caption.                        |
| `CheckBoxPainter`    | `Toggle`     | `[X]` or `[ ]`, then a caption.                   |
| `RadioBoxPainter`    | `Radio`      | `(•)` or `( )`, then a caption.                   |
| `TextPainter`        | `Display`    | Text from the top-left, in one color.             |
| `TextEditPainter`    | `Edit`       | The edit's text, and a caret while it is focused. |

Glyphs that sit on one row are drawn on row `height / 2` (integer division). A widget of height 1 uses row 0. A widget of height 3 uses the middle row.

## TextButtonPainter Painter

Fills the rectangle with spaces in the state color, then centers the caption on the cell `(width / 2, height / 2)`.

```rs
TextButtonPainter::new("Save", attr)
```

`text()` / `set_text(text)` is the caption. `attr()` / `set_attr(attr)` is the `StateAttr` for the fill and the caption.

## FrameButtonPainter Painter

Fills the rectangle in the frame color, centers the caption in the text color, then draws a border along the edges in the frame color. The border is drawn after the caption, so it covers the outer cells. Give the button a width and a height of at least 3 so the caption has a cell inside the frame.

```rs
FrameButtonPainter::new("OK", text_attr, frame_attr, LineType::SingleRound)
```

| Method                            | Value                                                                                                            |
| --------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `text()` / `set_text`             | The caption.                                                                                                     |
| `text_attr()` / `set_text_attr`   | Colors for the caption.                                                                                          |
| `frame_attr()` / `set_frame_attr` | Colors for the fill and the border.                                                                              |
| `frame_type()` / `set_frame_type` | The [`LineType`](../chapter-2/surface/lines.md) of the border. `set_frame_type` takes the parameter `line_type`. |

## OnOffPainter Painter

Draws a switch and a caption for a [`Toggle`](behaviours.md#toggle-behaviour). On the centered row the columns are:

```text
0 1 2 3 4 5 6 7 8 9 ...
◖ O N | O F F ◗   Power
```

Column 8 is the background fill. The caption starts at column 9. A width of 9 plus the caption length fits the whole control.

When the toggle is checked, `ON` uses `selected_attr` and `OFF` uses `unselected_attr`. When it is clear, those two colors are swapped. The bar between them always uses `unselected_attr`. The brackets and the caption use `text_attr`. Each of those goes through `StateAttr::get`, so hover and the inactive color still apply.

```rs
OnOffPainter::new("Power", text_attr, selected_attr, unselected_attr)
```

## CheckBoxPainter Painter

Draws `[X]` when the toggle is checked and `[ ]` when it is not. The caption starts at column 4, one cell after the mark. The mark uses `mark_attr`. The fill and the caption use `text_attr`.

```rs
CheckBoxPainter::new("Sound", text_attr, mark_attr)
```

## RadioBoxPainter Painter

Draws `(•)` when the radio is selected and `( )` when it is not. The bullet is `•` (U+2022). The columns match the check box: the mark occupies columns 0–2, and the caption starts at column 4. The mark uses `mark_attr`. The fill and the caption use `text_attr`.

```rs
RadioBoxPainter::new("Left", text_attr, mark_attr)
```

## TextPainter Painter

Fills the rectangle and writes the text at `(0, 0)` in a single `CharAttribute`. A newline (`'\n'` or `'\r'`) starts the next row at column 0. Cells outside the widget are clipped.

`State` is ignored. Hover, press, and `set_enabled(false)` do not change this color. Call `set_attr` when the label should fade.

```rs
TextPainter::new("Title", charattr!("gray,black"))
```

`text()` / `set_text(text)` is the string. `attr()` / `set_attr(attr)` is the only color.

## TextEditPainter Painter

Draws the characters of an [`Edit`](behaviours.md#edit-behaviour). It reads them from `State::text`, not from a caption of its own. On the centered row it keeps one blank column on the left and one on the right (`width - 2` columns of content).

When the edit is focused and enabled and the width is at least 3, the caret takes the last of those columns and the visible text is the trailing part that fits before it. The caret is the terminal cursor, placed after that text. While the edit is not focused, the caret is hidden and one more character fits.

The rectangle is filled with the color from `attr`, chosen with `StateAttr::get`.

```rs
TextEditPainter::new(StateAttr::new(charattr!("green,black")))
```

`attr()` / `set_attr(attr)` is that color. The text is `edit.text()` and `edit.set_text(...)`.
