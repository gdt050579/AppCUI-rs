# ChartLegend

A `ChartLegend` explains the colors or the symbols used in a chart. It is a list of entries, each one drawn as a marker followed by a label:

```
■ Jan   ■ Feb   ■ Mar
■ Apr   ■ May   ■ Jun
```

Create one with `ChartLegend::new` (a layout and an arrangement) or with the `chartlegend!` macro:

```rs
let mut legend = ChartLegend::new(layout!("x:1,y:1,w:40,h:2"), chartlegend::Arrangement::Grid(3));
legend.add_entries(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
```

```rs
let l1 = chartlegend!("x:1,y:1,w:40,h:1,entries:[CPU,GPU,RAM]");
let l2 = chartlegend!("x:1,y:1,w:40,h:2,arrangement:Grid(3),entries:[Jan,Feb,Mar,Apr,May,Jun]");
let l3 = chartlegend!("x:1,y:1,w:40,h:1,entries:[{Duck,marker:'🦆',description:'A bird'},{Horse,marker:'🐎'}]");
```

A ChartLegend supports all common parameters (as they are described in [Instantiate via Macros](../instantiate_via_macros.md) section). Besides them, the following **named parameters** are also accepted:

| Parameter name              | Type   | Positional parameter | Purpose                                                                  |
| --------------------------- | ------ | -------------------- | ------------------------------------------------------------------------ |
| `entries` or `items`        | List   | **No**               | Entries to add. Each item is a label or a description of the entry       |
| `arrangement`               | String | **No**               | How the entries are placed (`Row` if it is not specified)                |
| `text-attr` or `text-color` | Dict   | **No**               | Attribute of the labels (same syntax as `charattr!`)                     |

## Arrangement

* `chartlegend::Arrangement::Row` or `Row` (for macro initialization) — all the entries on one row.
* `chartlegend::Arrangement::Column` or `Column` — one entry on each row.
* `chartlegend::Arrangement::Grid(columns)` or `Grid(columns)` — rows with this number of columns, filled from left to right and then from top to bottom. The entries from the same column are aligned.

Entries that do not fit in the control are clipped.

## Entries

An entry has a label, a marker, an optional color and an optional description. A string passed to `add_entry` or written in the macro list is an entry with that label, the marker `■` and no description.

```rs
legend.add_entry("CPU");
legend.add_entry(chartlegend::EntryBuilder::new("GPU").marker("▒▒").attr(charattr!("red")).description("Graphics card usage").build());
```

In the `entries` (or `items`) list, an item is either a label or a dictionary. Only the label is required.

| Parameter name                                 | Type   | Positional parameter | Purpose                                                             |
| ---------------------------------------------- | ------ | -------------------- | ------------------------------------------------------------------- |
| `label` or `text` or `caption`                 | String | **Yes** (first)      | The label of the entry                                              |
| `marker` or `symbol`                           | String | **No**               | Text drawn before the label. It can have several characters         |
| `attr` or `attribute` or `charattr` or `color` | Dict   | **No**               | Color of the marker (same syntax as `charattr!`)                    |
| `description` or `desc` or `tooltip`           | String | **No**               | Text shown in a tooltip when the entry is hovered                   |

Without a color, the entries use the four theme chart colors in turn, like the segments of a [UsageChart](usagechart.md) or the slices of a [PieChart](piechart.md).

## Events
A chart legend emits no events.

## Methods

Besides the [Common methods for all Controls](../common_methods.md) a chart legend also has the following additional methods:

| Method                 | Purpose                                                                     |
| ---------------------- | --------------------------------------------------------------------------- |
| `add_entry(...)`       | Adds one entry                                                              |
| `add_entries(...)`     | Adds several entries                                                        |
| `clear()`              | Removes all the entries                                                     |
| `entries_count()`      | Returns the number of entries                                               |
| `arrangement()`        | Returns how the entries are placed                                          |
| `set_arrangement(...)` | Sets how the entries are placed                                             |
| `text_attr()`          | Returns the attribute of the labels (`None` for the theme color)            |
| `set_text_attr(...)`   | Sets the attribute of the labels. `None` uses the text color of the theme   |

## Key association

A chart legend does not receive any input and as such it has no key associated with it.

## Example

```rs
use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("'Chart legend',a:c,w:50,h:6");
            win.add(usagechart!("x:1,y:1,w:46,h:1,segments:[{50,CPU},{30,GPU},{20,RAM}]"));
            win.add(chartlegend!("x:1,y:3,w:46,h:1,entries:[{CPU,description:'Processor usage'},GPU,RAM]"));
            win
        })
        .run()
}
```
