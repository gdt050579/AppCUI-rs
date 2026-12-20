//! Game rules of Breakout, without any UI code.
//!
//! The board is `WIDTH x HEIGHT` cells. Positions and speeds are fixed-point
//! integers (`UNIT` per cell), so the game does not depend on the terminal size:
//! the scenes only scale the result when they paint it.

pub const WIDTH: i32 = 40;
pub const HEIGHT: i32 = 24;
pub const UNIT: i32 = 100;
pub const COLS: usize = 10;
pub const ROWS: usize = 6;
pub const BRICK_W: i32 = WIDTH / COLS as i32;
pub const BRICKS_TOP: i32 = 3;
pub const PADDLE_Y: i32 = HEIGHT - 2;
pub const PADDLE_W: i32 = 8;
pub const LIVES: u8 = 3;
pub const LAST_LEVEL: u8 = 5;

const BASE_SPEED: i32 = 28;
const SPEED_STEP: i32 = 4;
const POINTS_PER_BRICK: u32 = 10;

const LEVELS: [[&str; ROWS]; LAST_LEVEL as usize] = [
    ["..........", "##########", "##########", "##########", "..........", ".........."],
    ["#.#.#.#.#.", ".#.#.#.#.#", "#.#.#.#.#.", ".#.#.#.#.#", "..........", ".........."],
    ["....##....", "...####...", "..######..", ".########.", "##########", ".........."],
    ["##########", "..........", "##########", "..........", "##########", ".........."],
    ["##########", "#.######.#", "##########", "#.######.#", "##########", "##########"],
];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Event {
    None,
    BrickHit,
    LifeLost,
    LevelCleared,
    GameOver,
    Won,
}

fn isqrt(value: i32) -> i32 {
    let mut x = (value as f64).sqrt() as i32;
    while x * x > value {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= value {
        x += 1;
    }
    x
}

#[derive(Clone)]
pub struct Breakout {
    bricks: [[bool; COLS]; ROWS],
    bricks_left: u32,
    paddle_x: i32,
    ball_x: i32,
    ball_y: i32,
    vx: i32,
    vy: i32,
    launched: bool,
    level: u8,
    lives: u8,
    score: u32,
}

impl Breakout {
    pub fn new() -> Self {
        let mut game = Self {
            bricks: [[false; COLS]; ROWS],
            bricks_left: 0,
            paddle_x: WIDTH * UNIT / 2,
            ball_x: 0,
            ball_y: 0,
            vx: 0,
            vy: 0,
            launched: false,
            level: 1,
            lives: LIVES,
            score: 0,
        };
        game.build_level();
        game
    }
    pub fn level(&self) -> u8 {
        self.level
    }
    pub fn lives(&self) -> u8 {
        self.lives
    }
    pub fn score(&self) -> u32 {
        self.score
    }
    pub fn has_brick(&self, row: usize, col: usize) -> bool {
        self.bricks[row][col]
    }
    pub fn is_launched(&self) -> bool {
        self.launched
    }
    /// Center of the paddle, in cells.
    pub fn paddle_center(&self) -> i32 {
        self.paddle_x / UNIT
    }
    /// Position of the ball, in cells.
    pub fn ball(&self) -> (i32, i32) {
        (self.ball_x / UNIT, self.ball_y / UNIT)
    }
    fn speed(&self) -> i32 {
        BASE_SPEED + (self.level as i32 - 1) * SPEED_STEP
    }
    fn build_level(&mut self) {
        self.bricks_left = 0;
        for (r, line) in LEVELS[self.level as usize - 1].iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                self.bricks[r][c] = ch == '#';
                self.bricks_left += (ch == '#') as u32;
            }
        }
        self.reset_ball();
    }
    fn reset_ball(&mut self) {
        self.launched = false;
        self.vx = 0;
        self.vy = 0;
        self.rest_ball_on_paddle();
    }
    fn rest_ball_on_paddle(&mut self) {
        self.ball_x = self.paddle_x;
        self.ball_y = PADDLE_Y * UNIT - 1;
    }
    fn paddle_limits(&self) -> (i32, i32) {
        let half = PADDLE_W * UNIT / 2;
        (half, WIDTH * UNIT - half)
    }
    /// Moves the paddle to `center` (in cells) and keeps it on the board.
    pub fn set_paddle_center(&mut self, center: i32) {
        self.set_paddle_fixed(center * UNIT + UNIT / 2);
    }
    pub fn move_paddle(&mut self, cells: i32) {
        self.set_paddle_fixed(self.paddle_x + cells * UNIT);
    }
    fn set_paddle_fixed(&mut self, x: i32) {
        let (min, max) = self.paddle_limits();
        self.paddle_x = x.clamp(min, max);
        if !self.launched {
            self.rest_ball_on_paddle();
        }
    }
    /// Starts the ball. The direction alternates with the level.
    pub fn launch(&mut self) {
        if self.launched {
            return;
        }
        let speed = self.speed();
        self.vx = if self.level % 2 == 1 { speed / 3 } else { -speed / 3 };
        self.vy = -isqrt(speed * speed - self.vx * self.vx);
        self.launched = true;
    }
    /// Keeps the paddle and the ball inside the board.
    pub fn clamp(&mut self) {
        self.set_paddle_fixed(self.paddle_x);
        self.ball_x = self.ball_x.clamp(0, WIDTH * UNIT - 1);
        self.ball_y = self.ball_y.clamp(0, HEIGHT * UNIT - 1);
    }
    /// The brick under a fixed-point position, if the position is in the brick area.
    fn brick_cell(x: i32, y: i32) -> Option<(usize, usize)> {
        let col = x.div_euclid(UNIT * BRICK_W);
        let row = y.div_euclid(UNIT) - BRICKS_TOP;
        if (0..COLS as i32).contains(&col) && (0..ROWS as i32).contains(&row) {
            Some((row as usize, col as usize))
        } else {
            None
        }
    }
    /// Advances the game by one tick.
    pub fn step(&mut self) -> Event {
        if !self.launched {
            return Event::None;
        }
        let (old_x, old_y) = (self.ball_x, self.ball_y);
        self.ball_x += self.vx;
        self.ball_y += self.vy;

        // walls
        let right = WIDTH * UNIT - 1;
        if self.ball_x < 0 {
            self.ball_x = -self.ball_x;
            self.vx = self.vx.abs();
        } else if self.ball_x > right {
            self.ball_x = 2 * right - self.ball_x;
            self.vx = -self.vx.abs();
        }
        self.ball_x = self.ball_x.clamp(0, right);
        if self.ball_y < 0 {
            self.ball_y = -self.ball_y;
            self.vy = self.vy.abs();
        }

        // paddle
        let paddle_top = PADDLE_Y * UNIT;
        if self.vy > 0 && old_y < paddle_top && self.ball_y >= paddle_top {
            let reach = PADDLE_W * UNIT / 2 + UNIT / 2;
            let offset = self.ball_x - self.paddle_x;
            if offset.abs() <= reach {
                let speed = self.speed();
                // the center sends the ball straight up, the edges at a sharp angle
                self.vx = speed * 4 / 5 * offset.clamp(-reach, reach) / reach;
                self.vy = -isqrt(speed * speed - self.vx * self.vx);
                self.ball_y = paddle_top - 1;
            }
        }

        // bricks
        if let Some((row, col)) = Self::brick_cell(self.ball_x, self.ball_y) {
            if self.bricks[row][col] {
                self.bricks[row][col] = false;
                self.bricks_left -= 1;
                self.score += POINTS_PER_BRICK * self.level as u32;
                // bounce on the side that was crossed and go back to where the ball came from
                match Self::brick_cell(old_x, old_y) {
                    Some((old_row, old_col)) if old_row == row && old_col != col => self.vx = -self.vx,
                    _ => self.vy = -self.vy,
                }
                self.ball_x = old_x;
                self.ball_y = old_y;
                if self.bricks_left == 0 {
                    return self.next_level();
                }
                return Event::BrickHit;
            }
        }

        // the ball is lost
        if self.ball_y >= HEIGHT * UNIT {
            self.lives -= 1;
            self.reset_ball();
            return if self.lives == 0 { Event::GameOver } else { Event::LifeLost };
        }
        Event::None
    }
    fn next_level(&mut self) -> Event {
        if self.level == LAST_LEVEL {
            self.reset_ball();
            return Event::Won;
        }
        self.level += 1;
        self.build_level();
        Event::LevelCleared
    }
}

impl Default for Breakout {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launched_ball(game: &mut Breakout, x: i32, y: i32, vx: i32, vy: i32) {
        game.launched = true;
        game.ball_x = x;
        game.ball_y = y;
        game.vx = vx;
        game.vy = vy;
    }

    #[test]
    fn a_new_game_starts_on_the_first_level_with_three_lives() {
        let g = Breakout::new();
        assert_eq!((g.level(), g.lives(), g.score()), (1, LIVES, 0));
        assert_eq!(g.bricks_left, 30);
        assert!(!g.is_launched());
        assert_eq!(g.ball().0, g.paddle_center());
    }

    #[test]
    fn the_ball_stays_on_the_paddle_until_it_is_launched() {
        let mut g = Breakout::new();
        g.move_paddle(-5);
        assert_eq!(g.step(), Event::None);
        assert_eq!(g.ball().0, g.paddle_center());
        g.launch();
        assert!(g.is_launched());
        assert!(g.vy < 0);
    }

    #[test]
    fn the_paddle_cannot_leave_the_board() {
        let mut g = Breakout::new();
        g.move_paddle(-100);
        assert_eq!(g.paddle_center(), PADDLE_W / 2);
        g.move_paddle(200);
        assert_eq!(g.paddle_center(), WIDTH - PADDLE_W / 2);
        g.set_paddle_center(-30);
        assert_eq!(g.paddle_center(), PADDLE_W / 2);
    }

    #[test]
    fn the_ball_bounces_off_the_side_and_top_walls() {
        let mut g = Breakout::new();
        launched_ball(&mut g, 10, 20 * UNIT, -30, -10);
        g.step();
        assert!(g.vx > 0 && g.ball_x >= 0);

        launched_ball(&mut g, WIDTH * UNIT - 5, 20 * UNIT, 30, -10);
        g.step();
        assert!(g.vx < 0 && g.ball_x < WIDTH * UNIT);

        launched_ball(&mut g, 20 * UNIT, 5, 0, -30);
        g.step();
        assert!(g.vy > 0 && g.ball_y >= 0);
    }

    #[test]
    fn where_the_ball_hits_the_paddle_sets_the_angle() {
        let top = PADDLE_Y * UNIT - 5;
        let mut g = Breakout::new();
        g.set_paddle_center(20);
        let center = g.paddle_x;

        launched_ball(&mut g, center, top, 0, 30);
        g.step();
        assert_eq!(g.vx, 0);
        assert!(g.vy < 0);

        launched_ball(&mut g, center + 300, top, 0, 30);
        g.step();
        let right = g.vx;
        launched_ball(&mut g, center - 300, top, 0, 30);
        g.step();
        assert!(right > 0 && g.vx < 0);
        assert_eq!(right, -g.vx);
        assert!(g.vy < 0);
    }

    #[test]
    fn a_ball_that_misses_the_paddle_is_lost() {
        let mut g = Breakout::new();
        g.set_paddle_center(4);
        launched_ball(&mut g, 30 * UNIT, PADDLE_Y * UNIT - 5, 0, 30);
        assert_eq!(g.step(), Event::None);
        let mut event = Event::None;
        for _ in 0..200 {
            event = g.step();
            if event != Event::None {
                break;
            }
        }
        assert_eq!(event, Event::LifeLost);
        assert_eq!(g.lives(), LIVES - 1);
        assert!(!g.is_launched());
    }

    #[test]
    fn the_game_ends_after_the_last_life() {
        let mut g = Breakout::new();
        g.lives = 1;
        launched_ball(&mut g, 30 * UNIT, HEIGHT * UNIT - 5, 0, 30);
        g.set_paddle_center(4);
        assert_eq!(g.step(), Event::GameOver);
        assert_eq!(g.lives(), 0);
    }

    #[test]
    fn a_brick_breaks_on_one_hit_and_adds_points() {
        let mut g = Breakout::new();
        // level 1 has bricks on rows 1 to 3 of the grid, and none on rows 0 and 4
        assert!(g.has_brick(3, 3));
        let x = 3 * BRICK_W * UNIT + BRICK_W * UNIT / 2;
        let y = (BRICKS_TOP + 4) * UNIT + 10;
        launched_ball(&mut g, x, y, 0, -30);
        assert_eq!(g.step(), Event::BrickHit);
        assert!(!g.has_brick(3, 3));
        assert_eq!(g.bricks_left, 29);
        assert_eq!(g.score(), POINTS_PER_BRICK);
        assert!(g.vy > 0, "the ball bounces back");
        assert!(
            Breakout::brick_cell(g.ball_x, g.ball_y).is_none_or(|(r, c)| !g.bricks[r][c]),
            "it is not left inside a brick"
        );
    }

    #[test]
    fn a_side_hit_reverses_the_horizontal_speed() {
        let mut g = Breakout::new();
        // the first row of level 2 is "#.#.#.#.#.": a brick in column 0, a gap in column 1
        g.level = 2;
        g.build_level();
        assert!(g.has_brick(0, 0) && !g.has_brick(0, 1));
        launched_ball(&mut g, BRICK_W * UNIT + 5, BRICKS_TOP * UNIT + 50, -20, 0);
        assert_eq!(g.step(), Event::BrickHit);
        assert!(!g.has_brick(0, 0));
        assert!(g.vx > 0);
        assert_eq!(g.vy, 0);
    }

    #[test]
    fn clearing_the_last_brick_starts_a_faster_level() {
        let mut g = Breakout::new();
        let speed = g.speed();
        g.bricks = [[false; COLS]; ROWS];
        g.bricks[2][5] = true;
        g.bricks_left = 1;
        launched_ball(&mut g, 5 * BRICK_W * UNIT + 100, (BRICKS_TOP + 3) * UNIT + 10, 0, -30);
        assert_eq!(g.step(), Event::LevelCleared);
        assert_eq!(g.level(), 2);
        assert!(g.speed() > speed);
        assert!(!g.is_launched());
        assert_eq!(g.bricks_left, 20);
        assert_eq!(g.lives(), LIVES);
    }

    #[test]
    fn clearing_the_last_level_wins() {
        let mut g = Breakout::new();
        g.level = LAST_LEVEL;
        g.bricks = [[false; COLS]; ROWS];
        g.bricks[2][5] = true;
        g.bricks_left = 1;
        launched_ball(&mut g, 5 * BRICK_W * UNIT + 100, (BRICKS_TOP + 3) * UNIT + 10, 0, -30);
        assert_eq!(g.step(), Event::Won);
        assert_eq!(g.level(), LAST_LEVEL);
    }

    #[test]
    fn the_ball_never_gets_stuck_or_leaves_the_board() {
        // a paddle that always follows the ball plays a whole game
        let mut g = Breakout::new();
        let mut events = 0;
        for tick in 0..200_000 {
            if !g.is_launched() {
                g.launch();
            }
            let target = g.ball().0 + if tick % 7 < 3 { 1 } else { -1 };
            g.set_paddle_center(target);
            if g.step() != Event::None {
                events += 1;
            }
            let (x, y) = g.ball();
            assert!((0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y), "ball at {x},{y}");
            assert!(
                Breakout::brick_cell(g.ball_x, g.ball_y).is_none_or(|(r, c)| !g.bricks[r][c]),
                "ball inside a brick"
            );
            if g.lives() == 0 {
                break;
            }
        }
        assert!(events > 0);
    }
}
