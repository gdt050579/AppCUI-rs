//! Blackjack rules, without any UI code.
use rand::seq::SliceRandom;
use rand::Rng;

pub const START_CHIPS: i32 = 100;
pub const BET: i32 = 10;
const TARGET: u32 = 21;
const DEALER_STANDS_ON: u32 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// 1 = Ace, 2..=10, 11 = Jack, 12 = Queen, 13 = King
    pub rank: u8,
    /// 0..4 (spades, hearts, diamonds, clubs)
    pub suit: u8,
}

impl Card {
    pub fn new(rank: u8, suit: u8) -> Self {
        Self { rank, suit }
    }
    pub fn rank_name(&self) -> &'static str {
        const NAMES: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];
        NAMES[self.rank as usize - 1]
    }
    pub fn suit_char(&self) -> char {
        ['♠', '♥', '♦', '♣'][self.suit as usize]
    }
    pub fn is_red(&self) -> bool {
        self.suit == 1 || self.suit == 2
    }
    fn points(&self) -> u32 {
        match self.rank {
            1 => 11,
            11..=13 => 10,
            r => r as u32,
        }
    }
}

/// Best value of a hand: aces count as 11 as long as that does not bust the hand.
pub fn hand_value(cards: &[Card]) -> u32 {
    let mut total: u32 = cards.iter().map(|c| c.points()).sum();
    let mut soft_aces = cards.iter().filter(|c| c.rank == 1).count();
    while total > TARGET && soft_aces > 0 {
        total -= 10;
        soft_aces -= 1;
    }
    total
}

pub fn is_blackjack(cards: &[Card]) -> bool {
    cards.len() == 2 && hand_value(cards) == TARGET
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    PlayerBlackjack,
    PlayerWins,
    DealerBusts,
    DealerWins,
    PlayerBusts,
    Push,
}

impl Outcome {
    /// Chips won (positive) or lost (negative) from a bet.
    pub fn payout(&self, bet: i32) -> i32 {
        match self {
            Outcome::PlayerBlackjack => bet * 3 / 2,
            Outcome::PlayerWins | Outcome::DealerBusts => bet,
            Outcome::DealerWins | Outcome::PlayerBusts => -bet,
            Outcome::Push => 0,
        }
    }
    pub fn message(&self) -> &'static str {
        match self {
            Outcome::PlayerBlackjack => "Blackjack !",
            Outcome::PlayerWins => "You win",
            Outcome::DealerBusts => "Dealer busts, you win",
            Outcome::DealerWins => "Dealer wins",
            Outcome::PlayerBusts => "Bust, dealer wins",
            Outcome::Push => "Push",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The player can hit or stand
    Playing,
    /// The round is over
    Finished(Outcome),
}

pub struct Game {
    deck: Vec<Card>,
    player: Vec<Card>,
    dealer: Vec<Card>,
    chips: i32,
    phase: Phase,
}

fn fresh_deck(rng: &mut impl Rng) -> Vec<Card> {
    let mut deck: Vec<Card> = (0..4).flat_map(|suit| (1..=13).map(move |rank| Card::new(rank, suit))).collect();
    deck.shuffle(rng);
    deck
}

impl Game {
    pub fn new(rng: &mut impl Rng) -> Self {
        let mut g = Self {
            deck: Vec::new(),
            player: Vec::new(),
            dealer: Vec::new(),
            chips: START_CHIPS,
            phase: Phase::Playing,
        };
        g.deal(rng);
        g
    }
    /// Builds a game from a fixed draw order (the first card of `deck` is dealt first).
    /// The cards go to the player, the dealer, the player and the dealer.
    #[cfg(test)]
    pub fn with_deck(mut deck: Vec<Card>, chips: i32) -> Self {
        deck.reverse(); // cards are taken from the end
        let mut g = Self {
            deck,
            player: Vec::new(),
            dealer: Vec::new(),
            chips,
            phase: Phase::Playing,
        };
        g.start_round();
        g
    }
    pub fn player(&self) -> &[Card] {
        &self.player
    }
    pub fn dealer(&self) -> &[Card] {
        &self.dealer
    }
    pub fn chips(&self) -> i32 {
        self.chips
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn is_broke(&self) -> bool {
        self.chips < BET
    }
    /// The dealer's second card stays hidden until the round is over.
    pub fn dealer_hidden(&self) -> bool {
        self.phase == Phase::Playing
    }
    fn draw(&mut self) -> Card {
        self.deck.pop().expect("the deck is large enough for one round")
    }
    /// Starts a new round with a freshly shuffled deck.
    pub fn deal(&mut self, rng: &mut impl Rng) {
        self.deck = fresh_deck(rng);
        self.start_round();
    }
    fn start_round(&mut self) {
        self.player.clear();
        self.dealer.clear();
        self.phase = Phase::Playing;
        for _ in 0..2 {
            let c = self.draw();
            self.player.push(c);
            let c = self.draw();
            self.dealer.push(c);
        }
        if is_blackjack(&self.player) || is_blackjack(&self.dealer) {
            self.finish();
        }
    }
    pub fn hit(&mut self) {
        if self.phase != Phase::Playing {
            return;
        }
        let c = self.draw();
        self.player.push(c);
        if hand_value(&self.player) >= TARGET {
            self.stand();
        }
    }
    /// Ends the player's turn: the dealer draws up to 17 and the round is settled.
    pub fn stand(&mut self) {
        if self.phase != Phase::Playing {
            return;
        }
        if hand_value(&self.player) <= TARGET {
            while hand_value(&self.dealer) < DEALER_STANDS_ON {
                let c = self.draw();
                self.dealer.push(c);
            }
        }
        self.finish();
    }
    fn finish(&mut self) {
        let outcome = self.outcome();
        self.chips += outcome.payout(BET);
        self.phase = Phase::Finished(outcome);
    }
    fn outcome(&self) -> Outcome {
        let (p, d) = (hand_value(&self.player), hand_value(&self.dealer));
        match (is_blackjack(&self.player), is_blackjack(&self.dealer)) {
            (true, true) => return Outcome::Push,
            (true, false) => return Outcome::PlayerBlackjack,
            (false, true) => return Outcome::DealerWins,
            _ => {}
        }
        if p > TARGET {
            Outcome::PlayerBusts
        } else if d > TARGET {
            Outcome::DealerBusts
        } else if p > d {
            Outcome::PlayerWins
        } else if p < d {
            Outcome::DealerWins
        } else {
            Outcome::Push
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(rank: u8) -> Card {
        Card::new(rank, 0)
    }

    #[test]
    fn hand_values() {
        assert_eq!(hand_value(&[c(10), c(7)]), 17);
        assert_eq!(hand_value(&[c(11), c(12), c(13)]), 30);
        assert_eq!(hand_value(&[c(1), c(13)]), 21);
        assert_eq!(hand_value(&[c(1), c(1)]), 12);
        assert_eq!(hand_value(&[c(1), c(6), c(10)]), 17);
        assert_eq!(hand_value(&[c(1), c(1), c(9)]), 21);
        assert_eq!(hand_value(&[]), 0);
    }

    #[test]
    fn blackjack_needs_exactly_two_cards() {
        assert!(is_blackjack(&[c(1), c(10)]));
        assert!(is_blackjack(&[c(13), c(1)]));
        assert!(!is_blackjack(&[c(7), c(7), c(7)]));
        assert!(!is_blackjack(&[c(10), c(9)]));
    }

    #[test]
    fn payouts() {
        assert_eq!(Outcome::PlayerBlackjack.payout(10), 15);
        assert_eq!(Outcome::PlayerWins.payout(10), 10);
        assert_eq!(Outcome::DealerBusts.payout(10), 10);
        assert_eq!(Outcome::DealerWins.payout(10), -10);
        assert_eq!(Outcome::PlayerBusts.payout(10), -10);
        assert_eq!(Outcome::Push.payout(10), 0);
    }

    #[test]
    fn a_full_deck_has_52_distinct_cards() {
        let deck = fresh_deck(&mut rand::thread_rng());
        assert_eq!(deck.len(), 52);
        for suit in 0..4 {
            for rank in 1..=13 {
                assert_eq!(deck.iter().filter(|x| **x == Card::new(rank, suit)).count(), 1);
            }
        }
    }

    // deal order: player, dealer, player, dealer, then the draws
    #[test]
    fn standing_with_the_higher_hand_wins() {
        // player 10+9 = 19, dealer 10+7 = 17 and stands
        let mut g = Game::with_deck(vec![c(10), c(10), c(9), c(7)], 100);
        assert_eq!(g.phase(), Phase::Playing);
        g.stand();
        assert_eq!(g.phase(), Phase::Finished(Outcome::PlayerWins));
        assert_eq!(g.chips(), 110);
    }

    #[test]
    fn the_dealer_draws_up_to_seventeen() {
        // player 10+9 = 19, dealer 10+5 = 15 draws a 3 and reaches 18, and stops
        let mut g = Game::with_deck(vec![c(10), c(10), c(9), c(5), c(3), c(9)], 100);
        g.stand();
        assert_eq!(g.dealer().len(), 3);
        assert_eq!(hand_value(g.dealer()), 18);
        assert_eq!(g.phase(), Phase::Finished(Outcome::PlayerWins));
    }

    #[test]
    fn the_dealer_stands_on_a_soft_seventeen() {
        // dealer A+6 = soft 17 and does not draw
        let mut g = Game::with_deck(vec![c(10), c(1), c(8), c(6), c(5)], 100);
        g.stand();
        assert_eq!(g.dealer().len(), 2);
        assert_eq!(g.phase(), Phase::Finished(Outcome::PlayerWins));
    }

    #[test]
    fn busting_loses_at_once_and_the_dealer_does_not_draw() {
        // player 10+6 = 16 hits a king and busts
        let mut g = Game::with_deck(vec![c(10), c(10), c(6), c(5), c(13)], 100);
        g.hit();
        assert_eq!(g.phase(), Phase::Finished(Outcome::PlayerBusts));
        assert_eq!(g.dealer().len(), 2);
        assert_eq!(g.chips(), 90);
    }

    #[test]
    fn the_dealer_busting_pays_the_player() {
        // player 10+8 = 18, dealer 10+6 = 16 draws a 10 and busts
        let mut g = Game::with_deck(vec![c(10), c(10), c(8), c(6), c(10)], 100);
        g.stand();
        assert_eq!(g.phase(), Phase::Finished(Outcome::DealerBusts));
        assert_eq!(g.chips(), 110);
    }

    #[test]
    fn equal_hands_push() {
        let mut g = Game::with_deck(vec![c(10), c(10), c(8), c(8)], 100);
        g.stand();
        assert_eq!(g.phase(), Phase::Finished(Outcome::Push));
        assert_eq!(g.chips(), 100);
    }

    #[test]
    fn a_dealt_blackjack_ends_the_round_and_pays_three_to_two() {
        let g = Game::with_deck(vec![c(1), c(10), c(13), c(9)], 100);
        assert_eq!(g.phase(), Phase::Finished(Outcome::PlayerBlackjack));
        assert_eq!(g.chips(), 115);
    }

    #[test]
    fn a_dealer_blackjack_beats_a_player_hand_of_fifteen() {
        let g = Game::with_deck(vec![c(10), c(1), c(5), c(13)], 100);
        assert_eq!(g.phase(), Phase::Finished(Outcome::DealerWins));
        assert_eq!(g.chips(), 90);
    }

    #[test]
    fn two_blackjacks_push() {
        let g = Game::with_deck(vec![c(1), c(1), c(13), c(12)], 100);
        assert_eq!(g.phase(), Phase::Finished(Outcome::Push));
        assert_eq!(g.chips(), 100);
    }

    #[test]
    fn hitting_to_twenty_one_stands_automatically() {
        // player 5+6 = 11 hits a 10 and has 21, so the dealer plays at once
        let mut g = Game::with_deck(vec![c(5), c(10), c(6), c(9), c(10)], 100);
        g.hit();
        assert!(matches!(g.phase(), Phase::Finished(_)));
        assert_eq!(g.chips(), 110);
    }

    #[test]
    fn actions_after_the_round_do_nothing() {
        let mut g = Game::with_deck(vec![c(10), c(10), c(9), c(7)], 100);
        g.stand();
        let (chips, n) = (g.chips(), g.player().len());
        g.hit();
        g.stand();
        assert_eq!(g.chips(), chips);
        assert_eq!(g.player().len(), n);
    }

    #[test]
    fn a_new_deal_keeps_the_chips_and_resets_the_hands() {
        let mut rng = rand::thread_rng();
        let mut g = Game::new(&mut rng);
        g.stand();
        let chips = g.chips();
        g.deal(&mut rng);
        assert_eq!(g.player().len(), 2);
        assert_eq!(g.dealer().len(), 2);
        // a dealt blackjack settles at once, otherwise the chips are untouched
        if g.phase() == Phase::Playing {
            assert_eq!(g.chips(), chips);
        }
    }

    #[test]
    fn running_out_of_chips() {
        let g = Game::with_deck(vec![c(10), c(10), c(9), c(7)], BET - 1);
        assert!(g.is_broke());
    }
}
