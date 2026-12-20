use crate::rules::{owner, Game, GameResult, MoveError, PITS, PITS_PER_PLAYER};
use appcui::prelude::*;

const PIT_W: i32 = 7;
const PIT_H: i32 = 5;
const STORE_W: i32 = 8;
const ROW_STEP: i32 = 8;
const PITS_X: i32 = STORE_W + 1;
const TOP_Y: i32 = 3;
const BOTTOM_Y: i32 = 9;
const NAMES: [&str; 2] = ["Player 1", "Player 2"];

/// Column (0..6, left to right) in which a pit is drawn. The second player
/// sows counterclockwise, so their row is shown from right to left.
fn column(pit: usize) -> i32 {
    if owner(pit) == 0 {
        pit as i32
    } else {
        (PITS - 1 - pit) as i32
    }
}

fn pit_pos(pit: usize) -> (i32, i32) {
    let y = if owner(pit) == 0 { BOTTOM_Y } else { TOP_Y };
    (PITS_X + column(pit) * ROW_STEP, y)
}

#[CustomControl(overwrite: OnPaint+OnKeyPressed+OnMouseEvent)]
pub struct Board {
    game: Game,
    cursor: usize,
    hover: Option<usize>,
    message: String,
}

impl Board {
    pub fn new() -> Self {
        let mut b = Self {
            base: ControlBase::new(layout!("d:f"), true),
            game: Game::new(),
            cursor: 0,
            hover: None,
            message: String::new(),
        };
        b.reset();
        b
    }
    fn reset(&mut self) {
        self.game = Game::new();
        self.cursor = 0;
        self.hover = None;
        self.message.clear();
    }
    fn pit_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..PITS).find(|&p| {
            let (px, py) = pit_pos(p);
            (px..px + PIT_W).contains(&x) && (py..py + PIT_H).contains(&y)
        })
    }
    /// Moves the cursor to the next playable pit on the left or on the right.
    fn move_cursor(&mut self, step: i32) {
        let mut cols: Vec<(i32, usize)> = self.game.legal_moves().into_iter().map(|p| (column(p), p)).collect();
        cols.sort();
        if cols.is_empty() {
            return;
        }
        let current = column(self.cursor);
        let next = if step > 0 {
            cols.iter().find(|(c, _)| *c > current).or(cols.first())
        } else {
            cols.iter().rev().find(|(c, _)| *c < current).or(cols.last())
        };
        if let Some(&(_, pit)) = next {
            self.cursor = pit;
        }
    }
    fn play(&mut self, pit: usize) {
        let player = self.game.turn();
        match self.game.play(pit) {
            Ok(captured) => {
                self.message = if captured > 0 {
                    format!("{} captured {} seeds", NAMES[player], captured)
                } else {
                    String::new()
                };
                if let Some(result) = self.game.result() {
                    self.show_result(result);
                } else if let Some(&first) = self.game.legal_moves().first() {
                    // keep the cursor on a pit of the player that moves next
                    self.cursor = first;
                }
            }
            Err(MoveError::MustFeedOpponent) => self.message = "You must give your opponent seeds".to_string(),
            Err(MoveError::EmptyPit) => self.message = "That pit is empty".to_string(),
            Err(_) => {}
        }
    }
    fn show_result(&mut self, result: GameResult) {
        let text = match result {
            GameResult::Winner(p) => format!("{} wins {} - {} !", NAMES[p], self.game.store(p), self.game.store(1 - p)),
            GameResult::Draw => "Draw game !".to_string(),
        };
        dialogs::message("Game over", &text);
        self.reset();
    }
    fn paint_pit(&self, surface: &mut Surface, pit: usize) {
        let (x, y) = pit_pos(pit);
        let playable = self.game.legal_moves().contains(&pit);
        let selected = pit == self.cursor && playable;
        let border = if selected {
            CharAttribute::with_color(Color::Yellow, Color::Black)
        } else if self.hover == Some(pit) && playable {
            CharAttribute::with_color(Color::Aqua, Color::Black)
        } else if owner(pit) == self.game.turn() {
            CharAttribute::with_color(Color::White, Color::Black)
        } else {
            CharAttribute::with_color(Color::Gray, Color::Black)
        };
        surface.draw_rect(Rect::with_size(x, y, PIT_W as u16, PIT_H as u16), LineType::Single, border);
        let seeds = self.game.pit(pit);
        let text = format!("{seeds}");
        let tx = x + (PIT_W - text.len() as i32) / 2;
        surface.write_string(tx, y + 2, &text, CharAttribute::with_color(Color::Green, Color::Black), false);
    }
    fn paint_store(&self, surface: &mut Surface, player: usize, x: i32) {
        let attr = if player == self.game.turn() {
            CharAttribute::with_color(Color::Yellow, Color::Black)
        } else {
            CharAttribute::with_color(Color::Gray, Color::Black)
        };
        let h = BOTTOM_Y + PIT_H - TOP_Y;
        surface.draw_rect(Rect::with_size(x, TOP_Y, STORE_W as u16, h as u16), LineType::Double, attr);
        let score = format!("{}", self.game.store(player));
        surface.write_string(
            x + (STORE_W - score.len() as i32) / 2,
            TOP_Y + h / 2,
            &score,
            CharAttribute::with_color(Color::White, Color::Black),
            false,
        );
        surface.write_string(
            x + 3,
            TOP_Y + 1,
            ["P1", "P2"][player],
            CharAttribute::with_color(Color::Gray, Color::Black),
            false,
        );
    }
}

impl OnPaint for Board {
    fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
        surface.clear(char!("' ',black,black"));
        let turn = self.game.turn();
        let status = format!("{}'s turn", NAMES[turn]);
        surface.write_string(1, 1, &status, CharAttribute::with_color(Color::Yellow, Color::Black), false);
        if !self.message.is_empty() {
            surface.write_string(24, 1, &self.message, CharAttribute::with_color(Color::Aqua, Color::Black), false);
        }
        // the first player's store is on the right, the second player's on the left
        self.paint_store(surface, 1, 0);
        self.paint_store(surface, 0, PITS_X + PITS_PER_PLAYER as i32 * ROW_STEP);
        for pit in 0..PITS {
            self.paint_pit(surface, pit);
        }
        surface.write_string(
            1,
            BOTTOM_Y + PIT_H + 2,
            "Left/Right: choose pit   Enter/Space/click: sow   N: new game   Esc: quit",
            CharAttribute::with_color(Color::Gray, Color::Black),
            false,
        );
    }
}

impl OnKeyPressed for Board {
    fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
        match key.value() {
            key!("Left") => {
                self.move_cursor(-1);
                EventProcessStatus::Processed
            }
            key!("Right") => {
                self.move_cursor(1);
                EventProcessStatus::Processed
            }
            key!("Enter") | key!("Space") => {
                self.play(self.cursor);
                EventProcessStatus::Processed
            }
            key!("N") => {
                self.reset();
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl OnMouseEvent for Board {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        match event {
            MouseEvent::Enter | MouseEvent::Leave => {
                self.hover = None;
                EventProcessStatus::Processed
            }
            MouseEvent::Over(data) => {
                self.hover = self.pit_at(data.x, data.y);
                EventProcessStatus::Processed
            }
            MouseEvent::Released(data) => {
                if let Some(pit) = self.pit_at(data.x, data.y) {
                    self.cursor = pit;
                    self.play(pit);
                }
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}
