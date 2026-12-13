# Custom painters

A painter is a struct that stores what it draws and implements [`Painter`](painters.md#trait-painter). `paint` receives a surface whose origin is the widget's top-left, the widget's `Size`, and a [`State`](painters.md#struct-state). Fill the background, then draw in those local coordinates. Afterwards the widget resets the origin and the clip to the surface's base values.

The calculator in `examples/scene_calculator` uses two painters that are not in `immediate::painters`. The operation buttons (`+`, `−`, `×`, `÷`, `%`, `=`) are a `Button<OperationPainter>`. Each one draws a [bit tile](../chapter-2/surface/bit_tile.md). The numeric display is an `Edit<DigitsPainter>` that reads `State::text` and draws large digits. This page walks through the bit-tile painter. The digit painter is the same idea with a different source of glyphs.

## A glyph as a bit tile

`OperationPainter` stores a `BitTile<4>` (the `BitTileU32` size: 4 bytes, enough for a 5×6 picture) and a `StateAttr`. The pictures are strings. Pixels between `|` are `.` when unset and `X` when set. Characters outside the pipes are ignored, which is how the strings stay indented. See [Building from a string](../chapter-2/surface/bit_tile.md#building-from-a-string).

```rs
use appcui::graphics::{BitTile, BitTileRenderMethod};
use appcui::immediate::{Painter, State, StateAttr};
use appcui::prelude::*;
use std::str::FromStr;

const ADD: &str = "
    |.....|
    |..X..|
    |..X..|
    |XXXXX|
    |..X..|
    |..X..|
";

type Glyph = BitTile<4>;

pub struct OperationPainter {
    glyph: Glyph,
    attr: StateAttr,
}

impl OperationPainter {
    pub fn new(glyph: &str, attr: StateAttr) -> Self {
        Self {
            glyph: Glyph::from_str(glyph).expect("operation glyphs are valid 5x6 bit tiles"),
            attr,
        }
    }
}
```

The other operations in the example (`SUBTRACT`, `MULTIPLY`, `DIVIDE`, `PERCENT`, `EQUAL`) are the same 5×6 shape with a different pattern of `X`.

## paint

`StateAttr::get` picks the color for the current hover, press, and inactive flags. The rectangle is filled with that color, then the tile is centered and drawn with `BitTileRenderMethod::SmallBlocks`.

Small blocks pack two pixel rows into one character row (`▀`, `▄`, `█`, or a space) and use one character column per pixel. A 5×6 tile therefore occupies 5 columns and `(6 + 1) / 2 = 3` rows. The painter centers that block in the widget. The operation buttons in the calculator are 11×3, so the glyph sits in the middle of the button.

```rs
impl Painter for OperationPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let attr = self.attr.get(state);
        surface.fill_rect(
            Rect::with_point_and_size(Point::ORIGIN, size),
            Character::with_attributes(' ', attr),
        );
        let x = (size.width as i32 - self.glyph.width() as i32) / 2;
        let y = (size.height as i32 - (self.glyph.height() as i32 + 1) / 2) / 2;
        surface.draw_tile(
            x,
            y,
            &self.glyph,
            attr.foreground,
            attr.background,
            BitTileRenderMethod::SmallBlocks,
        );
    }
}
```

`draw_tile` takes the set-pixel color and the unset-pixel color separately. Both come from the same `CharAttribute`, so a hovered button recolors the glyph and the background together. `LargeBlocks` and `Braille` are the other [`BitTileRenderMethod`](../chapter-2/surface/bit_tile.md#render-methods) values; they occupy a different number of cells, so the centering above is specific to small blocks.

The button is an ordinary immediate button. The painter is the only custom part:

```rs
Button::new(rect, OperationPainter::new(ADD, attr))
```

Because `Button` dereferences to the painter, a setter you add on `OperationPainter` is called on the button (`button.set_attr(...)`). The calculator does not need one. Its operation colors include an inactive `StateAttr`, and the power switch calls `set_enabled(false)` on each button. The next `paint` then takes the inactive color from `StateAttr::get`. The click itself is still `Button::process`.

## Reading the edit text

`DigitsPainter` in the same example is the other pattern. It stores two `StateAttr` values (the digits and the frame), ignores any caption of its own, and reads the characters with `state.text().unwrap_or("")`. An `Edit` passes `Some(text)` into `paint`, including `Some("")` when the field is empty. A button passes `None`, so this painter belongs on an edit.

The painter fills the rectangle, draws a rounded frame, then walks the text from the right and writes a 5-row glyph for each digit, minus, dot, or error mark. `StateAttr::get` still supplies the colors, so a disabled display goes to the inactive color without any extra code in the scene.

## What belongs on the painter

Put the caption, the colors, and the glyphs on the painter. Leave clicks, checks, selection, focus, and the edit text on the widget. A painter that remembers whether it was clicked will disagree with the next `State` the widget passes in.

For a one-off mark with no fields, a [closure](painters.md#trait-painter) is enough. Use a struct when the drawing has data you will change later (`set_text`, `set_attr`) or data that is awkward to capture.
