# AppCUI-rs Gallery

A visual tour of AppCUI-rs. Each category shows one quick preview; expand for more.

- [AppCUI-rs Gallery](#appcui-rs-gallery)
  - [Animations](#animations)
  - [Basic Controls](#basic-controls)
  - [Data viewers \& Management](#data-viewers--management)
  - [Charts](#charts)
  - [Games](#games)
  - [Application Bar, Command Bar and Menus](#application-bar-command-bar-and-menus)
  - [Background Tasks and Timers](#background-tasks-and-timers)


---

## Animations

![Animations — preview](img/animations/matrix.gif)

* **Code:** [examples/matrix](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/matrix)
* **Elements:** [Custom Desktop](https://gdt050579.github.io/AppCUI-rs/chapter-4/custom_desktop.html), [Menus](https://gdt050579.github.io/AppCUI-rs/chapter-4/menu.html), [Timers](https://gdt050579.github.io/AppCUI-rs/chapter-7/timers.html)

<details>
  <summary>More Examples</summary>

| Image                                   | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| <img src="img/animations/spiral.gif" >  | **Spiral Animation** <br> * **Code:** [examples/spiral](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/spiral) <br> * **Description:** The Spiral example defines a struct that incrementally computes spiral coordinates in polar form, applies aspect-ratio correction, and updates them each frame to illustrate animated geometry generation.                                                                                                                                                       |
| <img src="img/animations/fractal.gif" > | **Fractal Animation** <br> * **Code:** [examples/fractal](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/fractal) <br> * **Description:** The Fractal example constructs a recursive tree-like structure by generating line segments from a start point, computing endpoints using trigonometric functions, and branching at ±45° angles. Each update advances rotation, modulates scale, and regenerates points up to a configurable depth, producing an evolving visualization of recursive geometry. |
| <img src="img/animations/globe.gif" >   | **Globe Animation** <br> * **Code:** [examples/globe](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/globe) <br> * **Description:** The Globe example displays a rotating globe using a series of static images, updated via periodic TimerEvents. It provides a simple desktop with a globe and a timer to control the rotation.                                                                                                                                                                       |
| <img src="img/animations/plasma.gif" >  | **Plasma Animation** <br> * **Code:** [examples/plasma](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/plasma) <br> * **Description:** The Plasma example displays a plasma effect using a frame app and an adaptaptation of a GLSL shader                                                                                                                                                                                                                                                              |

</details>

---

## Basic Controls

![Basic controls — preview](img/basic_controls/basic_controls.gif)

* **Code:** [examples/basic_controls](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/basic_controls)
* **Elements:** [Accordion](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/accordion.html), [Button](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/button.html), [CheckBox](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/checkbox.html), [ComboBox](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/combobox.html), [CharPicker](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/charpicker.html), [ColorPicker](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/colorpicker.html), [DatePicker](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/datepicker.html), [DropDownList](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/dropdownlist.html), [HSplitter](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/hsplitter.html), [Panel](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/panel.html), [Password](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/password.html), [RadioBox](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/radiobox.html), [Selector](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/selector.html), [Tab](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/tab.html), [TextArea](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/textarea.html), [TextField](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/textfield.html), [TreeStateBox](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/treestatebox.html), [VSplitter](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/vsplitter.html),

<details>
  <summary>More Examples</summary>

| Image                                           | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/basic_controls/char_picker.gif" > | **Char Picker** <br> * **Code:** [examples/charpicker](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/charpicker) <br> * **Description:** A **CharPicker** is a UI control in AppCUI-rs that allows users to select a single character from a wide range of Unicode sets, such as ASCII, box-drawing and line-drawing symbols, arrows, geometric shapes, emoji, and other predefined or custom character groups, presented in an expandable panel for easy browsing and selection. |

</details>

---

## Data viewers & Management

![Lists & Trees — preview](img/lists/listview.gif)

* **Code:** [examples/listview](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/listview)
* **Elements:** [List View](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/listview.html), [List item](https://gdt050579.github.io/AppCUI-rs/chapter-3/object-traits/listitem.html), [Menus](https://gdt050579.github.io/AppCUI-rs/chapter-4/menu.html)

<details>
  <summary>More Examples</summary>

| Image                                   | Description                                                                                                                                                                                                                                                     |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/lists/graphview.gif" >    | **Graph Viewer** <br> * **Code:** [examples/graphs](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/graphs) <br> * **Description:** Various animations with graphs and trees: move nodes, display orthogonal lines, search and filter data, and more. |
| <img src="img/lists/treeview.gif" >     | **Tree Viewer** <br> * **Code:** [examples/treeview](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/treeview) <br> * **Description:** A simple tree view with three columns where you can navigate, select, sort, filter, and fold or unfold items.  |
| <img src="img/lists/listbox.gif" >      | **ListBox** <br> * **Code:** [examples/listbox](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/listbox) <br> * **Description:** A list box is a simple list of multiple items (no columns; all strings) that you can select from.                    |
| <img src="img/lists/propertygrid.gif" > | **PropertyGrid** <br> * **Code:** [examples/propertygrid](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/propertygrid) <br> * **Description:** A property grid is a control that allows you to edit the properties of an object.                     |

</details>

---

## Charts

![charts — preview](img/charts/chart.gif)

* **Code:** [examples/vbarchart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/vbarchart_editor)
* **Elements:** [Bar Chart](https://gdt050579.github.io/AppCUI-rs/chapter-3/stock-controls/vbarchart.html)

<details>
  <summary>More Examples</summary>

| Image                                        | Description                                                                                                                                                                                                                                                                                               |
| -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/charts/hchartbar.gif" >        | **Horizontal Bar Chart** <br> * **Code:** [examples/hbarchart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/hbarchart_editor) <br> * **Description:** A horizontal bar chart with a scale, axes, and per-bar appearance where you can edit the way each bar is drawn.                 |
| <img src="img/charts/piechart.gif" >         | **Pie Chart** <br> * **Code:** [examples/piechart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/piechart_editor) <br> * **Description:** A pie chart with a scale, axes, and per-slice appearance where you can edit the way each slice is drawn.                                     |
| <img src="img/charts/linechart.gif" >        | **Line Chart** <br> * **Code:** [examples/linechart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/linechart_editor) <br> * **Description:** A line chart with a scale, axes, and per-point appearance where you can edit the way each point is drawn.                                 |
| <img src="img/charts/usagechart.gif" >       | **Usage Chart** <br> * **Code:** [examples/usagechart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/usagechart_editor) <br> * **Description:** A horizontal bar split into segments that share one total, with a per-segment fill and a hover tooltip.                                |
| <img src="img/charts/heatmap.gif" >          | **HeatMap** <br> * **Code:** [examples/heatmap_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/heatmap_editor) <br> * **Description:** A heatmap with a scale, axes, and per-cell appearance where you can edit the way each cell is drawn.                                             |
| <img src="img/charts/vstackedbarchart.gif" > | **VStackedBarChart** <br> * **Code:** [examples/vstackedbarchart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/vstackedbarchart_editor) <br> * **Description:** A stacked vertical bar chart with a scale, axes, and per-bar appearance where you can edit the way each bar is drawn. |
| <img src="img/charts/hstackedbarchart.gif" > | **HStackedBarChart** <br> * **Code:** [examples/hstackbarchart_editor](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/hstackbarchart_editor) <br> * **Description:** A stacked horizontal bar chart with a scale, axes, and per-bar appearance where you can edit the way each bar is drawn.   |

</details>

---

## Games

![Games — preview](img/games/games.gif)

* **Code:** [examples/games](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/games)
* **Elements:** [Windows](https://gdt050579.github.io/AppCUI-rs/chapter-3/event-loop/window.html), [Desktop](https://gdt050579.github.io/AppCUI-rs/chapter-4/desktop.html), [Custom Controls](https://gdt050579.github.io/AppCUI-rs/chapter-3/custom_controls.html)

<details>
  <summary>More Examples</summary>

| Image                                  | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/games/minesweeper.gif" > | **Minesweeper** <br> * **Code:** [examples/minesweeper](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/minesweeper) <br> * **Description:** A Minesweeper-style game: find hidden mines on a grid using the mine counts shown around each cell.                                                                                                                                                                                                                                         |
| <img src="img/games/ramit.gif" >       | **Ram-It** <br> * **Code:** [examples/ramit](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/ramit) <br> * **Description:** A simulation of the Atari Ram-It game where colored bars scroll toward the center of the screen from both sides, and the player controls a ram block that slides up and down in the middle. The goal is to push back and eliminate the advancing bars before they reach the opposite side. The action gets faster and more difficult as the game progresses. |
| <img src="img/games/flappy.gif" >      | **Flappy Bird** <br> * **Code:** [examples/flappy](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/flappy) <br> * **Description:** A simple arcade game where you tap to keep a small bird in the air, guiding it through gaps between pipes without crashing; the pace is quick, and the challenge comes from precise timing.                                                                                                                                                           |
</details>



---

## Application Bar, Command Bar and Menus

![Menus — preview](img/menus/appbar.gif)

* **Code:** [examples/appbar](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/appbar)
* **Elements:** [AppBar](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar.html), [Menu Button](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/menu_button.html), [Separator](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/separator.html), [Label](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/label.html), [Button](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/button.html), [ToggleButton](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/toggle_button.html), [SwitchButton](https://gdt050579.github.io/AppCUI-rs/chapter-4/app_bar/switch_button.html)

<details>
  <summary>More Examples</summary>

| Image                                 | Description                                                                                                                                                                                                                                                                        |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/menus/popup_menu.gif" > | **Popup Menu** <br> * **Code:** [examples/popup_menu](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/popup_menu) <br> * **Description:** A popup menu appears when the user right-clicks a control. You can control the menu size and interact with the items directly. |

</details>

---

## Background Tasks and Timers

![Background tasks — preview](img/tasks/task.gif)

* **Code:** [examples/background_task](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/background_task)
* **Elements:** [Background Tasks](https://gdt050579.github.io/AppCUI-rs/chapter-7/background_tasks.html), [Timers](https://gdt050579.github.io/AppCUI-rs/chapter-7/timers.html)

<details>
  <summary>More Examples</summary>

| Image                            | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="img/tasks/timer.gif" > | **Timer** <br> * **Code:** [examples/timer](https://github.com/gdt050579/AppCUI-rs/tree/main/examples/timer) <br> * **Description:** The Timer example displays elapsed time using ASCII-art digits on a Canvas, updated via periodic TimerEvents. It provides Start, Pause, and Resume buttons to control execution, dynamically changing digit rendering based on paused state, and demonstrates integrating timers, custom rendering, and event handling within AppCUI. |

</details>

---
