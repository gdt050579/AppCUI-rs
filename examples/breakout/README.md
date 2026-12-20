# Breakout

A playable Breakout game built only with `App::scene_app` (no windows, no controls). It shows timer-driven updates, keyboard and mouse movement of one object, `SceneSize::Fit`, and level changes.

## Run

```bash
cargo run --example breakout
```

## Gameplay

- A paddle at the bottom, a ball, and rows of bricks at the top. The ball starts on the paddle and is launched with `Space`.
- The ball bounces off the side and top walls, the paddle and the bricks. Where it hits the paddle sets the bounce angle: the center sends it straight up, the edges at a sharp angle.
- A brick breaks on one hit and adds `10 x level` points.
- Missing the ball loses a life. You start with 3, and at 0 the game ends.
- Clearing all bricks starts the next level, with a new layout and a faster ball. Clear level 5 to win.
- The high score is kept while the application runs.

## Keys

| Key / Mouse              | Action                                       |
| ------------------------ | -------------------------------------------- |
| `Left` / `Right`, `A` / `D` | Move the paddle                           |
| Mouse move               | The paddle follows the mouse horizontally    |
| `Space` or mouse click   | Launch the ball                              |
| `Enter`                  | Start (menu) or play again (end screen)      |
| `Q`                      | Quit from the menu and the end screen        |
| `Escape`                 | Quit                                         |

## How it is built

- `logic.rs` has the rules with no UI code. Positions and speeds are fixed-point integers on a 40 x 24 board, so the speed does not depend on the terminal size. It has unit tests: `cargo test --example breakout`.
- `play_scene.rs` calls the logic once per frame from `on_update` (60 fps), and paints the board scaled by the factor `SceneSize::Fit` gives, taken from `ctx.scene_size()`.
- `menu_scene.rs` and `end_scene.rs` are the other two scenes. Values that more than one scene needs (score, lives, level, high score) are in `GameData`; the board stays in the play scene, and `on_enter` builds it.
