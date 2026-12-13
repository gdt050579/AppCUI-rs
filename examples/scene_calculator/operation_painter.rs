use appcui::graphics::{BitTile, BitTileRenderMethod};
use appcui::immediate::{Painter, State, StateAttr};
use appcui::prelude::*;
use std::str::FromStr;

pub const ADD: &str = "
    |.....|
    |..X..|
    |..X..|
    |XXXXX|
    |..X..|
    |..X..|
";
pub const SUBTRACT: &str = "
    |.....|
    |.....|
    |.....|
    |XXXXX|
    |.....|
    |.....|
";
pub const MULTIPLY: &str = "
    |.....|
    |X...X|
    |.X.X.|
    |..X..|
    |.X.X.|
    |X...X|
";
pub const DIVIDE: &str = "
    |.....|
    |..X..|
    |.....|
    |XXXXX|
    |.....|
    |..X..|
";
pub const PERCENT: &str = "
    |.....|
    |XX..X|
    |XX.X.|
    |..X..|
    |.X.XX|
    |X..XX|
";
pub const EQUAL: &str = "
    |.....|
    |.....|
    |XXXXX|
    |.....|
    |XXXXX|
    |.....|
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
impl Painter for OperationPainter {
    fn paint(&self, surface: &mut Surface, size: Size, state: State) {
        let attr = self.attr.get(state);
        surface.fill_rect(Rect::with_point_and_size(Point::ORIGIN, size), Character::with_attributes(' ', attr));
        let x = (size.width as i32 - self.glyph.width() as i32) / 2;
        let y = (size.height as i32 - (self.glyph.height() as i32 + 1) / 2) / 2;
        surface.draw_tile(x, y, &self.glyph, attr.foreground, attr.background, BitTileRenderMethod::SmallBlocks);
    }
}
