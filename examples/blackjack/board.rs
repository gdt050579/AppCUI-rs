use crate::rules::{hand_value, Card, Game, Outcome, Phase, BET, START_CHIPS};
use appcui::prelude::*;

const CARD_W: i32 = 7;
const CARD_H: i32 = 5;
const CARD_STEP: i32 = 8;
const LEFT: i32 = 3;
const DEALER_Y: i32 = 3;
const PLAYER_Y: i32 = 12;

#[CustomControl(overwrite: OnPaint+OnKeyPressed+OnMouseEvent)]
pub struct Table {
    game: Game,
}

impl Table {
    pub fn new() -> Self {
        Self {
            base: ControlBase::new(layout!("d:f"), true),
            game: Game::new(&mut rand::thread_rng()),
        }
    }
    fn next_round(&mut self) {
        if self.game.is_broke() {
            dialogs::message("Game over", &format!("You are out of chips. You start again with {START_CHIPS}."));
            self.game = Game::new(&mut rand::thread_rng());
        } else {
            self.game.deal(&mut rand::thread_rng());
        }
    }
    fn paint_card(&self, surface: &mut Surface, x: i32, y: i32, card: Option<&Card>) {
        let rect = Rect::with_size(x, y, CARD_W as u16, CARD_H as u16);
        match card {
            Some(c) => {
                let color = if c.is_red() { Color::Red } else { Color::Black };
                let attr = CharAttribute::with_color(color, Color::White);
                surface.fill_rect(rect, Character::new(' ', color, Color::White, CharFlags::None));
                surface.draw_rect(rect, LineType::Single, attr);
                surface.write_string(x + 1, y + 1, c.rank_name(), attr, false);
                surface.write_string(x + CARD_W / 2, y + CARD_H / 2, &c.suit_char().to_string(), attr, false);
            }
            None => {
                surface.fill_rect(rect, Character::new('░', Color::Aqua, Color::Blue, CharFlags::None));
                surface.draw_rect(rect, LineType::Single, CharAttribute::with_color(Color::White, Color::Blue));
            }
        }
    }
    fn paint_hand(&self, surface: &mut Surface, y: i32, cards: &[Card], hide_second: bool) {
        for (i, card) in cards.iter().enumerate() {
            let hidden = hide_second && i == 1;
            self.paint_card(surface, LEFT + i as i32 * CARD_STEP, y, if hidden { None } else { Some(card) });
        }
    }
}

impl OnPaint for Table {
    fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
        surface.clear(char!("' ',white,darkgreen"));
        let label = CharAttribute::with_color(Color::White, Color::DarkGreen);
        let hidden = self.game.dealer_hidden();
        let dealer_total = if hidden {
            format!("Dealer: {}", hand_value(&self.game.dealer()[..1]))
        } else {
            format!("Dealer: {}", hand_value(self.game.dealer()))
        };
        surface.write_string(LEFT, DEALER_Y - 2, &dealer_total, label, false);
        self.paint_hand(surface, DEALER_Y, self.game.dealer(), hidden);

        let player_total = format!("You: {}", hand_value(self.game.player()));
        surface.write_string(LEFT, PLAYER_Y - 2, &player_total, label, false);
        self.paint_hand(surface, PLAYER_Y, self.game.player(), false);

        surface.write_string(
            40,
            1,
            &format!("Chips: {}   Bet: {}", self.game.chips(), BET),
            CharAttribute::with_color(Color::Yellow, Color::DarkGreen),
            false,
        );
        let (message, help) = match self.game.phase() {
            Phase::Playing => ("Your move".to_string(), "H: hit   S: stand   N: new game   Esc: quit"),
            Phase::Finished(outcome) => (
                format!("{} ({:+} chips)", outcome.message(), outcome.payout(BET)),
                "Enter/Space: deal again   N: new game   Esc: quit",
            ),
        };
        let attr = match self.game.phase() {
            Phase::Finished(Outcome::DealerWins) | Phase::Finished(Outcome::PlayerBusts) => Color::Red,
            Phase::Finished(Outcome::Push) | Phase::Playing => Color::White,
            Phase::Finished(_) => Color::Yellow,
        };
        surface.write_string(LEFT, 19, &message, CharAttribute::with_color(attr, Color::DarkGreen), false);
        surface.write_string(LEFT, 20, help, CharAttribute::with_color(Color::Silver, Color::DarkGreen), false);
    }
}

impl OnKeyPressed for Table {
    fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
        let playing = self.game.phase() == Phase::Playing;
        match key.value() {
            key!("H") if playing => self.game.hit(),
            key!("S") if playing => self.game.stand(),
            key!("Enter") | key!("Space") if !playing => self.next_round(),
            key!("N") => self.game = Game::new(&mut rand::thread_rng()),
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }
}

impl OnMouseEvent for Table {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        // a click on the table plays the obvious move: deal again once the round is over
        if let MouseEvent::Released(_) = event {
            if self.game.phase() != Phase::Playing {
                self.next_round();
                return EventProcessStatus::Processed;
            }
        }
        EventProcessStatus::Ignored
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}
