//! Rules of Oware (Abapa variant), without any UI code.
//!
//! The twelve pits are numbered counterclockwise, starting with the bottom-left
//! pit of the first player:
//!
//! ```text
//!   player 2:  11 10  9  8  7  6      (played right to left)
//!   player 1:   0  1  2  3  4  5      (played left to right)
//! ```
//!
//! Pits `0..6` belong to player 1 (index 0) and pits `6..12` to player 2 (index 1).

pub const PITS: usize = 12;
pub const PITS_PER_PLAYER: usize = 6;
const START_SEEDS: u8 = 4;
const WIN_SCORE: u8 = 25;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GameResult {
    Winner(usize),
    Draw,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum MoveError {
    GameOver,
    NotYourPit,
    EmptyPit,
    MustFeedOpponent,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Game {
    pits: [u8; PITS],
    stores: [u8; 2],
    turn: usize,
    result: Option<GameResult>,
}

pub fn owner(pit: usize) -> usize {
    pit / PITS_PER_PLAYER
}

impl Game {
    pub fn new() -> Self {
        Self {
            pits: [START_SEEDS; PITS],
            stores: [0; 2],
            turn: 0,
            result: None,
        }
    }
    pub fn pit(&self, index: usize) -> u8 {
        self.pits[index]
    }
    pub fn store(&self, player: usize) -> u8 {
        self.stores[player]
    }
    pub fn turn(&self) -> usize {
        self.turn
    }
    pub fn result(&self) -> Option<GameResult> {
        self.result
    }

    fn row_total(pits: &[u8; PITS], player: usize) -> u32 {
        pits[player * PITS_PER_PLAYER..(player + 1) * PITS_PER_PLAYER]
            .iter()
            .map(|&s| s as u32)
            .sum()
    }

    /// Sows the seeds of `pit` and returns the last pit that received a seed.
    /// The pit that is sown is skipped when a lap is completed.
    fn sow(pits: &mut [u8; PITS], pit: usize) -> usize {
        let mut seeds = pits[pit];
        pits[pit] = 0;
        let mut pos = pit;
        while seeds > 0 {
            pos = (pos + 1) % PITS;
            if pos == pit {
                continue;
            }
            pits[pos] += 1;
            seeds -= 1;
        }
        pos
    }

    /// Pits of the player that is to move that the rules allow.
    ///
    /// If the opponent has no seeds left, the player must play a pit that gives
    /// them seeds, when there is one.
    pub fn legal_moves(&self) -> Vec<usize> {
        if self.result.is_some() {
            return Vec::new();
        }
        let start = self.turn * PITS_PER_PLAYER;
        let own: Vec<usize> = (start..start + PITS_PER_PLAYER).filter(|&p| self.pits[p] > 0).collect();
        if Self::row_total(&self.pits, 1 - self.turn) > 0 {
            return own;
        }
        own.into_iter()
            .filter(|&p| {
                let mut copy = self.pits;
                Self::sow(&mut copy, p);
                Self::row_total(&copy, 1 - self.turn) > 0
            })
            .collect()
    }

    /// Plays `pit` for the player that is to move. Returns the number of seeds captured.
    pub fn play(&mut self, pit: usize) -> Result<u8, MoveError> {
        if self.result.is_some() {
            return Err(MoveError::GameOver);
        }
        if pit >= PITS || owner(pit) != self.turn {
            return Err(MoveError::NotYourPit);
        }
        if self.pits[pit] == 0 {
            return Err(MoveError::EmptyPit);
        }
        if !self.legal_moves().contains(&pit) {
            return Err(MoveError::MustFeedOpponent);
        }
        let last = Self::sow(&mut self.pits, pit);
        let captured = self.capture(last);
        self.stores[self.turn] += captured;
        self.turn = 1 - self.turn;
        self.update_result();
        Ok(captured)
    }

    /// Captures backwards from `last` while the pits hold two or three seeds.
    /// A capture that would take every seed of the opponent is not made (grand slam).
    fn capture(&mut self, last: usize) -> u8 {
        let opponent = 1 - self.turn;
        let mut chain = Vec::new();
        let mut pos = last;
        while owner(pos) == opponent && (self.pits[pos] == 2 || self.pits[pos] == 3) {
            chain.push(pos);
            if pos == opponent * PITS_PER_PLAYER {
                break;
            }
            pos -= 1;
        }
        let taken: u32 = chain.iter().map(|&p| self.pits[p] as u32).sum();
        if taken == 0 || taken == Self::row_total(&self.pits, opponent) {
            return 0;
        }
        for p in chain {
            self.pits[p] = 0;
        }
        taken as u8
    }

    fn update_result(&mut self) {
        for player in 0..2 {
            if self.stores[player] >= WIN_SCORE {
                self.result = Some(GameResult::Winner(player));
                return;
            }
        }
        if self.legal_moves().is_empty() {
            // The player to move cannot play: every player keeps the seeds on their own side.
            for p in 0..PITS {
                self.stores[owner(p)] += self.pits[p];
                self.pits[p] = 0;
            }
            self.result = Some(match self.stores[0].cmp(&self.stores[1]) {
                std::cmp::Ordering::Greater => GameResult::Winner(0),
                std::cmp::Ordering::Less => GameResult::Winner(1),
                std::cmp::Ordering::Equal => GameResult::Draw,
            });
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(pits: [u8; PITS], turn: usize) -> Game {
        Game {
            pits,
            stores: [0; 2],
            turn,
            result: None,
        }
    }

    #[test]
    fn new_game_has_four_seeds_in_every_pit() {
        let g = Game::new();
        assert!((0..PITS).all(|p| g.pit(p) == 4));
        assert_eq!((g.store(0), g.store(1), g.turn()), (0, 0, 0));
        assert_eq!(g.legal_moves(), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn sowing_goes_counterclockwise_and_passes_the_turn() {
        let mut g = Game::new();
        assert_eq!(g.play(2), Ok(0));
        assert_eq!((g.pit(2), g.pit(3), g.pit(4), g.pit(5), g.pit(6)), (0, 5, 5, 5, 5));
        assert_eq!(g.turn(), 1);
    }

    #[test]
    fn the_origin_pit_is_skipped_on_a_lap() {
        let mut p = [0; PITS];
        p[0] = 12;
        p[6] = 1;
        let mut g = game(p, 0);
        g.play(0).unwrap();
        // 11 seeds go to pits 1..=11, the twelfth skips pit 0 and lands in pit 1.
        assert_eq!(g.pit(0), 0);
        assert_eq!(g.pit(1), 2);
        assert_eq!(g.pit(6), 2);
        assert!((2..PITS).filter(|&i| i != 6).all(|i| g.pit(i) == 1));
    }

    #[test]
    fn captures_a_chain_of_twos_and_threes() {
        // player 1 sows pit 4 (2 seeds) into 5 and 6; pit 6 becomes 2, pit 5 is theirs.
        let mut p = [0; PITS];
        p[4] = 3;
        p[6] = 1;
        p[7] = 2;
        p[9] = 5;
        let mut g = game(p, 0);
        // 3 seeds: 5, 6, 7 -> pit 6 = 2, pit 7 = 3; chain 7 (3) and 6 (2).
        assert_eq!(g.play(4), Ok(5));
        assert_eq!((g.pit(6), g.pit(7)), (0, 0));
        assert_eq!(g.store(0), 5);
    }

    #[test]
    fn a_capture_never_takes_pits_of_the_own_side() {
        let mut p = [0; PITS];
        p[0] = 1;
        p[1] = 1; // becomes 2 after sowing, but it is the player's own pit
        p[8] = 4;
        let mut g = game(p, 0);
        assert_eq!(g.play(0), Ok(0));
        assert_eq!(g.pit(1), 2);
    }

    #[test]
    fn grand_slam_captures_nothing() {
        let mut p = [0; PITS];
        p[5] = 1;
        p[6] = 1; // becomes 2: the only seeds of the opponent
        p[0] = 5;
        let mut g = game(p, 0);
        assert_eq!(g.play(5), Ok(0));
        assert_eq!(g.pit(6), 2);
        assert_eq!(g.store(0), 0);
    }

    #[test]
    fn must_feed_an_opponent_without_seeds() {
        let mut p = [0; PITS];
        p[0] = 1; // cannot reach the opponent
        p[5] = 2; // reaches pit 6 and 7
        let mut g = game(p, 0);
        assert_eq!(g.legal_moves(), vec![5]);
        assert_eq!(g.play(0), Err(MoveError::MustFeedOpponent));
        assert!(g.play(5).is_ok());
    }

    #[test]
    fn rejects_invalid_moves() {
        let mut g = Game::new();
        assert_eq!(g.play(7), Err(MoveError::NotYourPit));
        assert_eq!(g.play(99), Err(MoveError::NotYourPit));
        g.play(0).unwrap();
        let mut empty = Game::new();
        empty.pits[1] = 0;
        assert_eq!(empty.play(1), Err(MoveError::EmptyPit));
    }

    #[test]
    fn the_game_ends_at_25_seeds() {
        let mut p = [0; PITS];
        p[4] = 3;
        p[6] = 1;
        p[7] = 2;
        p[9] = 5;
        let mut g = game(p, 0);
        g.stores[0] = 20;
        g.play(4).unwrap();
        assert_eq!(g.store(0), 25);
        assert_eq!(g.result(), Some(GameResult::Winner(0)));
        assert_eq!(g.play(0), Err(MoveError::GameOver));
    }

    #[test]
    fn when_the_player_to_move_is_stuck_every_player_keeps_their_own_seeds() {
        let mut p = [0; PITS];
        p[0] = 1;
        p[11] = 1;
        let mut g = game(p, 0);
        g.stores = [10, 10];
        g.play(0).unwrap();
        assert_eq!(g.result(), None);
        // Player 2 sows pit 11 into pit 0. Player 1 then has two seeds that cannot
        // reach the empty side of player 2, so the game ends.
        g.play(11).unwrap();
        assert_eq!((g.store(0), g.store(1)), (12, 10));
        assert_eq!(g.result(), Some(GameResult::Winner(0)));
    }

    #[test]
    fn a_draw_is_reported_when_both_stores_are_equal() {
        let mut p = [0; PITS];
        p[0] = 1;
        let mut g = game(p, 1);
        g.stores = [23, 24];
        // Player 2 cannot move, so player 1 keeps the last seed: 24 - 24.
        g.update_result();
        assert_eq!(g.result(), Some(GameResult::Draw));
    }
}
