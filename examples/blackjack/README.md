# Blackjack

A single player Blackjack game against the dealer.

## Run

```bash
cargo run --example blackjack
```

## Rules

- You start with 100 chips and every round costs a bet of 10.
- You and the dealer get two cards each. One of the dealer's cards stays hidden until the round is over.
- Aces count as 11 unless that would put the hand over 21, and then they count as 1. Kings, queens and jacks are worth 10.
- Hit to take another card, stand to keep your hand. Going over 21 loses at once.
- After you stand, the dealer draws until the hand is worth 17 or more (the dealer stands on a soft 17). The hand closer to 21 wins.
- A two-card 21 (blackjack) pays 3 to 2. A tie is a push and the bet is returned.
- The game is over when you cannot cover the bet.

## Keys

| Key / Mouse       | Action                              |
| ----------------- | ----------------------------------- |
| `H`               | Hit (take a card)                   |
| `S`               | Stand                               |
| `Enter` / `Space` | Deal the next round (when it ended) |
| `Left click`      | Deal the next round (when it ended) |
| `N`               | Start a new game with 100 chips     |
| `Escape`          | Quit                                |

The rules live in `rules.rs`, without any UI code, and are covered by unit tests (`cargo test --example blackjack`).
