//! Mancala (Oware, Abapa variant) for two players sharing one keyboard or mouse.
//!
//! Rules: each player owns the six pits of one row, starting with four seeds
//! each. A move picks up all seeds of one of your pits and sows them one by one
//! counterclockwise, skipping the pit they came from on a full lap. If the last
//! seed lands in an opponent pit that now holds two or three seeds, those seeds
//! are captured, and so are the pits before it in a row that also hold two or
//! three. A capture that would take every seed of the opponent is not made, and
//! a player must give the opponent seeds when the opponent has none and a move
//! that does so exists. The first player to capture 25 seeds wins; when a player
//! cannot move, each player keeps the seeds on their own side.
//!
//! Controls: Left / Right choose a pit, Enter or Space (or a mouse click) sows
//! it, N starts a new game and Escape quits.
use appcui::prelude::*;

mod board;
mod rules;
use board::Board;

#[MainWindow()]
struct MancalaWin {}

impl MancalaWin {
    fn new() -> Self {
        let mut win = Self { base: MainWindow::new() };
        win.add(Board::new());
        win
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::main_window(MancalaWin::new).size(Size::new(70, 20)).run()
}
