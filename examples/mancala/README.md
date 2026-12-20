# Mancala (Oware)

A two player Mancala game (the Oware, Abapa variant) where both players share the same keyboard or mouse.

## Run

```bash
cargo run --example mancala
```

## Rules

- Each player owns the row of six pits closest to them. Every pit starts with four seeds.
- A move picks up all the seeds of one of your pits and sows them one by one, counterclockwise. When a pit holds 12 or more seeds, the pit that is sown is skipped.
- If the last seed lands in an opponent pit that now holds two or three seeds, those seeds are captured. The pits before it are captured too, as long as they hold two or three seeds and belong to the opponent.
- A capture that would take every seed of the opponent is not made.
- When the opponent has no seeds, you have to play a move that gives them seeds, if there is one.
- The first player to capture 25 seeds wins. If a player cannot move, each player keeps the seeds on their own side. Equal stores are a draw.

## Keys

| Key / Mouse         | Action                         |
| ------------------- | ------------------------------ |
| `Left` / `Right`    | Choose a pit                   |
| `Enter` / `Space`   | Sow the chosen pit             |
| `Left click`        | Sow the pit under the mouse    |
| `N`                 | Start a new game               |
| `Escape`            | Quit                           |

The rules live in `rules.rs`, without any UI code, and are covered by unit tests (`cargo test --example mancala`).
