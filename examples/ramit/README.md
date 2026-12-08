# Ram-It

A version of the Atari game Ram-It: colored bars grow toward the center from both sides, and you shoot them back from the middle before they reach it.

![Ram-It](../../docs/gallery/img/games/ramit.gif)

## Run

```bash
cargo run --example ramit
```

## Keys

| Key              | Action                                                   |
| ---------------- | -------------------------------------------------------- |
| `Up` / `Down`    | Move the ram up / down                                   |
| `Left` / `Right` | Turn the ram toward the left / right side                |
| `Space`          | Start the game / fire / restart after game over          |
| `Esc`            | Pause; while paused, `Esc` goes back to the start screen |
| Any key          | Resume a paused game (any key except `Esc`)              |
