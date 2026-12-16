# Rating

Represents a one-line, focusable control that lets the user pick a whole-number score from 0 to `max` (at most 10), drawn as a row of glyphs:

<img src="img/rating.png" width=300/>

The visual style is controlled by the `type` parameter and the extra decorations by the `flags` parameter.

| Type                    | Filled | Empty | Example (3 of 5) |
| ----------------------- | ------ | ----- | ---------------- |
| `Stars` (default)       | `★`   | `☆`   | `★★★☆☆`       |
| `Circles`               | `●`    | `○`   | `●●●○○`          |
| `Asterix` (plain ASCII) | `*`    | `-`   | `***--`          |
| `Hearts`                | `♥`    | `♡`   | `♥♥♥♡♡`          |

To create a rating use `Rating::new` (with 3 parameters: the initial value, the maximum and a layout) or `Rating::with_type` (with two additional parameters: the visual style and the flags):

```rs
let r1 = Rating::new(3, 5, layout!("x:1,y:1,w:12,h:1"));
let r2 = Rating::with_type(3, 5, layout!("x:1,y:2,w:12,h:1"),
                           rating::Type::Hearts,
                           rating::Flags::ShowValue | rating::Flags::Spaced);
```

or the macro `rating!`

```rs
let r1 = rating!("value:3,max:5,type:Stars,flags:ShowValue+Spaced,x:1,y:1,w:12");
let r2 = rating!("x:1,y:1,w:12"); // value:0, max:5, Stars, no flags
```

A rating supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name | Aliases | Type    | Default | Purpose                                                                                                                                                                                |
| -------------- | ------- | ------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `value`        | `v`     | integer | 0       | The initial value (clamped to 0..=max)                                                                                                                                                 |
| `max`          | `count` | integer | 5       | The largest value (clamped to 1..=10)                                                                                                                                                  |
| `type`         | -       | String  | `Stars` | The visual style: **Stars**, **Circles**, **Asterix** or **Hearts**                                                                                                                    |
| `flags`        | -       | String  | none    | One or more (joined with `+`): **ShowValue** (draw ` 3/5` after the glyphs), **Spaced** (one space between glyphs), **ReadOnly** (display only: not focusable, ignores keys and mouse) |

## Keyboard and mouse

| Input                     | Result                                                           |
| ------------------------- | ---------------------------------------------------------------- |
| Right, Up                 | value + 1, stops at `max`                                        |
| Left, Down                | value - 1, stops at 0                                            |
| Home, Backspace, Delete   | value = 0                                                        |
| End                       | value = `max`                                                    |
| `0`-`9`                   | value = that digit (a digit above `max` changes nothing)         |
| click / drag on glyph *n* | value = *n* (clicking the glyph for the current value clears it) |
| wheel up / down           | value + 1 / - 1                                                  |

Hovering a glyph previews it: the glyphs up to the pointer draw in the hovered symbol color.

## Events

Implement `RatingEvents` on a window to react when the value changes:

```rs
#[Window(events = RatingEvents)]
struct Review {
    stars: Handle<Rating>,
    lb: Handle<Label>,
}

impl RatingEvents for Review {
    fn on_value_changed(&mut self, _h: Handle<Rating>, value: u8) -> EventProcessStatus {
        // update a label, save the score, ...
        EventProcessStatus::Processed
    }
}
```

## Example

The following code creates a window with a rating and a label. Whenever the score changes, the label shows the new value.

```rs
#[Window(events = RatingEvents)]
struct MyWin {
    stars: Handle<Rating>,
    lb: Handle<Label>,
}

impl MyWin {
    fn new() -> Self {
        let mut win = MyWin {
            base: window!("'Review',a:c,w:40,h:8"),
            stars: Handle::None,
            lb: Handle::None,
        };
        win.stars = win.add(rating!("value:3,max:5,flags:ShowValue,x:1,y:2,w:16"));
        win.lb = win.add(label!("'Score: 3/5',x:1,y:1,w:20"));
        win
    }
}

impl RatingEvents for MyWin {
    fn on_value_changed(&mut self, _: Handle<Rating>, value: u8) -> EventProcessStatus {
        let handle = self.lb;
        let l = self.control_mut(handle).unwrap();
        l.set_caption(format!("Score: {value}/5").as_str());
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
```