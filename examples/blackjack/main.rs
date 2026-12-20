//! Blackjack against the dealer.
//!
//! Rules: every round costs a bet of 10 chips and you start with 100. You and
//! the dealer get two cards each, and one of the dealer's cards stays hidden.
//! Hit to take a card, stand to keep your hand. Going over 21 loses at once.
//! The dealer then draws until reaching 17 or more (and stands on a soft 17);
//! the hand closer to 21 wins. A two-card 21 (blackjack) pays 3 to 2 and a tie
//! is a push. The game ends when you cannot cover the bet.
//!
//! Controls: H hits, S stands, Enter or Space deals the next round, N starts
//! over with 100 chips and Escape quits.
use appcui::prelude::*;

mod board;
mod rules;
use board::Table;

#[MainWindow()]
struct BlackjackWin {}

impl BlackjackWin {
    fn new() -> Self {
        let mut win = Self { base: MainWindow::new() };
        win.add(Table::new());
        win
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::main_window(BlackjackWin::new).size(Size::new(64, 22)).run()
}
