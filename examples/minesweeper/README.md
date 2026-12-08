# Minesweeper

A Minesweeper game: reveal every cell that does not hide a mine, using the numbers that count the mines around each cell.

![Minesweeper](../../docs/gallery/img/games/minesweeper.gif)

## Run

```bash
cargo run --example minesweeper
```

Start a game from the `Game` menu (`Alt+G`) by picking a difficulty: Easy, Medium, Hard or Extreme.

## Keys

| Key / Mouse   | Action                               |
| ------------- | ------------------------------------ |
| `Arrow keys`  | Move the cursor                      |
| `Space`       | Reveal the cell under the cursor     |
| `F`           | Put a flag on the cell or remove it  |
| `Left click`  | Reveal a cell                        |
| `Right click` | Put a flag on a cell or remove it    |
| `Esc`         | Exit                                 |
