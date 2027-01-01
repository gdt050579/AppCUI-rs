# VirtualListBox

A virtual list box shows very large lists of text items (millions of items) without keeping them in memory. It does not own its items: it only knows how many there are, and asks the application for the ones that become visible.

<img src="img/virtuallistbox.png" width=300/>

It can be created using the `VirtualListBox::new(...)` method or with the `virtuallistbox!` macro.

```rs
let l1 = VirtualListBox::new(1_000_000, layout!("d:f"), virtuallistbox::Flags::ScrollBars);
let l2 = virtuallistbox!("count: 1000000, d:f, flags: ScrollBars");
let l3 = virtuallistbox!("c: 244, d:f, flags: ScrollBars+CheckBoxes+LargeIcons+MultiLine, mih: 3");
let l4 = virtuallistbox!("c: 100, x:1, y:1, w:40, h:10, lt: '... loading', et: '<failed to load>', em: 'No records'");
```

A virtual list box supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name              | Type    | Positional parameter | Purpose                                                                                                                  |
| --------------------------- | ------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `count` or `c`              | Numeric | **No**               | The number of items. If not provided the default value is 0. It can be changed later with `set_count(...)`.              |
| `flags`                     | String  | **No**               | Virtual list box initialization flags                                                                                    |
| `index` or `selected_index` | Numeric | **No**               | The index of the current item (it should be a value between 0 and the number of items - 1)                               |
| `mih` or `max-item-height`  | Numeric | **No**               | The maximum number of lines an item can have (between 1 and 255, default 32). Only used with `MultiLine` or `WordWrap`.  |
| `em` or `empty-message`     | String  | **No**               | A message that will be displayed (centered) when the list has no items.                                                  |
| `lt` or `loading-text`      | String  | **No**               | The text shown for items that were requested but not provided yet. If not provided, `Loading ...` is used.               |
| `et` or `error-text`        | String  | **No**               | The text shown for items marked as failed (with `set_item_error(...)`). If not provided, `<error>` is used.               |

A virtual list box supports the following initialization flags:
* `virtuallistbox::Flags::ScrollBars` or `ScrollBars` (for macro initialization) - this enables a set of scrollbars that can be used to navigate through the list of items. The scrollbars are visible only when the control has focus
* `virtuallistbox::Flags::CheckBoxes` or `CheckBoxes` (for macro initialization) - this adds a check box in front of every item. The check state of every item is kept by the control (see [Check boxes](#check-boxes)).
* `virtuallistbox::Flags::HighlightSelectedItemWhenInactive` or `HighlightSelectedItemWhenInactive` (for macro initialization) - this will highlight the current item even when the list does not have focus.
* `virtuallistbox::Flags::MultiLine` or `MultiLine` (for macro initialization) - new line characters (`\n` or `\r\n`) split an item into several lines. Without this flag, an item has one line and a new line is shown as `↵`.
* `virtuallistbox::Flags::WordWrap` or `WordWrap` (for macro initialization) - lines that are wider than the list are wrapped (at word boundaries when possible). When the list is resized, the items are wrapped again.
* `virtuallistbox::Flags::SmallIcons` or `SmallIcons` (for macro initialization) - shows a one character icon in front of every item.
* `virtuallistbox::Flags::LargeIcons` or `LargeIcons` (for macro initialization) - shows a two characters icon (or one wide character, such as an emoji) in front of every item.
* `virtuallistbox::Flags::AutoScroll` or `AutoScroll` (for macro initialization) - the last item is the current item when the list is created, and it becomes the current item again whenever the number of items grows. This flag is usefull for scenarios where the list is used as a log/event viewer.

## How it works

A virtual list box keeps only the items around the visible ones (256 items by default), not the whole list. The flow is the following:

1. The application creates the list with the number of items (`count`).
2. When items become visible (the list is shown, scrolled, resized, or items were invalidated), the list raises the `on_items_requested` event with the range of items it needs (start inclusive, end exclusive).
3. The application answers with `update_item(index, text)` (or `update_item_with(...)` for a color and an icon) for every index in that range. It can answer right away, from the event, or later (for example when the data comes from a slow source or from a background task).
4. Until an item is provided, it is shown with the *loading* text (`Loading ...`). An item that can not be provided can be marked with `set_item_error(index)`, and it is shown with the *error* text (`<error>`).

When the list is scrolled far away, the items that are no longer needed are dropped, and they will be requested again if they become visible. An answer for an item that was dropped is ignored. A slow source can use `is_item_requested(index)` to skip the items the user has scrolled away from, before it fetches them.

When the data changes, use `invalidate_items(start, end)` or `invalidate_all()` to request the items again, and `set_count(...)` when the number of items changes.

The text of an item follows these rules:
* texts longer than 64 KB are cut
* a tab character takes 4 columns, a `\r` takes no space, and other control characters are shown as `·`
* wide characters (such as emoji or CJK characters) take 2 columns
* with `MultiLine` or `WordWrap`, an item has at most `max_item_height` lines (32 by default). If an item has more lines, it is cut and its last line ends with `…`

With `update_item_with(index, text, attr, icon)` an item can also have its own color (`attr`) and an icon. As in the case of a `ListView`, the color of the item (and the icon color from the theme) are used only while the list has the focus. The icon is shown only if the `SmallIcons` flag (only `icon[0]` is used) or the `LargeIcons` flag (both characters, or one wide character) was set. Use `'\0'` for no icon.

<img src="img/virtuallistbox-multiline.png" width=300/>

## Check boxes

If the `CheckBoxes` flag is set, the check state of every item is kept by the control (one bit per item, and only for the part of the list that was checked, so a list with 100 million items that has all of its items checked or unchecked uses almost no memory). Because of this, the check state is not lost when items are dropped from memory or invalidated.

An item can be checked or unchecked with the `Space`, `Insert`, `Shift`+`Up` / `Shift`+`Down` keys, with a click on its check box, and all the items can be checked or unchecked with `Ctrl`+`A`. These actions raise the `on_item_checked` and `on_all_items_checked` events. The methods `set_checked(...)`, `check_all()` and `uncheck_all()` change the check state without raising any event.

## Events

To intercept events from a virtual list box, the following trait has to be implemented to the Window that processes the event loop:

```rs
pub trait VirtualListBoxEvents {
    fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {}
    fn on_current_item_changed(&mut self, handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_checked(&mut self, handle: Handle<VirtualListBox>, index: usize, checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_all_items_checked(&mut self, handle: Handle<VirtualListBox>, checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_action(&mut self, handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
```

| Event                     | Raised when                                                                                                        |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `on_items_requested`      | The list needs the items from `interval` (start inclusive, end exclusive). Answer with `update_item(...)`.         |
| `on_current_item_changed` | The current item was changed by the user (keyboard or mouse).                                                      |
| `on_item_checked`         | The user checked or unchecked one item (`Space`, `Insert`, `Shift`+`Up` / `Shift`+`Down` or a click on its check box). |
| `on_all_items_checked`    | The user checked or unchecked all the items at once (`Ctrl`+`A`).                                                  |
| `on_item_action`          | The user pressed `Enter` or double clicked on the current item.                                                    |

## Methods

Besides the [Common methods for all Controls](../common_methods.md) a virtual list box also has the following additional methods:

| Method                       | Purpose                                                                                                                                                     |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `flags()`                    | Returns the flags the list was created with                                                                                                                 |
| `count()`                    | Returns the number of items                                                                                                                                 |
| `set_count(...)`             | Changes the number of items. With the `AutoScroll` flag, the last item becomes the current item when the number of items grows                              |
| `current_item()`             | Returns the index of the current item                                                                                                                       |
| `set_current_item(...)`      | Makes an item the current one and scrolls it into view (no event is raised)                                                                                 |
| `update_item(...)`           | Sets the text of an item (usually as an answer to `on_items_requested`)                                                                                     |
| `update_item_with(...)`      | Sets the text, the color and the icon of an item                                                                                                            |
| `set_item_error(...)`        | Marks an item as failed. It will be shown with the error text                                                                                               |
| `is_item_requested(...)`     | Returns `true` if the list still waits for an item (it was requested and was not dropped). Useful for slow sources                                          |
| `invalidate_items(...)`      | Requests a range of items again (for example after the data changed). Check boxes are not changed                                                           |
| `invalidate_all()`           | Requests all the items that the list keeps again                                                                                                            |
| `is_checked(...)`            | Returns `true` if an item is checked                                                                                                                        |
| `set_checked(...)`           | Checks or unchecks an item (no event is raised)                                                                                                             |
| `check_all()`                | Checks all the items (no event is raised). Items added later with `set_count(...)` are checked as well                                                      |
| `uncheck_all()`              | Unchecks all the items (no event is raised)                                                                                                                 |
| `count_checked()`            | Returns the number of checked items                                                                                                                         |
| `checked_items()`            | Returns an iterator over the indexes of the checked items (in ascending order)                                                                              |
| `empty_message()`            | Returns the message displayed when the list has no items                                                                                                    |
| `set_empty_message(...)`     | Sets the message displayed when the list has no items                                                                                                       |
| `loading_text()`             | Returns the text shown for items that were not provided yet                                                                                                 |
| `set_loading_text(...)`      | Sets the text shown for items that were not provided yet                                                                                                    |
| `error_text()`               | Returns the text shown for items marked as failed                                                                                                           |
| `set_error_text(...)`        | Sets the text shown for items marked as failed                                                                                                              |
| `max_item_height()`          | Returns the maximum number of lines an item can have                                                                                                        |
| `set_max_item_height(...)`   | Sets the maximum number of lines an item can have (at least 1). Only used with the `MultiLine` or `WordWrap` flags                                          |

## Key association

The following keys are processed by a `VirtualListBox` control if it has focus:

| Key                          | Purpose                                                                                                                       |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `Up`, `Down`                 | Changes the current item                                                                                                      |
| `Home`                       | Moves to the first item                                                                                                       |
| `End`                        | Moves to the last item                                                                                                        |
| `PageUp`, `PageDown`         | Navigates through the list of items page by page                                                                              |
| `Left`, `Right`              | Scrolls the view to the left or to the right                                                                                  |
| `Ctrl`+`Alt`+`Left`          | Scrolls the view to the left-most position                                                                                    |
| `Ctrl`+`Alt`+`Right`         | Scrolls the view to the right-most position                                                                                   |
| `Ctrl`+`Alt`+`Up`            | Scrolls the view up by one line (without changing the current item)                                                           |
| `Ctrl`+`Alt`+`Down`          | Scrolls the view down by one line (without changing the current item)                                                         |
| `Space`                      | Checks or unchecks the current item. If the `CheckBoxes` flag was not set, this key will have no effect                       |
| `Insert` or `Shift`+`Down`   | Checks or unchecks the current item and moves to the next one. If the `CheckBoxes` flag was not set, this key will have no effect |
| `Shift`+`Up`                 | Checks or unchecks the current item and moves to the previous one. If the `CheckBoxes` flag was not set, this key will have no effect |
| `Ctrl`+`A`                   | Checks all the items, or unchecks all of them if all of them are already checked. If the `CheckBoxes` flag was not set, this key will have no effect |
| `Enter`                      | Raises the `on_item_action` event for the current item                                                                        |

The mouse can be used to select an item (click), to check or uncheck an item (click on its check box), to raise the `on_item_action` event (double click), and to scroll the list (mouse wheel or the scrollbars).

## Example

The following example creates a Window with a VirtualListBox that shows one million numbers. The numbers are created only when they are visible.

```rs
use appcui::prelude::*;
use std::ops::Range;

#[Window(events = VirtualListBoxEvents)]
struct MyWin {}

impl MyWin {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Numbers,a:c,w:50,h:15,flags: Sizeable"),
        };
        w.add(virtuallistbox!("count: 1000000, d:f, flags: ScrollBars+CheckBoxes"));
        w
    }
}

impl VirtualListBoxEvents for MyWin {
    fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {
        if let Some(list) = self.control_mut(handle) {
            for index in interval {
                list.update_item(index, &format!("Number {index} (square: {})", index * index));
            }
        }
    }
    fn on_item_action(&mut self, _handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        dialogs::message("Number", &format!("You selected the number {index}"));
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
```

If the data is kept by the window, it can not be borrowed while `control_mut(...)` borrows the window. In this case, move it out of the window while the items are filled in (and put it back after):

```rs
fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {
    let data = std::mem::take(&mut self.data);
    if let Some(list) = self.control_mut(handle) {
        for index in interval {
            if let Some(text) = data.get(index) {
                list.update_item(index, text);
            }
        }
    }
    self.data = data;
}
```

More examples (one million items, emoji with colors, icons, check boxes and multi-line descriptions, and a slow source that provides the items from a background task) can be found in [examples/virtual_list_box](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/virtual_list_box).
