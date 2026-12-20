# Games

A desktop with five games, each one opened in its own window: Pacman, Tetris, Connect Four, 2048 and Chess.

![Games](../../docs/gallery/img/games/games.gif)

## Run

```bash
cargo run --example games
```

Open a game from the `Example` menu (`Alt+E`). The `Windows` menu arranges the open windows and `Help` > `Exit` closes the application.

## Keys

### Pacman

| Key          | Action                             |
| ------------ | ---------------------------------- |
| `Arrow keys` | Move Pacman                        |
| `P`          | Pause / resume                     |
| `Space`      | Start again after the game is over |

### Tetris

| Key              | Action                                              |
| ---------------- | --------------------------------------------------- |
| `Left` / `Right` | Move the piece                                      |
| `Up`             | Rotate the piece                                    |
| `Down`           | Move the piece down one row                         |
| `Space`          | Drop the piece to the bottom / restart after game over |
| `P`              | Pause / resume                                      |

### Connect Four

| Key         | Action                              |
| ----------- | ----------------------------------- |
| `1` - `7`   | Drop a piece in that column         |
| `Space`     | Restart after the game is over      |

### 2048

| Key                               | Action                         |
| --------------------------------- | ------------------------------ |
| `Arrow keys` or `W` `A` `S` `D`   | Slide the tiles                |
| `Enter` / `Space`                 | Play again after the game ends |
| `R`                               | Restart at any time            |

### Chess

| Key / Mouse  | Action                                             |
| ------------ | -------------------------------------------------- |
| `Left click` | Select a piece, then click a highlighted square to move it |
| `Esc`        | Clear the selection                                |
| `R`          | Reset the board                                    |
