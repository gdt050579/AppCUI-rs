# PropertyGrid

Represents a control that shows the properties of an object as a list of name / value rows and lets the user edit them in place:

<img src="img/propertygrid.png" width=500/>

The properties are sorted by name and organized in collapsible groups (also sorted by name). Each group header shows the name of the group and the number of properties in it. Each value is edited with an editor that matches its type: a text field for strings and numbers, a list for enumerations, a palette for colors, a set of fields for rectangles, and so on.

The property grid does not own the object it shows. It reads the properties through the [Properties](../object-traits/properties.md) trait (usually implemented with `#[derive(Properties)]`), and when the user changes a value it raises an event. The event handler writes the value back into the object.

To create a property grid use `PropertyGrid::new` (with 2 parameters: a layout and the initialization flags):

```rs
let mut grid = PropertyGrid::new(layout!("d:f"), propertygrid::Flags::ScrollBars | propertygrid::Flags::SearchBar);
grid.set_object(&my_object);
```

or the macro `propertygrid!`

```rs
let mut g1 = propertygrid!("d:f,flags:ScrollBars+SearchBar");
let mut g2 = propertygrid!("x:1,y:1,w:40,h:20");
```

A property grid supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name | Type   | Positional parameter | Purpose                                                      |
| -------------- | ------ | -------------------- | ------------------------------------------------------------ |
| `flags`        | String | **No**               | Property grid initialization flags (joined with `+` or `\|`) |

A property grid supports the following initialization flags:

* `propertygrid::Flags::ScrollBars` or `ScrollBars` (for macro initialization) - shows a vertical scroll bar while the property grid has the focus
* `propertygrid::Flags::SearchBar` or `SearchBar` (for macro initialization) - shows a search bar while the property grid has the focus. Typing filters the properties: only those whose name contains the typed text (ignoring case) remain visible

The object to show is set with `set_object(...)` after the property grid is created. It can be any type that implements the [Properties](../object-traits/properties.md) trait:

```rs
#[derive(Properties)]
struct Shape {
    #[Property(group: "General")]
    name: String,
    #[Property(group: "Layout", min: 1, max: 100)]
    width: u32,
    #[Property(group: "Layout", min: 1, max: 100)]
    height: u32,
    #[Property(group: "Look")]
    color: Option<Color>,
}

let shape = Shape { name: String::from("box"), width: 10, height: 5, color: None };
let mut grid = propertygrid!("d:f");
grid.set_object(&shape);
```

## How values are shown

| Property type     | Example                    | Notes                                                                      |
| ----------------- | -------------------------- | -------------------------------------------------------------------------- |
| Bool              | `√ (Yes)` / `x (No)`       |                                                                            |
| Integer, Unsigned | `1,024` / `0x1F` / `25 px` | The format (base, digit grouping, prefix, suffix, ...) is set per property |
| Float             | `1.50`                     | The number of decimals is set per property                                 |
| String            | `Alpha`                    |                                                                            |
| Password          | `******`                   | One `*` for each character                                                 |
| Custom            | `1, 2, 3`                  | A text that the object converts to and from its own type                   |
| Char              | `A \| U+0041`              | The character and its code                                                 |
| Color             | `■ Red`                    | A sample of the color and its name (or `#RRGGBB` for RGB colors)           |
| Key               | `Ctrl+F2`                  |                                                                            |
| Size              | `20 x 10`                  |                                                                            |
| Point             | `(4, -2)`                  |                                                                            |
| Rectangle         | `(1, 2) : 30 x 8`          | Position, then size                                                        |
| Enum              | `Single`                   | The name of the selected value                                             |
| Flags             | `Bold, Underline`          | The names of the selected flags, or `None`                                 |
| Rating            | `★ ★ ★ ☆ ☆`                | Up to 10 stars                                                             |

An **optional** property (for example an `Option<Color>` field) can have no value. It shows `None` and a small toggle (`○` / `●`) on the right side of the row: clicking the toggle switches between `None` and a value. A **read-only** property is shown with a different color and can not be edited.

<img src="img/propertygrid_optional.png" width=500/>

## Editing

Editing starts with `Enter` or `Space`, with a click on the value, or with a double click on the name. Booleans are toggled directly, without an editor. Editors that need more room (enumerations, flags, colors, rectangles and custom properties) open a panel below the row. If there is no room below, the panel opens above the row, and if there is no room above either, over it. If even that is not possible, the editor works on the row alone.

In every editor `Enter` stores the new value and `Escape` cancels the edit. Moving the focus away, scrolling the row out of view or clicking another row also ends the edit and stores the value (except for the rectangle editor, where it cancels the edit).

<img src="img/propertygrid_editors.png" width=500/>

| Property type                                 | Editor                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| String, Integer, Unsigned, Float, Size, Point | A text field. Only the characters that make sense for the type can be typed. Integers accept decimal, `0x` (hexadecimal), `0b` (binary) and `0o` (octal) values and `_` as a digit separator. Sizes are typed as `width x height` and points as `x, y`. Values outside the `min` / `max` limits of the property are rejected.                                                                                                                                                                                                       |
| Password                                      | Characters are added at the end, `Backspace` removes the last one. The text is never shown.                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Custom                                        | A 7-row text panel with word wrapping. `Up` / `Down` move the cursor inside the panel. If there is no room for a panel, the text is edited on the row.                                                                                                                                                                                                                                                                                                                                                                              |
| Char                                          | Two parts: the character and its code. `Left` / `Right` switch between them. On the character part, typing a character replaces it. On the code part, hex digits are added to the code, `Backspace` removes the last digit, `Up` / `Down` change the code by 1 and `PageUp` / `PageDown` by 256.                                                                                                                                                                                                                                    |
| Color                                         | A palette with the 16 colors and a **Transparent** check box. Arrow keys move in the palette, `Home` / `End` select the first / last color, typing a letter jumps to the next color whose name starts with it, `Space` (on Transparent) toggles transparency. With the `TRUE_COLORS` feature, `Tab` switches between the palette (**PAL**) and an **RGB** page with a bar for each channel: `Up` / `Down` select a channel, `Left` / `Right` change it by 1, `PageUp` / `PageDown` by 16, and the mouse can click or drag on a bar. |
| Key                                           | Shows `Press a key...`. The next key combination that is pressed becomes the value.                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Enum                                          | A list with all the values. `Up` / `Down`, `PageUp` / `PageDown` and `Home` / `End` move the selection, typing a letter jumps to the next value that starts with it, and a click on a value selects it and stores it.                                                                                                                                                                                                                                                                                                               |
| Flags                                         | A list of check boxes. `Space` or a click toggles a flag.                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Rectangle                                     | A panel with four fields (X, Y, Width and Height). `Up` / `Down`, `Tab` / `Shift+Tab`, the mouse wheel or a click select a field. Digits are added to the field, `Backspace` removes the last one, and `-` (in an empty X or Y field) makes the value negative. Width and height must be greater than 0.                                                                                                                                                                                                                            |
| Rating                                        | `Left` / `Right` change the value by one star, `Home` / `End` select 0 / all stars. A click on a star sets the value directly.                                                                                                                                                                                                                                                                                                                                                                                                      |

When an enumeration, a flags set or a color is edited on the row (without a panel), the value is shown between `◄` and `►`: `Left` / `Right` (or `-` / `+`) and clicks on the arrows go to the previous / next value.

If a new value can not be stored (for example a number outside its range, or an error returned by the object), the error message is shown in place of the value until the next key or mouse press, and the `on_property_update_error` event is raised.

## Events

To intercept events from a property grid, the following trait has to be implemented on the Window that processes the event loop:

```rs
pub trait PropertyGridEvents {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_property_selected(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_object_changed(&mut self, handle: Handle<PropertyGrid>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_property_update_error(&mut self, handle: Handle<PropertyGrid>, id: PropertyId, error: &str) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
```

These methods have the following purpose:

* `on_property_changed(...)` - called when the user changes the value of a property. The new value is held by the property grid until `apply_change(...)` is called (usually from this method). If it is not applied, the grid keeps showing the old value and the change is dropped at the next change.
* `on_property_selected(...)` - called when another property becomes the current one (by keyboard, mouse or search). It is not called when a group header becomes the current row.
* `on_object_changed(...)` - called after `set_object(...)` has read the properties of the new object.
* `on_property_update_error(...)` - called when a new value is rejected, either by the editor or by the object's `set` method. `error` is the message (the same message is also shown in the property grid).

Since the property grid does not own the object, the usual way to store a change is to call `apply_change(...)` from `on_property_changed(...)`, giving it the object through `Window::update_control_with(...)`:

```rs
impl PropertyGridEvents for MyWin {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut self.shape, |grid, shape| grid.apply_change(id, shape));
        EventProcessStatus::Processed
    }
}
```

## Methods

Besides the [Common methods for all Controls](../common_methods.md) a property grid also has the following additional methods:

| Method                 | Purpose                                                                                                                                                                                                                                                                                                                                                 |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_object(...)`      | Shows the properties of a new object. An edit in progress is cancelled, a change that was not applied is dropped and the error message is cleared. If the new object has the same type (the same descriptors) as the previous one, the current row, the scroll position and the collapsed groups are kept. Raises `on_object_changed`.                  |
| `refresh(...)`         | Reads again all the values of the object that is shown (for example after the program changed it). An edit in progress is kept. Returns `false` if the object given is of another type.                                                                                                                                                                 |
| `update_property(...)` | Reads again the value of a single property, identified by its `PropertyId`. If that property is being edited, its value is not changed. Returns `false` if the object is of another type or has no such property.                                                                                                                                       |
| `apply_change(...)`    | Stores the change the user made to a property into the object (by calling the `set` method of the `Properties` trait) and then reads all the values again, so that values that depend on the changed one are updated as well. If `set` returns an error, it is shown to the user and `on_property_update_error` is raised. Returns the result of `set`. |
| `flags()`              | Returns the initialization flags of the property grid.                                                                                                                                                                                                                                                                                                  |

`refresh(...)` and `update_property(...)` are meant for objects that change by themselves (for example a simulation that moves an object). For a structure that uses `#[derive(Properties)]`, the `PropertyId` of each property is available as a constant (a field `position` has the id `Self::POSITION`):

```rs
self.settings.position = new_position;
let h = self.grid;
let _ = Window::update_control_with(h, &self.settings, |g, s| g.update_property(Settings::POSITION, s));
```

## Key association

The following keys are processed by a property grid control if it has focus (and no editor is active):

| Key                       | Purpose                                                                                                                                    |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `Up`, `Down`              | Moves to the previous / next row                                                                                                           |
| `PageUp`, `PageDown`      | Moves one page up / down                                                                                                                   |
| `Home`, `End`             | Moves to the first / last row                                                                                                              |
| `Ctrl+Alt+Up`             | Scrolls the view up by one row, without changing the current row                                                                           |
| `Ctrl+Alt+Down`           | Scrolls the view down by one row, without changing the current row                                                                         |
| `Enter`, `Space`          | On a group header: collapses or expands the group. On a property: starts editing it (or toggles a boolean)                                 |
| `Delete`                  | Sets an optional property to `None`                                                                                                        |
| `Ctrl+Left`, `Ctrl+Right` | Enters the column resize mode. In this mode `Left` / `Right` make the name column narrower / wider and `Escape` (or any other key) ends it |
| Any character             | If the `SearchBar` flag is set, the character is added to the search text and the properties are filtered                                  |

The mouse can also be used:

| Action                                                           | Result                                                            |
| ---------------------------------------------------------------- | ----------------------------------------------------------------- |
| Click on a row                                                   | Makes it the current row                                          |
| Click on a value                                                 | Starts editing it (a click on a star of a rating sets that value) |
| Double click on a name                                           | Starts editing the property                                       |
| Click on `▼` / `►` of a group, or double click on a group header | Collapses / expands the group                                     |
| Click on the `○` / `●` toggle                                    | Switches an optional property between `None` and a value          |
| Drag the separator between the columns                           | Changes the width of the name column                              |
| Double click on the separator                                    | Fits the name column to the longest name                          |
| Mouse wheel                                                      | Scrolls the view                                                  |

## Example

The following code creates a window with a property grid that shows and edits the settings of a shape. The window keeps the object and writes every change back into it.

```rs
use appcui::prelude::*;

#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq)]
enum Border {
    None,
    Single,
    Double,
    #[Property(name: "Rounded corners")]
    Rounded,
}

#[derive(Properties)]
struct Shape {
    #[Property(group: "General")]
    name: String,
    #[Property(group: "General")]
    visible: bool,
    #[Property(group: "Layout")]
    position: Point,
    #[Property(group: "Layout", min: 1, max: 100)]
    width: u32,
    #[Property(group: "Layout", min: 1, max: 100)]
    height: u32,
    #[Property(group: "Look")]
    color: Option<Color>,
    #[Property(group: "Look", type: enum)]
    border: Border,
    #[Property(group: "Look", type: rating(5))]
    quality: u8,
}

#[Window(events = PropertyGridEvents)]
struct MyWin {
    shape: Shape,
}

impl MyWin {
    fn new() -> Self {
        let mut w = Self {
            base: window!("'Shape',a:c,w:50,h:16"),
            shape: Shape {
                name: String::from("box"),
                visible: true,
                position: Point::new(2, 3),
                width: 10,
                height: 5,
                color: None,
                border: Border::Single,
                quality: 3,
            },
        };
        let mut grid = propertygrid!("d:f,flags:ScrollBars+SearchBar");
        grid.set_object(&w.shape);
        w.add(grid);
        w
    }
}

impl PropertyGridEvents for MyWin {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: propertygrid::PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut self.shape, |grid, shape| grid.apply_change(id, shape));
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
```

A larger example (a bouncing ball whose settings are edited in a property grid while it moves) can be found in `examples/propertygrid`.
