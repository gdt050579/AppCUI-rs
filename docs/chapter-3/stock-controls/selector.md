# Selector

A selector is a templetize (generics based) control that allows you to select a variant of an enum. 

<img src="img/selector.png" width=300/>

It can be create using `Selector::new(...)` or the `selector!` macro. Using `Selector::new(...)` can be done in two ways:
1. by specifying the type for a variable:
    ```rs
    let s: Selector<T> = Selector::new(...);
    ```

2. by using turbo-fish notation (usually when you don't want to create a separate variable for the control):
    ```rs
    let s = Selector::<T>::new(...);
    ```
**Remarks**: It is important to notice that the `T` type must implement a special trait [EnumSelector](../object-traits/enumselector.md) as well as `Copy`, `Clone`, `Eq` and `PartialEq`.


## Examples

Assuming we have the following enum: `Animal` thet implements the required traits as follows:

```rs
#[derive(Copy,Clone,PartialEq,Eq)]
enum Animal { Cat,Mouse,Dog }

impl EnumSelector for Animal { ... }
```

then we can create a selector object based on this type as follows:

```rs
let s1: Selector<Animal> = Selector::new(Some(Animal::Dog),layout!("..."),selector::Flags::None);
let s2: Selector<Animal> = Selector::new(None,layout!("..."),selector::Flags::AllowNoneVariant);
let s3 = selector!("Animal,value:Dog,x:1,y:1,w:20");
let s4 = selector!("enum: Animal,x:1,y:1,w:20, flags: AllowNoneVariant");
```

A selector supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name   | Type   | Positional parameter                | Purpose                                                                                                                                                                                                                       |
| ---------------- | ------ | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `enum` or `type` | String | **Yes** (first positional parameter) | The name of the generic type parameter used when creating the selector                                                                                                                                                          |
| `flags`          | String | **No**                              | Selector initialization flags                                                                                                                                                                                                 |
| `value`          | String | **No**                              | The initial value of the selector (should be one of the variants of the enum). If not specified, `None` is assume (and you **MUST** also set the `AllowNoneVariant` flag on initalization). If you don't a panic will occur ! |

A selector supports the following initialization flags:
* `selector::Flags::AllowNoneVariant` or `AllowNoneVariant` (for macro initialization) — this allows a selector to hold a `None` value as well. If it is not specified, the value from a selector will always be one of the variants of the generic type.

## Events

To intercept events from a selector, the following trait has to be implemented to the Window that processes the event loop:
```rs
pub trait SelectorEvents<T> {
    fn on_selection_changed(&mut self, handle: Handle<Selector<T>>, value: Option<T>) -> EventProcessStatus {...}
}
```

## Methods

Besides the [Common methods for all Controls](../common_methods.md) a selector also has the following additional methods:

| Method           | Purpose                                                                                                                                 |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `set_value(...)` | Sets the new value associated with the selector. The value will be of type `T` (the type parameter of the selector control).      |
| `clear_value()`  | Sets the new value of the control to `None`. If the flag `AllowNoneVariant` was not set when the control was create, a panic will occur |
| `value()`        | Returns the current value of the control. If the current value is `None` a panic will occur                                             |
| `try_value()`    | Returns an `Option<T>` containint the current value of the control.                                                                     |

**Remarks**: If the flag `AllowNoneVariant` was set, it is recommended to use `try_value()` method. If not, you can **safely** use the `value()` method.

## Key association

The following keys are processed by a `Selector` control if it has focus:

| Key                            | Purpose                                                                                                                                    |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `Space` or `Enter`             | Expands or packs (collapses) the Selector control.                                                                                         |
| `Up`, `Down`, `Left`,  `Right` | Changes the current selected color from the Selector.                                                                                      |
| `PageUp`, `PageDown`           | Navigates through the list of variants page by page. If the control is not expanded, their behavior is similar to the keys `Up` and `Down` |
| `Home`                         | Move the selection to the first variant                                                                                                    |
| `End`                          | Move the selection to the last variant or to `None` if `AllowNoneVariant` flag was set upon initialization                                 |

Besides this using any one of the following keys: `A` to `Z` and/or `0` to `9` will move the selection to the fist variant that starts with that letter (case is ignored). The search starts from the next variant after the current one. This means that if you have multiple variants that starts with letter `G`, pressing `G` multiple times will efectively switch between all of the variants that starts with letter `G`.

When the selector is expanded the following additional keys can be used:

| Key           | Purpose                                                                                                                                                                           |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Ctrl`+`Up`   | Scroll the view to top. If the new view can not show the current selection, move the selection to the previous value so that it would be visible                                  |
| `Ctrl`+`Down` | Scroll the view to bottom. If the new view can not show the current selection, move the selection to the next value so that it would be visible                                   |
| `Escape`      | Collapses the control. If the Selector is already colapsed, this key will not be captured (meaning that one of the Selector ancestors will be responsable with treating this key) |

## Mouse association

The following mouse wheel actions are processed by a `Selector` control:

| Action       | Purpose                                                                                                                                |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| `Wheel Up`   | Selects the previous value. The selection stops at the first value                                                                     |
| `Wheel Down` | Selects the next value. The selection stops at the last value, or at `None` if the `AllowNoneVariant` flag was set upon initialization |

The wheel works both when the selector is collapsed and when it is expanded. When it is expanded, the list scrolls so that the selected value stays visible. Wheel left / right are ignored. The `SelectorEvents::on_selection_changed(...)` event is raised once for every wheel step that changes the value (so it is not raised when the selection is already at either end of the list).

## Example

The following example creates a Window with a Selector that can chose between 4 animals: a cat, a dog, a horse and a mouse. When an animal is being selected the title of the window changes to reflect this.
```rs
use appcui::prelude::*;

#[derive(Copy, Clone, Eq, PartialEq)]
enum Animals {
    Cat,
    Dog,
    Horse,
    Mouse,
}
impl EnumSelector for Animals {
    const COUNT: u32 = 4;

    fn from_index(index: u32) -> Option<Self>
    where
        Self: Sized,
    {
        match index {
            0 => Some(Animals::Cat),
            1 => Some(Animals::Dog),
            2 => Some(Animals::Horse),
            3 => Some(Animals::Mouse),
            _ => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Animals::Cat => "Cat",
            Animals::Dog => "Dog",
            Animals::Horse => "Horse",
            Animals::Mouse => "Mouse",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            Animals::Cat => "A cat is a ...",
            Animals::Dog => "A dog is a ...",
            Animals::Horse => "A horse is a ...",
            Animals::Mouse => "A mouse is a ...",
        }
    }
}

#[Window(events = SelectorEvents<Animals>)]
struct MyWin {}
impl MyWin {
    fn new() -> Self {
        let mut w = Self {
            base: window!("x:1,y:1,w:30,h:8,caption:Win"),
        };
        w.add(selector!("Animals,value:Cat,x:1,y:1,w:26"));
        w
    }
}
impl SelectorEvents<Animals> for MyWin {
    fn on_selection_changed(&mut self, _handle: Handle<Selector<Animals>>, 
                                       value: Option<Animals>) -> EventProcessStatus 
    {
        self.set_title(value.unwrap().name());
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
```