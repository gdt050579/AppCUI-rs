mod bar;
mod chars;
mod column;
mod controls;
mod derives;
mod fncall;
mod key;
mod menu;
mod numericformat;
mod parameter_parser;
mod procmacro_builder;
mod token_stream_to_string;
mod utils;
use proc_macro::*;

use procmacro_builder::{AppCUITrait, BaseControlType, TraitImplementation, TraitsConfig};

extern crate proc_macro;

/// Used to create a custom control
/// The general format is: `#[CustomControl(overwrite = ..., events= ...)]`
/// Where the **overwrite** parameter is a list of traits that can be overwritten that include:
/// * OnPaint
/// * OnKeyPressed
/// * OnMouseEvents
/// * OnDefaultAction
/// * OnResize
/// * OnFocus
///
/// and the **events** parameter is a list of events that could be received by the new control:
/// * CommandBarEvents
/// * MenuEvents
///
/// If none of the **overwrite** or **events** parameters is present, a default implementation
/// will be provided.
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[CustomControl(overwrite = OnPaint+OnKeyPressed)]
/// struct MyCustomControl {
///     // custom data
/// }
/// impl MyCustomControl { /* specific methods */}
/// impl OnPaint for MyCustomControl {
///     fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
///         // add your code that draws that control here
///         // clipping is already set
///     }
/// }
/// impl OnKeyPressed for MyCustomControl {
///     fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
///         // do some actions based on the provided key
///         // this method should return `EventProcessStatus::Processed` if
///         // the provided key was used, or `EventProcessStatus::Ignored` if
///         // the key should be send to the parent control.
///     }
/// }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn CustomControl(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("CustomControl");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotDesktop, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotWindow, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::DefaultNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::Default);
    config.set(AppCUITrait::OnResize, TraitImplementation::Default);
    config.set(AppCUITrait::OnFocus, TraitImplementation::Default);
    config.set(AppCUITrait::OnExpand, TraitImplementation::Default);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::Default);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::Default);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::Default);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::Default);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TabEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::DefaultNonOverwritable);

    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::DefaultNonOverwritable);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::DefaultNonOverwritable);

    procmacro_builder::build(args, input, BaseControlType::CustomControl, &mut config)
}

/// Creates a custom container that can host child controls.
/// The general format is: `#[CustomContainer(overwrite = ..., events = ...)]`
///
/// The struct is backed by [`ContainerBase`](https://docs.rs/appcui/latest/appcui/ui/struct.ContainerBase.html).
/// Traits that are not listed receive a default implementation.
///
/// The **overwrite** parameter selects raw-event traits to implement yourself:
/// * OnPaint
/// * OnKeyPressed
/// * OnMouseEvent
/// * OnDefaultAction
/// * OnResize
/// * OnFocus
/// * OnExpand
/// * OnSiblingSelected
/// * OnThemeChanged
///
/// The **events** parameter selects child-control events the container can handle:
/// * MenuEvents
/// * AppBarEvents
/// * CommandBarEvents
/// * TimerEvents
///
/// Combine traits with `+`.
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[CustomContainer(overwrite = OnPaint)]
/// struct MyPanel {
///     // custom data
/// }
/// impl OnPaint for MyPanel {
///     fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
///         // clipping is already set
///     }
/// }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn CustomContainer(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("CustomContainer");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotDesktop, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotWindow, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::DefaultNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::Default);
    config.set(AppCUITrait::OnResize, TraitImplementation::Default);
    config.set(AppCUITrait::OnFocus, TraitImplementation::Default);
    config.set(AppCUITrait::OnExpand, TraitImplementation::Default);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::Default);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::Default);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::Default);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::Default);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TabEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::DefaultNonOverwritable);
    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::DefaultNonOverwritable);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::DefaultNonOverwritable);

    procmacro_builder::build(args, input, BaseControlType::CustomContainer, &mut config)
}

/// Used to create a custom window that can process events from its controls
/// The general format is: `#[Window(events = ...)]`
/// Where the **events** parameter is a list of traits that can be overwritten:
/// * WindowEvents
/// * ButtonEvents
/// * CheckBoxEvents
/// * RatingEvents
/// * CommandBarEvents
/// * MenuEvents
/// * ToolBarEvents
///
/// If not overwritten, a default implementation will be automatically added
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[Window(events = ButtonEvens+WindowEvents)]
/// struct MyWindow {
///     // custom data
/// }
/// impl MyWindow { /* specific methods */}
/// impl ButtonEvents for MyWindow { /* ... */ }
/// impl WindowEvents for MyWindow { /* ... */ }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn Window(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("Window");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowControl, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotModalWindow, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::BaseFallbackNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnResize, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnFocus, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnExpand, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::Default);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TabEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::Default);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::Default);
    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::Default);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::DefaultNonOverwritable);

    procmacro_builder::build(args, input, BaseControlType::Window, &mut config)
}

/// Creates a modal window that can handle events from its child controls.
/// The general format is: `#[ModalWindow(events = ..., response = ...)]`
///
/// `response` names the type returned when the dialog closes, for example
/// `response = MyAnswer`. The window then behaves as `ModalWindow<MyAnswer>`.
///
/// The only raw event that can be overwritten is **OnThemeChanged**.
/// Paint, resize, focus, keyboard, and mouse handling stay on the base window.
///
/// The **events** parameter selects child-control traits to implement.
/// A trait that is not listed receives a default implementation.
/// Accepted traits are:
/// * ButtonEvents, CheckBoxEvents, RatingEvents, RadioBoxEvents, ThreeStateBoxEvents, ToggleButtonEvents
/// * WindowEvents, MenuEvents, AppBarEvents, CommandBarEvents, ToolBarEvents, DesktopEvents
/// * ColorPickerEvents, PasswordEvents, KeySelectorEvents, TextFieldEvents, RichTextFieldEvents, MarkdownComposerEvents
/// * ComboBoxEvents, DatePickerEvents, TimePickerEvents, ListBoxEvents, VirtualListBoxEvents, PathFinderEvents, MarkdownEvents
/// * AccordionEvents, TabEvents, CharPickerEvents, PieChartEvents, LineChartEvents, UsageChartEvents, HeatMapEvents
/// * HyperLinkEvents, TimerEvents
/// * Generic controls, which take their value type: `SelectorEvents<T>`, `DropDownListEvents<T>`,
///   `NumericSelectorEvents<T>`, `HSliderEvents<T>`, `ListViewEvents<T>`, `BufferViewEvents<T>`,
///   `TreeViewEvents<T>`, `GraphViewEvents<T>`, `BackgroundTaskEvents<T>`, `VBarChartEvents<T>`,
///   `HBarChartEvents<T>`, `VStackedBarChartEvents<T>`, `HStackedBarChartEvents<T>`
///
/// Combine traits with `+` or list them in brackets.
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[ModalWindow(events = ButtonEvents+WindowEvents, response = bool)]
/// struct ConfirmDialog {
///     // custom data
/// }
/// impl ButtonEvents for ConfirmDialog { /* ... */ }
/// impl WindowEvents for ConfirmDialog { /* ... */ }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn ModalWindow(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("ModalWindow");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowControl, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::ModalWindowMethods, TraitImplementation::BaseFallbackNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnResize, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnFocus, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnExpand, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::Default);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TabEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::Default);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::Default);

    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::DefaultNonOverwritable);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::Default);

    procmacro_builder::build(args, input, BaseControlType::ModalWindow, &mut config)
}

/// Creates the application's main window and lets it handle events from its child controls.
/// The general format is: `#[MainWindow(events = ...)]`
///
/// The only raw event that can be overwritten is **OnThemeChanged**.
/// Paint, resize, focus, keyboard, and mouse handling stay on the base window.
///
/// The **events** parameter selects child-control traits to implement.
/// A trait that is not listed receives a default implementation.
/// Accepted traits are the same as for [`ModalWindow`], plus **CustomEvents**.
/// Generic controls take their value type, for example `ListViewEvents<MyItem>` or `VBarChartEvents<i32>`.
///
/// `commands` declares command-bar or menu command names when `CommandBarEvents` or `MenuEvents`
/// is listed. `custom_events` names extra event traits to generate, each ending in `Events`.
///
/// Combine traits with `+` or list them in brackets.
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[MainWindow(events = ButtonEvents+WindowEvents)]
/// struct MyWindow {
///     // custom data
/// }
/// impl ButtonEvents for MyWindow { /* ... */ }
/// impl WindowEvents for MyWindow { /* ... */ }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn MainWindow(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("MainWindow");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowControl, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::NotModalWindow, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MainWindow, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::BaseFallbackNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnResize, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnFocus, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnExpand, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::Default);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::Default);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TabEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::Default);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::Default);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::Default);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::Default);

    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::Default);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::Default);

    procmacro_builder::build(args, input, BaseControlType::MainWindow, &mut config)
}


/// Used to create window and intercepts/process events from children controls.
/// The general format is: `#[Desktop(overwrite = ..., events= ...)]`
/// Where the **overwrite** parameter is a list of traits that can be overwritten that include:
/// * OnPaint
/// * OnResize
///
///and the **events** parameter is a list of events that could be received by the new control:
/// * CommandBarEvents
/// * MenuEvents
/// * DesktopEvents
///
/// If not overwritten, a default implementation will be automatically added
///
/// # Example
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// #[Desktop(overwrite = OnPaint, events = DesktopEvents)]
/// struct MyDesktop {
///     // custom data
/// }
/// impl MyDesktop { /* specific methods */}
/// impl OnPaint for MyDesktop { /* ... */ }
/// impl DesktopEvents for MyDesktop { /* ... */ }
/// ```
#[allow(non_snake_case)]
#[proc_macro_attribute]
pub fn Desktop(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut config = TraitsConfig::new("Desktop");
    // Deref is mandatory
    config.set(AppCUITrait::Deref, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::Control, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::DesktopControl, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnWindowRegistered, TraitImplementation::DefaultNonOverwritable);
    // Raw events (implemente by default)
    config.set(AppCUITrait::OnPaint, TraitImplementation::BaseFallback);
    config.set(AppCUITrait::OnResize, TraitImplementation::Default);
    config.set(AppCUITrait::OnFocus, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnExpand, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnDefaultAction, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnKeyPressed, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnMouseEvent, TraitImplementation::BaseFallbackNonOverwritable);
    config.set(AppCUITrait::OnSiblingSelected, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::OnThemeChanged, TraitImplementation::Default);

    // control events
    config.set(AppCUITrait::ButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::HyperLinkEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RatingEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CheckBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RadioBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ToggleButtonEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::WindowEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MenuEvents, TraitImplementation::Default);
    config.set(AppCUITrait::AppBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::CommandBarEvents, TraitImplementation::Default);
    config.set(AppCUITrait::ToolBarEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ColorPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ThreeStateBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PasswordEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::KeySelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownComposerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::RichTextFieldEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ComboBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericDropDownListEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericNumericSelectorEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHSliderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::DatePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::ListBoxEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericListViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBufferViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PathFinderEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericTreeViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::MarkdownEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericBackgroundTaskEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::AccordionEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TabEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::CharPickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericGraphViewEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::TimePickerEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PieChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericLineChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::UsageChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHeatMapEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericVStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::GenericHStackedBarChartEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::PropertyGridEvents, TraitImplementation::DefaultNonOverwritable);
    config.set(AppCUITrait::VirtualListBoxEvents, TraitImplementation::DefaultNonOverwritable);

    // custom events
    config.set(AppCUITrait::CustomEvents, TraitImplementation::DefaultNonOverwritable);

    // timer events
    config.set(AppCUITrait::TimerEvents, TraitImplementation::Default);

    // desktop
    config.set(AppCUITrait::DesktopEvents, TraitImplementation::Default);

    procmacro_builder::build(args, input, BaseControlType::Desktop, &mut config)
}

/// Automatically implements the `ListItem` trait for a structure, enabling it to be displayed in controls like ListView or TreeView.
///
/// This derive macro should be used in combination with `#[Column(...)]` attributes on struct fields to define how each field
/// should be displayed in the list.
///
/// # Column Attribute Parameters
///
/// The `#[Column(...)]` attribute supports the following parameters:
///
/// | Parameter        | Type   | Required | Default      | Description                                                                                  |
/// | ---------------- | ------ | -------- | ------------ | -------------------------------------------------------------------------------------------- |
/// | `name` or `text` | String | **Yes**  | N/A          | The name of the column displayed in the header                                               |
/// | `width` or `w`   | u16    | No       | 10           | The width of the column in characters                                                        |
/// | `align` or `a`   | Align  | No       | Left         | Alignment: `Left`/`l`, `Right`/`r`, or `Center`/`c`                                          |
/// | `render` or `r`  | Render | No       | Auto-detect  | The render method for the column                                                             |
/// | `format` or `f`  | Format | No       | Varies       | Format for the render method                                                                 |
/// | `index` or `idx` | u16    | No       | Auto-assign  | Column order index (starting from 0 or 1)                                                    |
///
/// # Automatic Render Methods
///
/// If the `render` parameter is not provided, the render method will be determined based on the field type:
///
/// | Field type                | Render method | Default format   |
/// | ------------------------- | ------------- | ---------------- |
/// | `&str`, `String`          | Text          |                  |
/// | `i8`, `i16`, `i32`, `i64` | Int64         | Normal           |
/// | `u8`, `u16`, `u32`, `u64` | UInt64        | Normal           |
/// | `f32`, `f64`              | Float         | Normal           |
/// | `bool`                    | Bool          | CheckmarkMinus   |
/// | `NaiveDateTime`           | DateTime      | Normal           |
/// | `NaiveTime`               | Time          | Normal           |
/// | `NaiveDate`               | Date          | Full             |
/// | `Duration`                | Duration      | Auto             |
/// | `Status`                  | Status        | Graphical        |
///
/// # Available Render Methods
///
/// When specifying a render method explicitly, the following options are available:
///
/// | Render Method | Description                                  | Format Options                                                                                                                                                                                                                        |
/// | ------------- | -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
/// | Text          | Plain text                                   | N/A                                                                                                                                                                                                                                   |
/// | Ascii         | ASCII-only text                              | N/A                                                                                                                                                                                                                                   |
/// | DateTime      | Date and time                                | `Full`, `Normal`, `Short`                                                                                                                                                                                                             |
/// | Time          | Time only                                    | `Short`, `AMPM`, `Normal`                                                                                                                                                                                                             |
/// | Date          | Date only                                    | `Full`, `YearMonthDay`, `DayMonthYear`                                                                                                                                                                                                |
/// | Duration      | Time duration                                | `Auto`, `Seconds`, `Details`                                                                                                                                                                                                          |
/// | Int64         | Signed integer                               | `Normal`, `Separator`, `Hex`, `Hex16`, `Hex32`, `Hex64`                                                                                                                                                                               |
/// | UInt64        | Unsigned integer                             | `Normal`, `Separator`, `Hex`, `Hex16`, `Hex32`, `Hex64`                                                                                                                                                                               |
/// | Bool          | Boolean value                                | `YesNo`, `TrueFalse`, `XMinus`, `CheckmarkMinus`                                                                                                                                                                                      |
/// | Size          | File size or memory usage                    | `Auto`, `AutoWithDecimals`, `Bytes`, `KiloBytes`, `MegaBytes`, `GigaBytes`, `TeraBytes`, `KiloBytesWithDecimals`, `MegaBytesWithDecimals`, `GigaBytesWithDecimals`, `TeraBytesWithDecimals`                                           |
/// | Percentage    | Percentage value                             | `Normal`, `Decimals`                                                                                                                                                                                                                  |
/// | Float         | Floating point number                        | `Normal`, `TwoDigits`, `ThreeDigits`, `FourDigits`                                                                                                                                                                                    |
/// | Status        | Status indicator                             | `Hashtag`, `Graphical`, `Arrow`                                                                                                                                                                                                       |
/// | Temperature   | Temperature value                            | `Celsius`, `Fahrenheit`, `Kelvin`                                                                                                                                                                                                     |
/// | Area          | Area measurement                             | `SquaredMillimeters`, `SquaredCentimeters`, `SquaredMeters`, `SquaredKilometers`, `Hectares`, `Ares`, `SquareFeet`, `SquareInches`, `SquareYards`, `SquareMiles`                                                                      |
/// | Rating        | Rating display                               | `Numerical`, `Stars`, `Circles`, `Asterix`                                                                                                                                                                                            |
/// | Currency      | Currency value                               | `USD`, `USDSymbol`, `EUR`, `EURSymbol`, `GBP`, `GBPSymbol`, `YEN`, `YENSymbol`, `Bitcoin`, `BitcoinSymbol`, `Nano`, `NanoSymbol`, `RON`                                                                                               |
/// | Distance      | Distance measurement                         | `Kilometers`, `Meters`, `Centimeters`, `Millimeters`, `Inches`, `Feet`, `Yards`, `Miles`                                                                                                                                              |
/// | Volume        | Volume measurement                           | `CubicMillimeters`, `CubicCentimeters`, `CubicMeters`, `CubicKilometers`, `Liters`, `Milliliters`, `Gallons`, `CubicFeet`, `CubicInches`, `CubicYards`, `CubicMiles`                                                                  |
/// | Weight        | Weight measurement                           | `Grams`, `Milligrams`, `Kilograms`, `Pounds`, `Tons`                                                                                                                                                                                  |
/// | Speed         | Speed measurement                            | `KilometersPerHour`, `MetersPerHour`, `KilometersPerSecond`, `MetersPerSecond`, `MilesPerHour`, `MilesPerSecond`, `Knots`, `FeetPerSecond`, `Mach`                                                                                    |
/// | Custom        | Custom rendering (requires `paint()` method) | N/A                                                                                                                                                                                                                                   |
///
/// # Example
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(ListItem)]
/// struct Student {
///     #[Column(name: "&Name", width: 20, align: Left)]
///     name: String,
///     
///     #[Column(name: "&Grade", width: 5, align: Center)]
///     grade: u8,
///     
///     #[Column(name: "&Stars", width: 5, align: Center, render: Rating, format: Stars)]
///     stars: u8,
/// }
/// ```
///
/// This automatically implements all required ListItem methods, including `columns_count()`, `column()`,
/// `render_method()`, and `compare()`. Custom implementations of `matches()` or `paint()` can still be
/// added for custom filtering or rendering.
#[proc_macro_derive(ListItem, attributes(Column))]
pub fn listitem_derive(input: TokenStream) -> TokenStream {
    crate::derives::listitem::derive(input)
}

/// Automatically implements the `Properties` trait for a structure, so that it can be shown and edited in a `PropertyGrid`.
///
/// Every field that has a `#[Property(...)]` attribute becomes a property. Fields without it are ignored.
/// Properties that are not stored in a field (computed properties) are declared with `#[Property(...)]` attributes on the structure itself.
///
/// | Parameter  | Field    | Structure | Description |
/// | ---------- | -------- | --------- | ----------- |
/// | `name`     | optional | required  | The name shown in the grid (default: the field name, e.g. `start_key` becomes "Start key") |
/// | `group`    | optional | optional  | The group of the property (default: "General") |
/// | `type`     | optional | required  | One of `bool`, `string`, `password`, `custom`, `integer`, `unsigned`, `float`, `char`, `color`, `key`, `size`, `point`, `rect`, `rating(n)`, `enum` and `flags` |
/// | `readonly` | optional | optional  | The value can not be changed from the grid |
/// | `format`   | optional | optional  | How a number is displayed: `format(base: 16, group: 4, separator: '_', fill: 8, fill_char: '0', digits: 4, decimals: 2, prefix: "0x", suffix: " px")` |
/// | `min`      | optional | optional  | The smallest accepted value (default: the minimum of the field type) |
/// | `max`      | optional | optional  | The largest accepted value (default: the maximum of the field type) |
/// | `get`      | optional | required  | A method `fn(&self) -> T` that provides the value |
/// | `set`      | optional | optional  | A method `fn(&mut self, value: T)` that stores the value; it returns `()` or `Result<(), String>` |
///
/// The property type is worked out from the field type for `bool`, `String`, the integer and float types, `char`, `Color`, `Key`, `Size`, `Point` and `Rect`.
/// An `Option<T>` field is an optional property. Other field types need a `type` parameter: `enum` for a type that implements `PropertyEnum`
/// and `flags` for a type that implements `PropertyFlags`. On the structure, these two take the type as an argument: `type: enum(BorderType)`.
///
/// For every property, a constant with its `PropertyId` is added to the structure (`start_key` becomes `START_KEY`, "Area" becomes `AREA`).
///
/// # Example
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(Properties)]
/// #[Property(name: "Area", group: "Layout", type: unsigned, get: area)]
/// struct Shape {
///     #[Property(group: "General")]
///     name: String,
///     #[Property(group: "Layout", min: 1, max: 100)]
///     width: u32,
///     #[Property(group: "Layout", min: 1, max: 100)]
///     height: u32,
///     #[Property(group: "Look", type: enum)]
///     border: BorderType,
/// }
///
/// impl Shape {
///     fn area(&self) -> u32 {
///         self.width * self.height
///     }
/// }
/// ```
#[proc_macro_derive(Properties, attributes(Property))]
pub fn properties_derive(input: TokenStream) -> TokenStream {
    crate::derives::properties::derive(input)
}

/// Automatically implements the `PropertyEnum` trait for an enum, so that a field of that enum type can be shown and edited in a `PropertyGrid` as an enumeration.
///
/// The enum can only have variants without fields. Each variant can have an optional `#[Property(...)]` attribute:
///
/// | Parameter | Type   | Required | Default      | Description                                  |
/// | --------- | ------ | -------- | ------------ | -------------------------------------------- |
/// | `name`    | String | No       | Variant name | The name displayed in the property grid      |
///
/// # Generated Implementation
///
/// * `NAMES` constant - the display names of the variants, in declaration order
/// * `to_index(&self) -> u32` - the position of the variant in the declaration order
/// * `from_index(index: u32) -> Option<Self>` - the variant at that position, or `None` if the index is out of range
///
/// # Example
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(PropertyEnum, Copy, Clone, PartialEq, Eq)]
/// enum BorderType {
///     None,
///     #[Property(name: "Single line")]
///     Single,
///     Double,
/// }
/// ```
#[proc_macro_derive(PropertyEnum, attributes(Property))]
pub fn propertyenum_derive(input: TokenStream) -> TokenStream {
    crate::derives::propertyenum::derive(input)
}

/// Automatically implements the `EnumSelector` trait for an enum, enabling it to be used with controls like Selector.
///
/// This derive macro should be used in combination with `#[VariantInfo(...)]` attributes on enum variants to
/// define how each variant should be represented.
///
/// # VariantInfo Attribute Parameters
///
/// The `#[VariantInfo(...)]` attribute supports the following parameters:
///
/// | Parameter     | Type   | Required | Default                | Description                         |
/// | ------------- | ------ | -------- | ---------------------- | ----------------------------------- |
/// | `name`        | String | No       | Variant name as string | Display name for the variant        |
/// | `description` | String | No       | Empty string           | Description text for the variant    |
///
/// # Generated Implementation
///
/// The macro automatically implements:
///
/// * `COUNT` constant - Set to the number of enum variants
/// * `from_index(index: u32) -> Option<Self>` - Maps numeric index to enum variant
/// * `name(&self) -> &'static str` - Returns the name of the variant
/// * `description(&self) -> &'static str` - Returns the description of the variant
///
/// # Required Trait Derives
///
/// The enum must also derive `Eq`, `PartialEq`, `Copy`, and `Clone` for the `EnumSelector` derive macro
/// to work properly.
///
/// # Example
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(EnumSelector, Eq, PartialEq, Copy, Clone)]
/// enum Shape {
///     #[VariantInfo(name = "Square", description = "a red square")]
///     Square,
///     
///     #[VariantInfo(name = "Rectangle", description = "a green rectangle")]
///     Rectangle,
///     
///     #[VariantInfo(name = "Triangle", description = "a blue triangle")]
///     Triangle,
///     
///     #[VariantInfo(name = "Circle", description = "a white circle")]
///     Circle,
/// }
/// ```
///
/// When a variant doesn't have a `#[VariantInfo]` attribute, the variant's name is used as the display name,
/// and the description defaults to an empty string.
#[proc_macro_derive(EnumSelector, attributes(VariantInfo))]
pub fn enumselector_derive(input: TokenStream) -> TokenStream {
    crate::derives::enumselector::derive(input)
}

/// Automatically implements the `DropDownListType` trait for an enum, enabling it to be used with dropdown selection mechanisms.
///
/// This derive macro should be used in combination with `#[VariantInfo(...)]` attributes on enum variants to
/// define how each variant should be represented in a dropdown list.
///
/// # VariantInfo Attribute Parameters
///
/// The `#[VariantInfo(...)]` attribute supports the following parameters:
///
/// | Parameter     | Type   | Required | Default                | Description                            |
/// | ------------- | ------ | -------- | ---------------------- | -------------------------------------- |
/// | `name`        | String | No       | Variant name as string | Display name for the variant           |
/// | `description` | String | No       | Empty string           | Description text for the variant       |
/// | `symbol`      | String | No       | Empty string           | Symbolic representation of the variant |
///
/// # Generated Implementation
///
/// The macro automatically implements:
///
/// * `name(&self) -> &str` - Returns the display name of the variant
/// * `description(&self) -> &str` - Returns the description of the variant
/// * `symbol(&self) -> &str` - Returns a symbolic representation of the variant
///
/// # Example
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(DropDownListType)]
/// enum MathOp {
///     #[VariantInfo(name = "Sum", description = "Add multiple numbers", symbol = "∑")]
///     Sum,
///     
///     #[VariantInfo(name = "Product", description = "Multiply multiple numbers", symbol = "∏")]
///     Product,
///     
///     #[VariantInfo(name = "Integral", description = "Calculate the integral of a function", symbol = "∫")]
///     Integral,
///     
///     #[VariantInfo(name = "Radical", description = "Calculate the radical of a number", symbol = "√")]
///     Radical,
///     
///     #[VariantInfo(name = "Different", description = "Check if all elements from a set are different", symbol = "≠")]
///     Different,
/// }
/// ```
///
/// When a variant doesn't have a `#[VariantInfo]` attribute, the variant's name is used as the display name,
/// and the description and symbol default to empty strings.
#[proc_macro_derive(DropDownListType, attributes(VariantInfo))]
pub fn dropdownlisttype_derive(input: TokenStream) -> TokenStream {
    crate::derives::dropdownlisttype::derive(input)
}

/// Implements `SceneType` for a unit enum.
///
/// The enum also needs `Copy` and `Clone` (`#[derive(SceneType, Copy, Clone)]`).
/// Each variant is one scene:
///
/// * `COUNT` is the number of variants.
/// * `index` is the declaration order, starting at `0`.
/// * `name` is the variant's name.
/// * `from_index` returns `Some` for `0..COUNT` and `None` otherwise.
///
/// Variants are unit variants (no fields). Pass each variant to
/// `SceneAppBuilder::scene` and one of them to `SceneAppBuilder::start_scene`.
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(SceneType, Copy, Clone)]
/// enum Screens {
///     Title,
///     Play,
/// }
/// ```
#[proc_macro_derive(SceneType)]
pub fn scenetype_derive(input: TokenStream) -> TokenStream {
    crate::derives::scenetype::derive(input)
}

/// Implements `SharedData` for a struct.
///
/// The trait is a marker. The struct is the value passed to `App::scene_app`
/// and shared by every scene through `Context::data` and `Context::data_mut`.
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// #[derive(SharedData)]
/// struct Score {
///     points: u32,
/// }
/// ```
#[proc_macro_derive(SharedData)]
pub fn shareddata_derive(input: TokenStream) -> TokenStream {
    let mut tokens = input.into_iter();
    let name = loop {
        match tokens.next() {
            Some(TokenTree::Ident(ident)) => {
                let keyword = ident.to_string();
                if keyword == "struct" {
                    match tokens.next() {
                        Some(TokenTree::Ident(name)) => break name.to_string(),
                        _ => panic!("SharedData derive expects the name of a struct"),
                    }
                }
            }
            Some(_) => {}
            None => panic!("SharedData can only be derived for a struct"),
        }
    };

    format!("impl SharedData for {name} {{}}")
        .parse()
        .expect("Failed to build SharedData implementation")
}

/// Use to quickly identify a key or a combination via a string
/// Usage examples:
/// * key!("F2")
/// * key!("Enter")
/// * key!("Alt+F4")
/// * key!("Ctrl+Alt+F")
/// * key!("Ctrl+Shift+Alt+Tab")
///
/// The list of all keys supported by this macro is:
/// * F-commands (`F1` to `F12`)
/// * Letters (`A` to `Z`) - with apper case
/// * Numbers (`0` to `9`)
/// * Arrows (`Up`, `Down`, `Left`, `Right`)
/// * Navigation keys (`PageUp`, `PageDown`, `Home`, `End`)
/// * Deletion and Insertions (`Delete` , `Backspace`, `Insert`)
/// * White-spaces (`Space`, `Tab`)
/// * Other (`Enter`, `Escape`)
///
/// The supported modifiers are:
/// * Shift
/// * Ctrl
/// * Alt
///
/// Modifiers can be used in combination with the simple `+` between them.
#[proc_macro]
pub fn key(input: TokenStream) -> TokenStream {
    crate::key::create(input)
}

/// Creates a Character object with customizable appearance. The `char!` macro provides a convenient way to create
/// characters with specific colors and attributes.
///
/// # Syntax
///
/// The macro supports both positional and named parameters:
///
/// ```no_compile
/// char!(character, foreground_color, background_color)
/// ```
///
/// or
///
/// ```no_compile
/// char!(named_parameters)
/// ```
///
/// # Positional Parameters
///
/// 1. **character** - A character or special character representation
/// 2. **foreground_color** - The foreground color (supports color names and short forms)
/// 3. **background_color** - The background color (supports color names and short forms)
///
/// # Named Parameters
///
/// * `value`, `char`, `ch` - Character or special character representation
/// * `code`, `unicode` - Unicode value of character
/// * `fore`, `foreground`, `forecolor`, `color` - Foreground color (default: Transparent)
/// * `back`, `background`, `backcolor` - Background color (default: Transparent)
/// * `attr`, `attributes` - Character attributes (Bold, Italic, Underline)
///
/// # Color Values
///
/// Colors can be specified using:
/// * their full name (e.g., `Red`, `DarkBlue`) or short forms (e.g., `r` for Red, `db` for DarkBlue)
/// * `Transparent` as `transparent`, `invisible` or `?`
/// * hex format `#RGB` or `#RRGGBB` (e.g. `#F00` or `#FF0000`) — requires the `TRUE_COLORS` feature
/// * RGB format `rgb(r, g, b)` with values from 0 to 255 (e.g. `rgb(255, 128, 0)`). Because this format contains commas, it must be quoted: `fore='rgb(255, 128, 0)'`. Requires the `TRUE_COLORS` feature
///
/// Hex and RGB formats are case-insensitive and generate `Color::RGB(r, g, b)`.
///
/// # Special Characters
///
/// Special characters can be specified by name or special notation:
/// * Arrow symbols: `up`, `/|\`, `down`, `\|/`, `left`, `<-`, `right`, `->`
/// * Triangle symbols: `/\`, `\/`, `<|`, `|>`
/// * Other symbols: `...` for three dots
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// // Red 'A' on yellow background
/// let c = char!("A,red,yellow");
/// let c = char!("A,r,y");
///
/// // Bolded white 'A' on dark blue background
/// let c = char!("A,fore=White,back=DarkBlue,attr=[Bold,Underline]");
/// let c = char!("A,w,db,attr=Bold+Underline");
///
/// // Red left arrow with transparent background
/// let c = char!("<-,red");
/// let c = char!("<-,r");
///
/// // Custom RGB colors (requires the TRUE_COLORS feature)
/// let c = char!("A,#FF0000,#00FF00");
/// let c = char!("A,fore='#F80',back='rgb(10, 20, 30)'");
/// ```
#[proc_macro]
pub fn char(input: TokenStream) -> TokenStream {
    crate::chars::create(input)
}

/// Creates a CharAttribute object that defines colors and attributes for characters.
///
/// # Syntax
///
/// The macro supports both positional and named parameters:
///
/// ```no_compile
/// charattr!(foreground_color, background_color)
/// ```
///
/// or
///
/// ```no_compile
/// charattr!(named_parameters)
/// ```
///
/// # Positional Parameters
///
/// 1. **foreground_color** - The foreground color (supports color names and short forms)
/// 2. **background_color** - The background color (supports color names and short forms)
///
/// # Named Parameters
///
/// * `fore`, `foreground`, `forecolor`, `color` - Foreground color (default: Transparent)
/// * `back`, `background`, `backcolor` - Background color (default: Transparent)
/// * `attr`, `attributes` - Character attributes (Bold, Italic, Underline)
///
/// # Color Values
///
/// Colors can be specified using:
/// * their full name (e.g., `Red`, `DarkBlue`) or short forms (e.g., `r` for Red, `db` for DarkBlue)
/// * `Transparent` as `transparent`, `invisible` or `?`
/// * hex format `#RGB` or `#RRGGBB` (e.g. `#F00` or `#FF0000`) — requires the `TRUE_COLORS` feature
/// * RGB format `rgb(r, g, b)` with values from 0 to 255 (e.g. `rgb(255, 128, 0)`). Because this format contains commas, it must be quoted: `fore='rgb(255, 128, 0)'`. Requires the `TRUE_COLORS` feature
///
/// Hex and RGB formats are case-insensitive and generate `Color::RGB(r, g, b)`.
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
/// // Dark green foreground with transparent background, bold and underlined
/// let attr = charattr!("DarkGreen,Transparent,attr:Bold+Underline");
/// let attr = charattr!("dg,?,attr:Bold+Underline");
///
/// // Creating and using a character attribute
/// let attr = charattr!("red,blue");
/// let c = Character::with_attr('A', attr);
///
/// // Custom RGB colors (requires the TRUE_COLORS feature)
/// let attr = charattr!("#FF0000,#00FF00");
/// let attr = charattr!("fore='rgb(255, 128, 0)',back=#112233");
/// ```
#[proc_macro]
pub fn charattr(input: TokenStream) -> TokenStream {
    crate::chars::create_attr(input)
}

/// Creates a FormatNumber value that describes how an integer or float is rendered.
/// The `numericformat!` macro provides a convenient way to set the base, grouping, padding, decimals, prefix and suffix.
///
/// # Syntax
///
/// The macro supports both positional and named parameters:
///
/// ```no_compile
/// numericformat!(base)
/// ```
///
/// or
///
/// ```no_compile
/// numericformat!(named_parameters)
/// ```
///
/// # Positional Parameters
///
/// 1. **base** - Numeric base: `2`/`bin`/`binary`, `8`/`oct`/`octal`, `10`/`dec`/`decimal` or `16`/`hex`/`hexadecimal`
///
/// # Named Parameters
///
/// * `base`, `radix` - Numeric base (same values as the positional parameter)
/// * `group`, `groups`, `group-size`, `gs` - Digit group size. Allowed values: `0`, `3` or `4`. When omitted, digits are not grouped
/// * `sep`, `separator`, `group-char` - Separator between groups (default: `,`). Must be quoted when it is a comma or a space
/// * `digits`, `representation`, `representation-digits`, `repr` - Minimum number of digits, padded with `0` on the left
/// * `decimals`, `precision` - Number of digits after the decimal point (0 to 8)
/// * `prefix`, `pre` - Text written before the number
/// * `suffix`, `suf` - Text written after the number
/// * `fill`, `width`, `w` - Total width. The number is padded on the left (default fill character: space)
/// * `fillchar`, `fill-char`, `padchar` - Character used by `fill`. Must be a printable ASCII character
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// // Plain decimal
/// let f = numericformat!("dec");
/// let f = numericformat!("10");
///
/// // Thousands separator
/// let f = numericformat!("dec, group: 3");
/// let f = numericformat!("10, group: 3, sep: '_'");
///
/// // Hexadecimal, padded to 8 digits
/// let f = numericformat!("hex, prefix: 0x, digits: 8");
/// let f = numericformat!("base: 16, group: 4, sep: '_', prefix: 0x");
///
/// // Money, with a prefix and two decimals
/// let f = numericformat!("dec, group: 3, decimals: 2, prefix: '$ '");
///
/// // Fixed width, padded with '#'
/// let f = numericformat!("dec, fill: 10, fillchar: '#'");
/// ```
#[proc_macro]
pub fn numericformat(input: TokenStream) -> TokenStream {
    crate::numericformat::create(input)
}

/// Creates a Column object for use in controls like ListView or similar. This macro provides a convenient way to
/// define columns with caption, width, and text alignment.
///
/// # Syntax
///
/// The macro supports both positional and named parameters:
///
/// ```no_compile
/// headercolumn!(caption, width, alignment)
/// ```
///
/// or
///
/// ```no_compile
/// headercolumn!(named_parameters)
/// ```
///
/// # Positional Parameters
///
/// 1. **caption** - The text displayed in the column header
/// 2. **width** - The width of the column in characters
/// 3. **align** - The text alignment within the column
///
/// # Named Parameters
///
/// * `caption`, `name`, `text` - The text displayed in the column header
/// * `width`, `w` - The width of the column in characters (if not specified, uses caption length + 2)
/// * `align`, `a`, `alignment` - Text alignment in the column (Left, Right, or Center)
///
/// # Text Alignment Values
///
/// Alignment can be one of:
/// * `Left` or `L` - Align text to the left
/// * `Right` or `R` - Align text to the right
/// * `Center` or `C` - Center the text
///
/// If not specified, alignment defaults to `Left`.
///
/// # Examples
///
/// ```no_compile
/// // Basic column with default alignment (Left)
/// let col = headercolumn!("'Name', 20");
///
/// // Column with right alignment
/// let col = headercolumn!("'Price', 10, Right");
///
/// // Using named parameters
/// let col = headercolumn!("caption='Date', width=12, align=Center");
/// ```
#[proc_macro]
pub fn headercolumn(input: TokenStream) -> TokenStream {
    crate::column::create(input)
}

/// Creates a new button control. The format is `button!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `name` or `caption` or `text` - the text displayed on the button
/// * `type` - the type of the button. The following values are supported:
///   - **Normal** - a normal button
///   - **Flat** - a flat button
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias)
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```button!("caption='Click me!', type=Flat, x=10, y=10, width=20")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```button!("'Click me!', x:0, y=10, w:20")```
#[proc_macro]
pub fn button(input: TokenStream) -> TokenStream {
    crate::controls::button::create(input)
}

/// Creates a new hyperlink control. The format is `hyperlink!("attributes")` where the attributes are pairs of key-value, separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `name` or `text` - the text displayed by the hyperlink. If not specified, the url itself will be displayed.
/// * `url` or `link` - the url the hyperlink points to (required)
/// * `tooltip` - the text shown when the mouse hovers over the hyperlink
/// * position attributes: `x` and `y`,
/// * size attributes: `width` or `w` (alias)
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```hyperlink!("name='AppCUI-rs', url='https://github.com/gdt050579/AppCUI-rs', tooltip='A cross-platform TUI framework for Rust', x=1, y=1, w=10")```
///
/// Alternatively, the first parameter (if the key is not specified) is considered the name:
///
/// ```hyperlink!("'AppCUI-rs', url:'https://github.com/gdt050579/AppCUI-rs', x:1, y:1, w:10")```
#[proc_macro]
pub fn hyperlink(input: TokenStream) -> TokenStream {
    crate::controls::hyperlink::create(input)
}

/// Creates a new horizontal slider control. The format is `hslider!("attributes")` where the attributes are pairs of key-value, separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `class` - the numeric type used by the slider (**required**). Must be one of: `i8`, `i16`, `i32`, `i64`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `isize`, `usize`, `f32`, `f64`.
/// * `min` - the lower bound of the slider (**required**)
/// * `max` - the upper bound of the slider (**required**)
/// * `step` - the increment used when the value changes by one step (**required**)
/// * `type` - the visual style of the slider, one of **Standard**, **ProgressBar**, **Blocks**, **Ruler** or **Inline** (defaults to **Standard**)
/// * `flags` - one or more of **ShowValue**, **Ticks** or **ValueAsMarker**, separated by `|`
/// * position attributes: `x` and `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias)
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// The first four positional parameters (if the key is not specified) are considered, in order, `class`, `min`, `max` and `step`.
///
/// # Example
///
/// ```hslider!("class:f32, min:0f32, max:10f32, step:1.5f32, x:0, y:1, w:20, h:1, flags:ShowValue")```
///
/// Alternatively, the first four parameters can be given positionally (class, min, max, step):
///
/// ```hslider!("i32, 0, 10, 1, x:0, y:0, w:20, h:1")```
#[proc_macro]
pub fn hslider(input: TokenStream) -> TokenStream {
    crate::controls::hslider::create(input)
}

/// Creates a new checkbox control. The format is `checkbox!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `caption` or `text` - the text displayed near the checkbox
/// * `checked` or `check` - if the checkbox is checked or not
/// * `type` - the type of the checkbox. The following values are supported:
///   - **Standard** - a standard checkbox (`[✓]` or `[ ]`)
///   - **Ascii** - an ascii checkbox (`[X]` or `[ ]`)
///   - **CheckBox** - a checkbox with a check symbol (`☑` or `☐`)
///   - **CheckMark** - a checkbox with a check mark (`✔` or `x`)
///   - **FilledBox** - a checkbox with a filled box (`▣` or `▢`)
///   - **YesNo** - a checkbox with a yes or no symbol (`[Y]` or `[N]`)
///   - **PlusMinus** - a checkbox with a plus or minus symbol (`➕` or `➖`)
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)   
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```checkbox!("caption='Check me!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```checkbox!("'Check me!', x:0, y=10, w:20")```
#[proc_macro]
pub fn checkbox(input: TokenStream) -> TokenStream {
    crate::controls::checkbox::create(input)
}

/// Creates a new rating control. The format is `rating!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `value` or `v` - the initial value (a whole number between 0 and `max`)
/// * `max` or `count` - the largest value (between 1 and 10)
/// * `type` - the visual style of the glyphs. The following values are supported:
///   - **Stars** - `★★★☆☆`
///   - **Circles** - `●●●○○`
///   - **Asterix** - `***--` (plain ASCII)
///   - **Hearts** - `♥♥♥♡♡`
/// * `flags` - one or more (joined with `+`) of:
///   - **ShowValue** - draw the value as ` 3/5` after the glyph row
///   - **Spaced** - draw one space between glyphs
///   - **ReadOnly** - display only: not focusable, ignores keys and mouse
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)   
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```rating!("value:3,max:5,type:Stars,flags:ShowValue+Spaced,x:1,y:1,w:12")```
///
/// The defaults are `value:0`, `max:5`, `type:Stars` and no flags:
///
/// ```rating!("x:1,y:1,w:12")```
#[proc_macro]
pub fn rating(input: TokenStream) -> TokenStream {
    crate::controls::rating::create(input)
}

/// Creates a new radiobox control. The format is `radiobox!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `caption` or `text` - the text displayed near the radiobox
/// * `selected` or `selec` - if the radiobox is selected or not
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)   
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```radiobox!("caption='Select me!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```radiobox!("'Select me!', x:0, y=10, w:20")```
#[proc_macro]
pub fn radiobox(input: TokenStream) -> TokenStream {
    crate::controls::radiobox::create(input)
}

/// Creates a new label control. The format is `label!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `caption` or `text` - the text displayed on the label
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```label!("caption='Hello!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```label!("'Hello!', x:0, y=10, w:20")```
#[proc_macro]
pub fn label(input: TokenStream) -> TokenStream {
    crate::controls::label::create(input)
}

/// Creates a new panel control. The format is `panel!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `caption` or `tile` or `text` - the text displayed on the panel
/// * `type` - the type of the panel. The following values are supported:
///  - **Border** - a normal panel with a border
///  - **Window** - a panel that looks like a window
///  - **Page** - a panel that looks like a page
///  - **TopBar** - a panel that looks like a top bar
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```panel!("caption='Hello!', x=10, y=10, width=20, height=10")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```panel!("'Hello!', x:0, y=10, w:20, h:10, type=Window")```
#[proc_macro]
pub fn panel(input: TokenStream) -> TokenStream {
    crate::controls::panel::create(input)
}

/// Creates a new password control. The format is `password!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `password` or `pass`- the password displayed in the control
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```password!("password='1234', x=10, y=10, width=20")```
#[proc_macro]
pub fn password(input: TokenStream) -> TokenStream {
    crate::controls::password::create(input)
}

/// Creates a [`Window`](https://docs.rs/appcui/latest/appcui/ui/struct.Window.html).
/// The format is `window!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `title`, `caption`, or `text` (first positional parameter) - Window title
/// * `flags` - Initialization flags (optional). Can be:
///   - **Sizeable** - The user can resize the window
///   - **NoCloseButton** - Hides the close button
///   - **FixedPosition** - The window cannot be dragged
///   - **NoTitle** - Hides the title text
///   - Combine flags with `+`
/// * `type` - Border style (optional). Can be **Classic** (default), **Rounded**, **Panel**, or **Borderless**
/// * `background`, `back`, or `bg` - Background tint (optional). Can be **Normal** (default), **Error**, **Warning**, or **Notification**
/// * `tag` - Short text shown in the title bar (optional)
/// * `hotkey`, `hot-key`, or `key` - Focus hotkey (optional). Use a key such as `Alt+F` or **auto**
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Window dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, and the corner variants
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Fill
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let win = window!("'Editor', d:f");
/// let win = window!("title: 'Settings', type: Rounded, flags: Sizeable+FixedPosition, background: Warning");
/// ```
#[proc_macro]
pub fn window(input: TokenStream) -> TokenStream {
    crate::controls::window::create(input)
}

/// Creates a toolbar item for a window toolbar.
/// The format is `toolbaritem!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `caption` or `text` (first positional parameter) - Text drawn on the item
/// * `type` (required) - One of **Label**, **Button**, **CheckBox**, or **SingleChoice**
/// * `checked` or `check` - Initial checked state for a **CheckBox** (optional, default `false`)
/// * `tooltip` - Hover text (optional)
/// * `visible` - When `false`, the item starts hidden (optional)
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let label = toolbaritem!("first, type: label");
/// let button = toolbaritem!("'+', type: button, tooltip: 'Click to increase'");
/// let check = toolbaritem!("caption: 'Wrap', type: CheckBox, checked: true");
/// ```
#[proc_macro]
pub fn toolbaritem(input: TokenStream) -> TokenStream {
    crate::controls::toolbaritem::create(input)
}

/// Creates a new colorpicker control. The format is `colorpicker!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `color` - the color selected by the colorpicker. Could be one of the following: **Black**, **DakrBlue**, **DarkGreen**, **Teal**, **DarkRed**, **Magenta**, **Olive**, **Gray**, **Silver**, **Blue**, **Green**, **Aqua**, **Red**, **Pink**, **Yellow**, **White** or **Transparent**
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```colorpicker!("color=Red, x=10, y=10, width=20")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the color:
///
/// ```colorpicker!("Red, x:0, y=10, w:20")```
#[proc_macro]
pub fn colorpicker(input: TokenStream) -> TokenStream {
    crate::controls::colorpicker::create(input)
}

/// Creates a new three-state box control. The format is `threestatebox!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `caption` or `text` - the text displayed near the threestatebox
/// * `state` - the state of the threestatebox. The following values are supported:
///   - **Checked** - the threestatebox is checked
///   - **Unchecked** - the threestatebox is unchecked
///   - **Unknown** - the threestatebox is in indeterminate state
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```threestatebox!("caption='Check me!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the caption:
///
/// ```threestatebox!("'Check me!', x:0, y=10, w:20")```
#[proc_macro]
pub fn threestatebox(input: TokenStream) -> TokenStream {
    crate::controls::threestatebox::create(input)
}

/// Creates a new canvas control for custom drawing operations.
/// The format is `canvas!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `size` or `sz` or `surface` (required, first positional parameter) - Size of the canvas. Can be specified in two formats:
///   - `width,height` - Using comma as separator (e.g. `40,20`)
///   - `width x height` - Using 'x' as separator (e.g. `40x20`)
///     Values must be positive integers between 1 and 32000
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars when content exceeds the canvas size
/// * `background` or `back` - Background character and attributes (optional). Format: `{char,color,background_color}`
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic canvas with size using comma
/// let canvas = canvas!("'40,20', x=1, y=1");
///
/// // Basic canvas with size using 'x' format
/// let canvas = canvas!("40x20, x=1, y=1");
///
/// // Canvas with scrollbars and background
/// let canvas = canvas!(
///     "size: 50x25,
///     flags: ScrollBars,
///     back: {' ', White, Blue},
///     lsm: 2,
///     tsm: 1,
///     x=2, y=2"
/// );
///
/// // Canvas with custom background
/// let canvas = canvas!(
///     "'30,15',
///     back: {'#', Yellow, DarkBlue},
///     x=3, y=3"
/// );
/// ```
#[proc_macro]
pub fn canvas(input: TokenStream) -> TokenStream {
    crate::controls::canvas::create(input)
}

/// Creates a new image viewer control for displaying images with various rendering options.
/// The format is `imageviewer!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `image` (required) - The image to display. Can be:
///   - A string representation using pipe characters `|` to delimit rows
///   - Color codes: '0'/' ' (black), 'B'/'1' (dark blue), 'G'/'2' (dark green), etc.
/// * `charset` or `char_set` - Character set for rendering (optional). Can be:
///   - **SmallBlocks** (default) - Uses small block characters
///   - **LargeBlocks** - Uses large block characters
///   - **DitheredShades** - Uses dithered shading
///   - **Braille** - Uses braille characters
///   - **AsciiArt** - Uses ASCII art characters
/// * `scale` - Scaling percentage (optional). Can be:
///   - **100** (default) - No scaling
///   - **50** - 50% scaling
///   - **33** - 33% scaling
///   - **25** - 25% scaling
///   - **20** - 20% scaling
///   - **10** - 10% scaling
///   - **5** - 5% scaling
/// * `color_schema` or `colorschema` or `cs` - Color schema (optional). Can be:
///   - **Auto** (default) - Automatic color detection
///   - **Color16** - 16-color mode
///   - **TrueColors** - True color mode (if feature enabled)
///   - **GrayScale4** - 4-level grayscale
///   - **GrayScaleTrueColors** - True color grayscale (if feature enabled)
///   - **BlackAndWhite** - Black and white mode
/// * `luminance_threshold` or `lt` - Luminance threshold percentage (optional, 0-100)
///   - Controls the threshold for black/white conversion
///   - Default: 50%
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows horizontal and vertical scrollbars
/// * `background` or `back` - Background character (optional)
/// * `left-scroll-margin` or `lsm` - Left scroll margin (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic image viewer
/// let iv = imageviewer!("image:'|RRRR|,|R..R|,|R..R|,|RRRR|', x=1, y=1, width=20, height=10");
///
/// // Image viewer with custom rendering options
/// let iv = imageviewer!(
///     "image: '|BB..........BB|,|B..rr....rr..B|,|..rrrr..rrrr..|',
///      charset: Braille,
///      scale: 50%,
///      color_schema: BlackAndWhite,
///      luminance_threshold: 30%,
///      flags: ScrollBars,
///      x=2, y=2, width=40, height=20"
/// );
///
/// // Image viewer with ASCII art
/// let iv = imageviewer!(
///     "image: '|RGB|,|YWr|',
///      charset: AsciiArt,
///      scale: 25,
///      color_schema: Color16,
///      x=3, y=3, width=60, height=30"
/// );
/// ```
///
/// # Image Format
/// Images are defined using a string format where:
/// - Pipe characters `|` delimit rows
/// - Single characters represent colored pixels
/// - Color codes: '0'/' ' (black), 'B'/'1' (dark blue), 'G'/'2' (dark green), 'T'/'3' (teal),
///   'R'/'4' (dark red), 'M'/'m'/'5' (magenta), '6'/'o'/'O' (olive), 'S'/'7' (silver),
///   's'/'8' (gray), 'b'/'9' (blue), 'g' (green), 'A'/'a'/'t' (aqua), 'r' (red),
///   'P'/'p' (pink), 'Y'/'y' (yellow), 'W'/'w' (white)
#[proc_macro]
pub fn imageviewer(input: TokenStream) -> TokenStream {
    crate::controls::imageviewer::create(input)
}

/// Creates a new tab control for organizing content into multiple pages.
/// The format is `tab!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `tabs` - List of tab captions. Format: `[Tab1, Tab2, ...]`
/// * `type` - Tab type (optional). Can be:
///   - **OnTop** (default) - Tabs are displayed at the top
///   - **OnBottom** - Tabs are displayed at the bottom
///   - **OnLeft** - Tabs are displayed on the left side
///   - **HiddenTabs** - Tabs are hidden
/// * `flags` - Control flags (optional). Can be:
///   - **TransparentBackground** - Uses transparent background
///   - **TabsBar** - Shows a bar for tabs
/// * `tabwidth` or `tab-width` or `tw` - Width of each tab (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic tab with top tabs
/// let tab = tab!("tabs=['Tab 1', 'Tab 2'], x=1, y=1, width=40, height=20");
///
/// // Tab with bottom tabs and transparent background
/// let tab = tab!(
///     "tabs: ['First', 'Second', 'Third'],
///     type: OnBottom,
///     flags: TransparentBackground,
///     x=2, y=2, width=50, height=25"
/// );
///
/// // Tab with left tabs and custom width
/// let tab = tab!(
///     "tabs=['Settings', 'Help'],
///     type: OnLeft,
///     tabwidth: 15,
///     x=3, y=3, width=60, height=30"
/// );
/// ```
///
/// The caption of each tab may contain the special character `&` that indicates that the next character is a hot-key.
/// For example, constructing a tab with the caption `&Start` will set up the text of the tab to `Start` and will set up character `S` as the hot key to activate that tab.
#[proc_macro]
pub fn tab(input: TokenStream) -> TokenStream {
    crate::controls::tab::create(input)
}

/// Creates a new accordion control for displaying collapsible content sections.
/// The format is `accordion!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `panels` (required) - List of panel captions. Format: `[Panel1, Panel2, ...]`
/// * `flags` - Control flags (optional). Can be:
///   - **TransparentBackground** - Uses transparent background
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment value (optional). Can be:
///     - **topleft**/**lefttop**/**tl**/**lt** - Aligns from top-left corner
///     - **top**/**t** - Aligns from top center
///     - **topright**/**righttop**/**tr**/**rt** - Aligns from top-right corner
///     - **right**/**r** - Aligns from right center
///     - **bottomright**/**rightbottom**/**br**/**rb** - Aligns from bottom-right corner
///     - **bottom**/**b** - Aligns from bottom center
///     - **bottomleft**/**leftbottom**/**lb**/**bl** - Aligns from bottom-left corner
///     - **left**/**l** - Aligns from left center
///     - **center**/**c** - Aligns from center
///   - `dock`/`d` - Docking value (optional). Can be:
///     - **topleft**/**lefttop**/**tl**/**lt** - Docks to top-left corner
///     - **top**/**t** - Docks to top
///     - **topright**/**righttop**/**tr**/**rt** - Docks to top-right corner
///     - **right**/**r** - Docks to right
///     - **bottomright**/**rightbottom**/**br**/**rb** - Docks to bottom-right corner
///     - **bottom**/**b** - Docks to bottom
///     - **bottomleft**/**leftbottom**/**lb**/**bl** - Docks to bottom-left corner
///     - **left**/**l** - Docks to left
///     - **center**/**c** - Docks to center
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic accordion with panels
/// let acc = accordion!("panels=['Section 1', 'Section 2'], x=1, y=1, width=40, height=20");
///
/// // Accordion with transparent background
/// let acc = accordion!(
///     "panels: ['First', 'Second', 'Third'],
///     flags: TransparentBackground,
///     x=2, y=2, width=50, height=25"
/// );
///
/// // Accordion with custom layout
/// let acc = accordion!(
///     "panels=['Settings', 'Help'],
///     dock: left,
///     width: 20,
///     height: 30"
/// );
/// ```
///
/// The caption of each panel may contain the special character `&` that indicates that the next character is a hot-key.
/// For example, constructing a panel with the caption `&Start` will set up the text of the panel to `Start` and will set up character `S` as the hot key to activate that panel.
#[proc_macro]
pub fn accordion(input: TokenStream) -> TokenStream {
    crate::controls::accordion::create(input)
}

/// Creates a new keyselector control. The format is `keyselector!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `key` - the key selected by the keyselector. The key should be a valid key (see the `key!` macro)
/// * `flags` - the flags of the keyselector. The following values are supported:
///   - **AcceptEnter** - the keyselector will process the Enter key
///   - **AcceptEscape** - the keyselector will process the Escape key
///   - **AcceptTab** - the keyselector will process the Tab key
///   - **ReadOnly** - the keyselector is read-only
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```keyselector!("key='F2', x=10, y=10, width=20")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the key:
///
/// ```keyselector!("'Ctrl+Alt+F2', x:0, y=10, w:20")```
#[proc_macro]
pub fn keyselector(input: TokenStream) -> TokenStream {
    crate::controls::keyselector::create(input)
}

/// Creates a new textfield control. The format is `textfield!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `text` - the text displayed in the textfield
/// * `flags` - the flags of the textfield. The following values are supported:
///   - **ProcessEnter** - the textfield will process the Enter key
///   - **ReadOnly** - the textfield is read-only
///   - **DisableAutoSelectOnFocus** - the text will not be selected when the textfield receives the focus
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```textfield!("text='Hello!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the text:
///
/// ```textfield!("'Hello!', x:0, y=10, w:20")```
#[proc_macro]
pub fn textfield(input: TokenStream) -> TokenStream {
    crate::controls::textfield::create(input)
}

/// Creates a new markdown composer control - an editable multi-line text control
/// that renders markdown while you type.
/// The format is `markdown_composer!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// Recognized markdown: `**bold**`, `_italic_`, `` `code` ``, ```` ```code block``` ````,
/// `-` or `*` for bullets and `>` for quotes. By default the markers themselves are hidden
/// and only the formatting is shown.
///
/// # Parameters
/// * `content` or `text` (optional, first positional parameter) - The initial markdown text. Defaults to an empty document.
/// * `flags` - Control flags (optional). Can be:
///   - **ShowMarkers** - Keeps the markdown markers visible instead of hiding them
///   - **Emoticons** - Replaces text emoticons written between colons with emoji as you type (`:B):` becomes 😎, `:<3:` becomes ❤). Not applied inside code
///   - **ReadOnly** - The text can be read, selected, copied and scrolled, but not edited by the user
/// * `emoji` (optional) - The character that opens the emoji suggestion list, for example `emoji: ':'`
/// * `lists` (optional) - Any number of suggestion lists, each one written between `{` and `}`:
///   - the first value (or `trigger`) is the character that opens the list
///   - `items: ['...', ...]` - the names shown and inserted
///   - `values: [{name, value}, ...]` - the names shown, each one inserting its own value
///   - `flags` (optional) - **RemoveTrigger** removes the trigger character when an item is inserted
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// Suggestion lists can also be added later on the instance with
/// [`MarkdownComposer::add_list`], [`MarkdownComposer::add_list_with_values`] or
/// [`MarkdownComposer::add_emoji_list`]. To react to edits or to Ctrl+Enter, implement
/// [`MarkdownComposerEvents`] on the parent window.
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Empty editor
/// let mc = markdown_composer!("x:1, y:1, width:40, height:10");
///
/// // Editor with initial content
/// let mc = markdown_composer!("'# Notes\n\nWrite **here**', x:1, y:1, width:40, height:10");
///
/// // Editor that keeps the markdown markers visible while editing
/// let mc = markdown_composer!(
///     "content: '# Draft\n\n- first item\n- second item',
///     flags: ShowMarkers,
///     x:2, y:2, width:50, height:15"
/// );
///
/// // Editor that turns :B): into 😎 while typing
/// let mc = markdown_composer!("x:1, y:1, width:40, height:10, flags: Emoticons");
///
/// // Editor with emoji list and two suggestion lists
/// let mc = markdown_composer!(
///     "l:0, t:0, r:0, b:0, emoji: ':',
///     lists: [
///         {'@', items: ['Ana', 'Bogdan', 'Cristina'], flags: RemoveTrigger},
///         {trigger: '#', values: [{bug, '🐛'}, {todo, '📝'}]}
///     ]"
/// );
/// ```
#[proc_macro]
pub fn markdown_composer(input: TokenStream) -> TokenStream {
    crate::controls::markdown_composer::create(input)
}

/// Creates a new richtextfield control. The format is `richtextfield!("attributes")` where the attributes are pairs of key-value, separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `text` (or `caption`) - the text displayed in the richtextfield
/// * `flags` - the flags of the richtextfield. The following values are supported:
///   - **ProcessEnter** - the richtextfield will process the Enter key
///   - **ReadOnly** - the richtextfield is read-only
///   - **DisableAutoSelectOnFocus** - the text will not be selected when the richtextfield receives focus
///   - **KeepParserColors** - parser colors stay visible when the richtextfield is not focused
/// * position attributes: `x` and `y`
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias)
/// * margin attributes: `left` or `l` (alias), `right` or `r` (alias), `top` or `t` (alias), `bottom` or `b` (alias)
/// * Alignment attributes:
///   - `align` or `a` (alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d` (alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```richtextfield!("text='Hello!', x=10, y=10, width=20, height=2")```
///
/// Alternatively, the first parameter (if the key is not specified) is considered the text:
///
/// ```richtextfield!("'Hello!', x:0, y=10, w:20")```
#[proc_macro]
pub fn richtextfield(input: TokenStream) -> TokenStream {
    crate::controls::richtextfield::create(input)
}

/// Creates a new selector control for choosing enum values.
/// The format is `selector!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `enum` or `class` (required, first positional parameter) - The enum type to use for selection
/// * `value` - Initial selected enum variant (optional)
/// * `flags` - Control flags (optional). Can be:
///   - **AllowNoneVariant** - Allows selecting no value (None)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic selector
/// let sel = selector!("MyEnum, x=1, y=1, width=20");
///
/// // Selector with initial value
/// let sel = selector!(
///     "enum: MyEnum,
///     value: Variant1,
///     x=2, y=2, width=25"
/// );
///
/// // Selector that allows no selection
/// let sel = selector!(
///     "MyEnum,
///     flags: AllowNoneVariant,
///     x=3, y=3, width=30"
/// );
/// ```
#[proc_macro]
pub fn selector(input: TokenStream) -> TokenStream {
    crate::controls::selector::create(input)
}

/// Creates a new combobox control for selecting from a list of items.
/// The format is `combobox!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `items` - List of strings to populate the combobox (required). Format: `['item1', 'item2', ...]`
/// * `index` or `selected_index` - Index of the initially selected item (optional, 0-based)
/// * `flags` - Control flags (optional). Can be:
///   - **ShowDescription** - Shows a description for each item
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic combobox with items
/// let cb = combobox!("items=['Option 1', 'Option 2', 'Option 3'], x=1, y=1, width=20");
///
/// // Combobox with initial selection
/// let cb = combobox!(
///     "items: ['Red', 'Green', 'Blue'],
///     index: 1,
///     x=2, y=2, width=25"
/// );
///
/// // Combobox with descriptions
/// let cb = combobox!(
///     "items: ['Item 1', 'Item 2'],
///     flags: ShowDescription,
///     x=3, y=3, width=30"
/// );
/// ```
#[proc_macro]
pub fn combobox(input: TokenStream) -> TokenStream {
    crate::controls::combobox::create(input)
}

/// Creates a new dropdown list control for selecting from a list of items.
/// The format is `dropdownlist!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `class` or `type` (required, first positional parameter) - The type of items to display in the dropdown
/// * `flags` - Control flags (optional). Can be:
///   - **AllowNoneSelection** - Allows selecting no value (None)
///   - **ShowDescription** - Shows a description for each item
/// * `symbolsize` - Size of the symbol displayed for each item (optional). Can be:
///   - **0** - No symbol
///   - **1** - Small symbol
///   - **2** - Medium symbol
///   - **3** - Large symbol
/// * `none` - Text to display when no item is selected (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic dropdown list
/// let dd = dropdownlist!("MyEnum, x=1, y=1, width=20");
///
/// // Dropdown with flags and symbol size
/// let dd = dropdownlist!(
///     "type: MyEnum,
///     flags: AllowNoneSelection+ShowDescription,
///     symbolsize: 2,
///     none: 'Select an option',
///     x=2, y=2, width=25"
/// );
///
/// // Dropdown with custom none text
/// let dd = dropdownlist!(
///     "MyEnum,
///     none: 'No selection',
///     x=3, y=3, width=30"
/// );
/// ```
#[proc_macro]
pub fn dropdownlist(input: TokenStream) -> TokenStream {
    crate::controls::dropdownlist::create(input)
}

/// Creates a new listbox control. The format is `listbox!("attributes")` where the attributes are pairs of key-value, separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `flags` - The flags of the listbox. The following values are supported:
///   - **ScrollBars** - Adds scrollbars to the listbox
///   - **SearchBar** - Adds a search bar for filtering items
///   - **CheckBoxes** - Adds checkboxes for multiple selection
///   - **AutoScroll** - Automatically scrolls to newly added items
///   - **HighlightSelectedItemWhenInactive** - Highlights selected item even when inactive
/// * `items` - A list of strings to populate the listbox with. Format: `['item1', 'item2', ...]`
/// * `index` or `selected_index` - The index of the initially selected item (0-based)
/// * `lsm` or `left-scroll-margin` - Left scroll margin in characters
/// * `tsm` or `top-scroll-margin` - Top scroll margin in characters
/// * `em` or `empty-message` - Message to display when the listbox is empty
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, TopLeft, TopRight, BottomLeft, BottomRight
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, TopLeft, TopRight, BottomLeft, BottomRight
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic listbox with items
/// let lb = listbox!("items=['Red', 'Green', 'Blue'], x=1, y=1, width=20, height=10");
///
/// // Listbox with scrollbars and search
/// let lb = listbox!("flags: ScrollBars+SearchBar, x=0, y=0, width=30, height=15");
///
/// // Listbox with checkboxes and initial selection
/// let lb = listbox!("flags: CheckBoxes, items=['Option 1', 'Option 2'], index: 1, x=2, y=2, width=25, height=8");
/// ```
#[proc_macro]
pub fn listbox(input: TokenStream) -> TokenStream {
    crate::controls::listbox::create(input)
}

/// Creates a new virtual list box control. The format is `virtuallistbox!("attributes")` where the attributes are pairs of key-value, separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// A virtual list box does not own its items: it only knows how many there are, and asks for the visible ones
/// through the `on_items_requested` event (see `VirtualListBoxEvents`).
/// The following attributes are supported:
/// * `count` or `c` - The number of items (default: 0). It can be changed later with `set_count`
/// * `flags` - The flags of the virtual list box. The following values are supported:
///   - **ScrollBars** - Adds scrollbars to the list
///   - **CheckBoxes** - Adds a check box in front of every item
///   - **HighlightSelectedItemWhenInactive** - Highlights the current item even when the list does not have the focus
///   - **MultiLine** - An item can have more than one line (lines are separated by new line characters)
///   - **WordWrap** - Long lines are wrapped to the width of the list
///   - **SmallIcons** - Adds a one character icon in front of every item
///   - **LargeIcons** - Adds a two characters icon in front of every item
///   - **AutoScroll** - The last item becomes the current item when new items are added
/// * `index` or `selected_index` - The index of the initially selected item (0-based)
/// * `mih` or `max-item-height` - The maximum height of an item, in lines (1 to 255, default: 32)
/// * `em` or `empty-message` - Message to display when the list has no items
/// * `lt` or `loading-text` - Text shown for an item that was requested but not provided yet (default: `Loading ...`)
/// * `et` or `error-text` - Text shown for an item marked with `set_item_error` (default: `<error>`)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, TopLeft, TopRight, BottomLeft, BottomRight
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, TopLeft, TopRight, BottomLeft, BottomRight
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // a list with 1.000.000 items and scrollbars
/// let vlb = virtuallistbox!("count: 1000000, d:f, flags: ScrollBars");
///
/// // multi-line items with check boxes and large icons, at most 3 lines per item
/// let vlb = virtuallistbox!("c: 244, d:f, flags: ScrollBars+CheckBoxes+LargeIcons+MultiLine, mih: 3");
///
/// // custom texts for items that are still loading or failed to load
/// let vlb = virtuallistbox!("c: 100, x:1, y:1, w:40, h:10, lt: '... loading', et: '<failed to load>', em: 'No records'");
/// ```
#[proc_macro]
pub fn virtuallistbox(input: TokenStream) -> TokenStream {
    crate::controls::virtuallistbox::create(input)
}

/// Creates a new numeric selector control for selecting numeric values.
/// The format is `numericselector!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - The numeric type to use. Supported types:
///   - Integer types: `i8`, `i16`, `i32`, `i64`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `isize`, `usize`
///   - Floating point types: `f32`, `f64`
/// * `value` (optional, second positional parameter) - Initial value
/// * `min` (optional, third positional parameter) - Minimum allowed value
/// * `max` (optional, fourth positional parameter) - Maximum allowed value
/// * `step` (optional, fifth positional parameter) - Step size for increment/decrement
/// * `flags` - Control flags (optional). Can be:
///   - **HideButtons** - Hides the increment/decrement buttons
///   - **ReadOnly** - Makes the control read-only
/// * `format` or `numericformat` or `nf` - Number format (optional). Can be:
///   - **Decimal** (default) - Standard decimal format
///   - **Percentage** - Displays value as percentage
///   - **DigitGrouping** - Uses digit grouping (e.g. 1,000)
///   - **Hex** - Displays value in hexadecimal
///   - **Size** - Displays value as a size (e.g. KB, MB)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic integer selector
/// let ns = numericselector!("i32, value: 42, x=1, y=1, width=10");
///
/// // Float selector with custom range and step
/// let ns = numericselector!(
///     "f64,
///     value: 3.14,
///     min: 0.0,
///     max: 10.0,
///     step: 0.1,
///     format: Percentage,
///     x=2, y=2, width=15"
/// );
///
/// // Read-only selector with digit grouping
/// let ns = numericselector!("u64, flags: ReadOnly, format: DigitGrouping, x=3, y=3, width=20");
/// ```
#[proc_macro]
pub fn numericselector(input: TokenStream) -> TokenStream {
    crate::controls::numericselector::create(input)
}

/// Creates a new menu item for use in menus.
/// The format is `menuitem!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `caption` or `text` (required, first positional parameter) - The text displayed in the menu
/// * `shortcut` or `shortcutkey` or `key` (optional, second positional parameter) - Keyboard shortcut for the menu item
/// * `cmd` or `command` or `cmd-id` or `command-id` (required, third positional parameter) - Command identifier
/// * `type` - Menu item type (optional, auto-detected based on other parameters). Can be:
///   - **Command** (default) - Regular menu command
///   - **CheckBox** - Checkable menu item
///   - **SingleChoice** - Radio button style menu item
///   - **SubMenu** - Menu item that opens a submenu
///   - **Line** or **Separator** - Menu separator line
/// * `enable` or `enabled` - Whether the menu item is enabled (optional, defaults to true)
/// * `check` or `checked` - Whether a checkbox menu item is checked (optional, defaults to false)
/// * `select` or `selected` - Whether a single choice menu item is selected (optional, defaults to false)
/// * `items` or `subitems` - List of submenu items (required for SubMenu type)
/// * `class` - Class name for command resolution (optional)
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic command menu item
/// let item = menuitem!("'Open File', shortcut: 'Ctrl+O', cmd: 'OpenFile'");
///
/// // Checkbox menu item
/// let item = menuitem!(
///     "caption: 'Show Toolbar',
///     shortcut: 'Ctrl+T',
///     cmd: 'ToggleToolbar',
///     checked: true"
/// );
///
/// // Single choice menu item
/// let item = menuitem!(
///     "'View Mode',
///     shortcut: 'Ctrl+M',
///     cmd: 'ChangeViewMode',
///     selected: true"
/// );
///
/// // Submenu with items
/// let item = menuitem!(
///     "'Recent Files',
///     items: [
///         {'Open File 1', cmd: 'OpenFile1'},
///         {'Open File 2', cmd: 'OpenFile2'}
///     ]"
/// );
///
/// // Separator line
/// let item = menuitem!("'---'");
/// ```
#[proc_macro]
pub fn menuitem(input: TokenStream) -> TokenStream {
    crate::menu::menuitem::create(input, None)
}

/// Creates a new menu that can contain menu items.
/// The format is `menu!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `items` or `subitems` - List of menu items to include in the menu (optional)
/// * `class` - Class name for command resolution (optional)
///
/// Menu items can be created using the `menuitem!` macro and can be of various types:
/// * Regular commands
/// * Checkboxes
/// * Single choice items
/// * Submenus
/// * Separator lines
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic menu with items
/// let menu = menu!(
///     "items: [
///         {'Open File', shortcut: 'Ctrl+O', cmd: 'OpenFile'},
///         {'Save', shortcut: 'Ctrl+S', cmd: 'SaveFile'},
///         {'---'},
///         {'Exit', shortcut: 'Alt+F4', cmd: 'Exit'}
///     ]"
/// );
///
/// // Menu with submenus
/// let menu = menu!(
///     "items: [
///         {'Show Toolbar', shortcut: 'Ctrl+T', cmd: 'ToggleToolbar', checked: true},
///         {'---'},
///         {'Zoom',
///             items: [
///                 {'Zoom In', shortcut: 'Ctrl++', cmd: 'ZoomIn'},
///                 {'Zoom Out', shortcut: 'Ctrl+-', cmd: 'ZoomOut'},
///                 {'Reset Zoom', shortcut: 'Ctrl+0', cmd: 'ResetZoom'}
///             ]
///         }
///     ]"
/// );
///
/// // Menu with class specification
/// let menu = menu!(
///     "class: 'MyWindow',
///     items: [
///         {'Cut', shortcut: 'Ctrl+X', cmd: 'Cut'},
///         {'Copy', shortcut: 'Ctrl+C', cmd: 'Copy'},
///         {'Paste', shortcut: 'Ctrl+V', cmd: 'Paste'}
///     ]"
/// );
/// ```
#[proc_macro]
pub fn menu(input: TokenStream) -> TokenStream {
    crate::menu::menu::create(input, None)
}

/// Creates a new horizontal line control.
/// The format is `hline!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `text` or `caption` (optional, first positional parameter) - Text to display if HasTitle flag is set
/// * `flags` - Line initialization flags (optional). Can be:
///   - **DoubleLine** - Uses double line characters instead of single
///   - **HasTitle** - Shows the text/caption in the middle of the line
///   - **MergeBorders** - Merges the borders of the line with the borders of the window (use box junctions to draw the line)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w` - Width of the line (required)
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Simple line
/// let line = hline!("x=0, y=0, width=40");
///
/// // Double line with title
/// let line = hline!("'Section Title', flags: [DoubleLine,HasTitle], width=40");
/// ```
#[proc_macro]
pub fn hline(input: TokenStream) -> TokenStream {
    crate::controls::hline::create(input)
}

/// Creates a new vertical line control.
/// The format is `vline!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `flags` - Line initialization flags (optional). Can be:
///   - **DoubleLine** - Uses double line characters instead of single
///   - **MergeBorders** - Merges the borders of the line with the borders of the window (use box junctions to draw the line)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `height`/`h` - Height of the line (required)
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Simple line
/// let line = vline!("x=0, y=0, height=20");
///
/// // Double line
/// let line = vline!("flags: DoubleLine, height=20, dock: left");
/// ```
#[proc_macro]
pub fn vline(input: TokenStream) -> TokenStream {
    crate::controls::vline::create(input)
}

/// Creates a new vertical splitter control for resizing two vertical panes.
/// The format is `vsplitter!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `pos` (optional, first positional parameter) - Initial position of the splitter
/// * `resize`, `resize-behavior`, `on-resize`, `rb` - Resize behavior (optional). Can be:
///   - **PreserveAspectRatio** (default) - Maintains relative sizes when parent resizes
///   - **PreserveLeftPanelSize** - Keeps left panel size fixed
///   - **PreserveRightPanelSize** - Keeps right panel size fixed
/// * `flags` - Splitter initialization flags (optional). Can be:
///   - **MergeBorders** - Merges the borders of the splitter with the borders of the window (use box junctions to draw the splitter)
/// * `min-left-width`, `mintopwidth`, `mlw` - Minimum width for the left panel
/// * `min-right-width`, `minbottomwidth`, `mrw` - Minimum width for the right panel
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `height`/`h` - Height of the splitter (required)
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Simple splitter
/// let split = vsplitter!("width=40, height=20");
///
/// // Advanced configuration
/// let split = vsplitter!(
///     "x=0, y=0, height=20, width=40,
///     resize: PreserveLeftPanelSize,
///     flags: MergeBorders,
///     minleftwidth: 30,
///     minrightwidth: 40"
/// );
/// ```
#[proc_macro]
pub fn vsplitter(input: TokenStream) -> TokenStream {
    crate::controls::vsplitter::create(input)
}

/// Creates a new horizontal splitter control for resizing two horizontal panes.
/// The format is `hsplitter!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `pos` (optional, first positional parameter) - Initial position of the splitter
/// * `resize`, `resize-behavior`, `on-resize`, `rb` - Resize behavior (optional). Can be:
///   - **PreserveAspectRatio** (default) - Maintains relative sizes when parent resizes
///   - **PreserveTopPanelSize** - Keeps top panel size fixed
///   - **PreserveBottomPanelSize** - Keeps bottom panel size fixed
/// * `flags` - Splitter initialization flags (optional). Can be:
///   - **MergeBorders** - Merges the borders of the splitter with the borders of the window (use box junctions to draw the splitter)
/// * `min-top-height`, `mintopheight`, `mth` - Minimum height for the top panel
/// * `min-bottom-height`, `minbottomheight`, `mbh` - Minimum height for the bottom panel
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w` - Width of the splitter (required)
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Simple splitter
/// let split = hsplitter!("x:0, y:0, width=40, height=20");
///
/// // Advanced configuration
/// let split = hsplitter!(
///     "x=0, y=0, width=40, height=20,
///     resize: PreserveTopPanelSize,
///     flags: MergeBorders,
///     mintopheight: 10,
///     minbottomheight: 15"
/// );
/// ```
#[proc_macro]
pub fn hsplitter(input: TokenStream) -> TokenStream {
    crate::controls::hsplitter::create(input)
}

/// Creates a new DatePicker control for selecting dates.
/// The format is `datepicker!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `date` (optional, first positional parameter) - Initial date in YYYY-MM-DD format or any format supported by NaiveDate
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // With explicit date
/// let dp = datepicker!("2024-06-13, x=1, y=1, width=19, height=1");
///
/// // With named parameter and layout
/// let dp = datepicker!("date: 2024-06-13, dock: center, width: 19, margin: 1");
/// ```
#[proc_macro]
pub fn datepicker(input: TokenStream) -> TokenStream {
    crate::controls::datepicker::create(input)
}

/// Creates a new ListView control for displaying a list of items of type T.
/// The format is `listview!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - The type T of items to display
/// * `flags` - ListView initialization flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars
///   - **SearchBar** - Enables search functionality
///   - **CheckBoxes** - Adds checkboxes to items
///   - **ShowGroups** - Enables item grouping
///   - **SmallIcons** - Uses small icons
///   - **LargeIcons** - Uses large icons
///   - **CustomFilter** - Enables custom filtering
///   - **NoSelection** - Disables item selection
///   - **MergeBorders** - Merges the borders of the list view with the borders of the window (use box junctions to draw the list view)
/// * `view` or `viewmode` or `vm` - View mode (optional). Can be:
///   - **Details** - Shows items in details view with columns
///   - **Columns(N)** - Shows items in N columns (N from 1 to 10)
/// * `columns` - Column definitions for details view (optional). Format: [{Name,Width,Align},...]
/// * `lsm` or `left-scroll-margin` - Left scroll margin in characters (optional)
/// * `tsm` or `top-scroll-margin` - Top scroll margin in characters (optional)
/// * Layout parameters: x, y, width/w, height/h, align/a, dock/d, etc.
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic usage
/// let lv = listview!("type: MyType, flags: ScrollBars, x=0, y=0, width=40, height=20");
///
/// // With columns in details view
/// let lv = listview!(
///     "MyType,
///     view: Details,
///     columns: [{Name,10,left}, {Age,5,right}],
///     x=1, y=1, width=50, height=25"
/// );
///
/// // Multi-column view
/// let lv = listview!("class: MyType, view: Columns(3), x=2, y=2, width=60, height=30");
/// ```
///
/// The type T must implement the `ListItem` trait. For columns, use the `#[Column]` attribute
/// on struct fields to define how they should be displayed.
#[proc_macro]
pub fn listview(input: TokenStream) -> TokenStream {
    crate::controls::listview::create(input)
}

/// Creates a new toggle button control that can be toggled on/off.
/// The format is `togglebutton!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `caption` or `name` or `text` (required, first positional parameter) - The text displayed on the button
/// * `tooltip` or `description` or `desc` (optional, second positional parameter) - Tooltip text shown on hover
/// * `type` - Button type (optional). Can be:
///   - **Normal** (default) - Standard toggle button
///   - **Underlined** - Button with underlined text
/// * `select` or `selected` or `state` - Initial selected state (optional, defaults to false)
/// * `group` or `single_selection` - Whether the button is part of a single-selection group (optional, defaults to false)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic toggle button
/// let btn = togglebutton!("'Enable Feature', x=1, y=1, width=20");
///
/// // Toggle button with tooltip and initial state
/// let btn = togglebutton!(
///     "caption: 'Auto-save',
///     tooltip: 'Enable automatic saving of changes',
///     selected: true,
///     x=2, y=2, width=25"
/// );
///
/// // Underlined toggle button in a single-selection group
/// let btn = togglebutton!(
///     "'Option A',
///     type: Underlined,
///     group: true,
///     x=3, y=3, width=15"
/// );
/// ```
#[proc_macro]
pub fn togglebutton(input: TokenStream) -> TokenStream {
    crate::controls::togglebutton::create(input)
}

/// Creates a new property grid control. The format is `propertygrid!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// The following attributes are supported:
/// * `flags` - the flags of the property grid. The following values are supported:
///   - **ScrollBars** - shows the scroll bars when the property grid has the focus
///   - **SearchBar** - shows a search bar that filters the properties by name
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias), `height` or `h` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// The object whose properties are shown is set afterwards with `set_object`.
///
/// # Example
///
/// ```propertygrid!("d:f, flags: ScrollBars+SearchBar")```
#[proc_macro]
pub fn propertygrid(input: TokenStream) -> TokenStream {
    crate::controls::propertygrid::create(input)
}

/// Creates a new pathfinder control. The format is `pathfinder!("attributes")` where the attributes are pairs of key-value , separated by comma, in the format `key=value` or `key:value`.
/// If the `value` is a string, use single quotes to delimit the value.
/// The following attributes are supported:
/// * `path` - the path displayed in the pathfinder
/// * `flags` - the flags of the pathfinder. The following values are supported:
///   - **ReadOnly** - the pathfinder is read-only
///   - **CaseSensitive** - the pathfinder is case-sensitive
/// * position attributes: `x` and  `y`,
/// * size attributes: `width` or `w` (alias),
/// * margin attributes: `left` or `l`(alias), `right` or `r`(alias), `top` or `t`(alias), `bottom` or `b`(alias)   
/// * Alignment attributes:
///   - `align` or `a`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
///   - `dock` or `d`(alias) - one of **Left**, **Right**, **Top**, **Bottom**, **Center**, **TopLeft**, **TopRight**, **BottomLeft**, **BottomRight**
/// * State attributes: `enabled`, `visible`
///
/// # Example
///
/// ```pathfinder!("path='C:\\', x=10, y=10, width=20")```
///
/// Alternatively, the first parameter (if the key is not specified) is consider the path:
///
/// ```pathfinder!("'C:\\Windows\\', x:0, y=10, w:20")```
#[proc_macro]
pub fn pathfinder(input: TokenStream) -> TokenStream {
    crate::controls::pathfinder::create(input)
}

/// Creates a new tree view control for displaying hierarchical data.
/// The format is `treeview!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - The type of items to display in the tree
/// * `columns` - Column definitions for the tree view (optional). Format: `[{Name,Width,Align},...]`
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars
///   - **SearchBar** - Enables search functionality
///   - **ShowGroups** - Enables item grouping
///   - **SmallIcons** - Uses small icons
///   - **LargeIcons** - Uses large icons
///   - **CustomFilter** - Enables custom filtering
///   - **NoSelection** - Disables item selection
///   - **HideHeader** - Hides the column header
///   - **MergeBorders** - Merges the borders of the tree view with the borders of the window (use box junctions to draw the tree view)
///   - **Compact** - Draws a compact tree with `►` / `▼` / `●` fold signs and tighter indentation
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic tree view
/// let tv = treeview!("MyItemType, x=1, y=1, width=40, height=20");
///
/// // Tree view with columns and search
/// let tv = treeview!(
///     "type: MyItemType,
///     columns: [{Name,20,Left}, {Size,10,Right}, {Date,15,Left}],
///     flags: ScrollBars+SearchBar,
///     x=2, y=2, width=50, height=25"
/// );
///
/// // Tree view with icons and custom margins
/// let tv = treeview!(
///     "MyItemType,
///     flags: SmallIcons+ShowGroups,
///     lsm: 2,
///     tsm: 1,
///     x=3, y=3, width=60, height=30"
/// );
/// ```
#[proc_macro]
pub fn treeview(input: TokenStream) -> TokenStream {
    crate::controls::treeview::create(input)
}

/// Creates a new markdown viewer control for displaying formatted text content.
/// The format is `markdown!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `content` or `text` (required, first positional parameter) - The markdown content to display
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars when content exceeds the control size
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic markdown viewer
/// let md = markdown!("'# Hello World\nThis is a **markdown** example', x=1, y=1, width=40, height=10");
///
/// // Markdown with scrollbars and margins
/// let md = markdown!(
///     "content: '# Documentation\n\n## Features\n* Feature 1\n* Feature 2',
///     flags: ScrollBars,
///     lsm: 2,
///     tsm: 1,
///     x=2, y=2, width=50, height=15"
/// );
///
/// // Docked markdown viewer
/// let md = markdown!("'# Help\n\nPress F1 for more information', dock: right, width=30");
/// ```
#[proc_macro]
pub fn markdown(input: TokenStream) -> TokenStream {
    crate::controls::markdown::create(input)
}

/// Creates a new progress bar control for displaying progress of an operation.
/// The format is `progressbar!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `count` or `c` or `total` - Total number of steps/items to process (optional)
/// * `value` or `progress` or `v` - Current progress value (optional)
/// * `text` or `caption` - Text to display on the progress bar (optional)
/// * `paused` or `pause` - Whether the progress bar is paused (optional)
/// * `flags` - Control flags (optional). Can be:
///   - **HidePercentage** - Hides the percentage display
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic progress bar
/// let pb = progressbar!("x=1, y=1, width=40");
///
/// // Progress bar with total count and current value
/// let pb = progressbar!(
///     "count: 100,
///     value: 42,
///     text: 'Processing...',
///     x=2, y=2, width=50"
/// );
///
/// // Paused progress bar without percentage
/// let pb = progressbar!(
///     "count: 50,
///     value: 25,
///     paused: true,
///     flags: HidePercentage,
///     x=3, y=3, width=30"
/// );
/// ```
#[proc_macro]
pub fn progressbar(input: TokenStream) -> TokenStream {
    crate::controls::progressbar::create(input)
}

/// Creates a new text area control for multi-line text input and display.
/// The format is `textarea!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `text` (optional, first positional parameter) - Initial text content to display
/// * `flags` - Control flags (optional). Can be:
///   - **ShowLineNumber** - Displays line numbers on the left side
///   - **ReadOnly** - Makes the text area read-only
///   - **ScrollBars** - Shows scroll bars when content exceeds the control size
///   - **HighlightCursor** - Highlights the current cursor position
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic text area
/// let ta = textarea!("x=1, y=1, width=40, height=10");
///
/// // Text area with initial content and line numbers
/// let ta = textarea!(
///     "text: 'Hello\nWorld!',
///     flags: ShowLineNumber+ScrollBars,
///     x=2, y=2, width=50, height=15"
/// );
///
/// // Read-only text area with highlighted cursor
/// let ta = textarea!(
///     "'This is read-only text',
///     flags: ReadOnly+HighlightCursor,
///     dock: right,
///     width=30"
/// );
/// ```
#[proc_macro]
pub fn textarea(input: TokenStream) -> TokenStream {
    crate::controls::textarea::create(input)
}

/// Creates a layout from a string description using the LayoutBuilder pattern.
/// The format is `layout!("parameter:value, parameter:value, ...")` where parameters define how a control should be positioned and sized.
///
/// # Syntax
///
/// The macro accepts a string with comma-separated parameter-value pairs:
/// ```no_compile
/// layout!("parameter:value, parameter:value, ...")
/// ```
///
/// or
///
/// ```no_compile
/// layout!("parameter=value, parameter=value, ...")
/// ```
///
/// # Parameters
///
/// | Parameter | Alias | LayoutBuilder Method | Value Type              | Description                                                                              |
/// | --------- | ----- | -------------------- | ----------------------- | ---------------------------------------------------------------------------------------- |
/// | `x`       |       | `.x(...)`            | numerical or percentage | X coordinate                                                                             |
/// | `y`       |       | `.y(...)`            | numerical or percentage | Y coordinate                                                                             |
/// | `left`    | `l`   | `.left_anchor(...)`  | numerical or percentage | Left anchor (space between parent left margin and control)                              |
/// | `right`   | `r`   | `.right_anchor(...)` | numerical or percentage | Right anchor (space between parent right margin and control)                            |
/// | `top`     | `t`   | `.top_anchor(...)`   | numerical or percentage | Top anchor (space between parent top margin and control)                                |
/// | `bottom`  | `b`   | `.bottom_anchor(...)` | numerical or percentage | Bottom anchor (space between parent bottom margin and control)                          |
/// | `width`   | `w`   | `.width(...)`        | numerical or percentage | Width of the control                                                                     |
/// | `height`  | `h`   | `.height(...)`       | numerical or percentage | Height of the control                                                                    |
/// | `dock`    | `d`   | `.dock(...)`         | docking value           | How the control is docked to its parent                                                 |
/// | `align`   | `a`   | `.alignment(...)`    | alignment value         | How the control is aligned against the margins of its parent                            |
/// | `pivot`   | `p`   | `.pivot(...)`        | pivoting direction      | How the control is aligned against the point represented by (x,y) - the pivot          |
///
/// # Value Types
///
/// * **Numerical values**: Integer numbers between -30000 and 30000 (e.g., `x:100`)
/// * **Percentage values**: Floating point numbers followed by `%` between -300% and 300% (e.g., `width:50%`)
/// * All parameters are case-insensitive
///
/// # Dock Values
///
/// | Value    | Alias | Description                                                     | Required Parameter |
/// | -------- | ----- | --------------------------------------------------------------- | ------------------ |
/// | `left`   | `l`   | Docks control to the left edge of its parent                   | `width`            |
/// | `right`  | `r`   | Docks control to the right edge of its parent                  | `width`            |
/// | `top`    | `t`   | Docks control to the top edge of its parent                    | `height`           |
/// | `bottom` | `b`   | Docks control to the bottom edge of its parent                 | `height`           |
/// | `fill`   | `f`   | Control fills the entire space of its parent                   | none               |
///
/// # Align Values
///
/// | Value         | Aliases                               | Description                    |
/// | ------------- | ------------------------------------- | ------------------------------ |
/// | `topleft`     | `lefttop`, `tl`, `lt`, `top-left`     | Align to top-left corner       |
/// | `topcenter`   | `t`, `tc`, `ct`, `top-center`         | Align to top center            |
/// | `topright`    | `righttop`, `tr`, `rt`, `top-right`   | Align to top-right corner      |
/// | `centerright` | `r`, `cr`, `rc`, `center-right`       | Align to center-right          |
/// | `bottomright` | `rightbottom`, `br`, `rb`, `bottom-right` | Align to bottom-right corner   |
/// | `bottomcenter`| `b`, `bc`, `cb`, `bottom-center`      | Align to bottom center         |
/// | `bottomleft`  | `leftbottom`, `lb`, `bl`, `bottom-left` | Align to bottom-left corner    |
/// | `centerleft`  | `l`, `cl`, `lc`, `center-left`        | Align to center-left           |
/// | `center`      | `c`                                   | Align to center                |
///
/// # Pivot Values
///
/// Pivot values use the same names as align values but define how width and height extend from the (x,y) point:
///
/// | Value         | Aliases             | Top-Left Corner        | Bottom-Right Corner    |
/// | ------------- | ------------------- | ---------------------- | ---------------------- |
/// | `top-left`    | `lefttop`, `tl`, `lt` | (x,y)                  | (x+width,y+height)     |
/// | `top-center`  | `top`, `t`          | (x-width/2,y)          | (x+width/2,y+height)   |
/// | `top-right`   | `righttop`, `tr`, `rt` | (x-width,y)            | (x,y+height)           |
/// | `center-right`| `right`, `r`        | (x-width,y-height/2)   | (x,y+height/2)         |
/// | `bottom-right`| `rightbottom`, `br`, `rb` | (x-width,y-height)     | (x,y)                  |
/// | `bottom-center`| `bottom`, `b`       | (x-width/2,y-height)   | (x+width/2,y)          |
/// | `bottom-left` | `leftbottom`, `lb`, `bl` | (x,y-height)           | (x+width,y)            |
/// | `center-left` | `left`, `l`         | (x,y-height/2)         | (x+width,y+height/2)   |
/// | `center`      | `center`, `c`       | (x-width/2,y-height/2) | (x+width/2,y+height/2) |
///
/// # Examples
///
/// ```no_compile
/// use appcui::prelude::*;
///
/// // Dock to left with width of 10
/// let layout = layout!("dock:left, width:10");
/// let layout = layout!("d:l, w:10"); // Using aliases
///
/// // Position at coordinates with size
/// let layout = layout!("x:50, y:20, width:100, height:50");
///
/// // Center alignment with percentage width
/// let layout = layout!("align:center, width:50%, height:25%");
///
/// // Using anchors for responsive layout
/// let layout = layout!("left:10, right:10, top:5, bottom:5");
///
/// // Pivot-based positioning
/// let layout = layout!("x:100, y:50, width:80, height:40, pivot:center");
///
/// // Fill parent completely
/// let layout = layout!("dock:fill");
/// ```
///
/// The layout macro provides a more concise alternative to manually building layouts with LayoutBuilder methods.
#[proc_macro]
pub fn layout(input: TokenStream) -> TokenStream {
    crate::controls::layout::create(input)
}

/// Creates a new character picker control for selecting Unicode characters from various character sets.
/// The format is `charpicker!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `char` or `ch` (optional, first positional parameter) - Initial character to select
/// * `code` - Unicode code point to select as initial character (optional, must be positive)
/// * `sets` - List of character sets to display (optional). Available sets:
///   - **Animals** - Animal symbols and emojis
///   - **Arabic** - Arabic script characters
///   - **Arrows** - Arrow symbols and directional indicators
///   - **Ascii** - Basic ASCII characters
///   - **Blocks** - Block drawing characters
///   - **BoxDrawing** - Box drawing and line characters
///   - **Braille** - Braille pattern characters
///   - **Chinese** - Chinese characters and symbols
///   - **Currency** - Currency symbols ($, €, ¥, etc.)
///   - **Cyrillic** - Cyrillic script characters
///   - **Emoticons** - Emoticon and emoji characters
///   - **Games** - Gaming-related symbols
///   - **Greek** - Greek alphabet characters
///   - **Latin** - Latin alphabet and extended characters
///   - **Math** - Mathematical symbols and operators
///   - **Numbers** - Numeric characters and related symbols
///   - **Pictographs** - Pictographic symbols
///   - **Punctuation** - Punctuation marks and symbols
///   - **Shapes** - Geometric shapes and symbols
///   - **Subscripts** - Subscript characters
///   - **Superscripts** - Superscript characters
///   - **Transport** - Transportation symbols
///   - **Unicode** - General Unicode symbols
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic character picker with all sets
/// let cp = charpicker!("sets: [*], x=1, y=1, width=40, height=20");
///
/// // Character picker with specific sets
/// let cp = charpicker!(
///     "sets: [Arrows, Math, Shapes],
///     x=2, y=2, width=50, height=25"
/// );
///
/// // Character picker with initial character selection
/// let cp = charpicker!(
///     "'→',
///     sets: [Arrows, Punctuation],
///     x=3, y=3, width=30, height=15"
/// );
///
/// // Character picker with Unicode code point
/// let cp = charpicker!(
///     "code: 8594,
///     sets: [Arrows, Math],
///     dock: center,
///     width: 35,
///     height: 20"
/// );
///
/// // Specialized picker for mathematical symbols
/// let cp = charpicker!(
///     "sets: [Math, Greek, Superscripts, Subscripts],
///     char: '∑',
///     x=0, y=0, width=45, height=30"
/// );
///
/// // Emoji and symbol picker
/// let cp = charpicker!(
///     "sets: [Emoticons, Animals, Pictographs],
///     x=5, y=5, width=40, height=25"
/// );
/// ```
#[proc_macro]
pub fn charpicker(input: TokenStream) -> TokenStream {
    crate::controls::charpicker::create(input)
}

/// Creates a new graph view control for displaying and interacting with node-edge graphs.
/// The format is `graphview!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars when content exceeds the control size
///   - **SearchBar** - Enables search functionality for finding nodes and edges
/// * `background` or `back` - Background character and attributes (optional). Format: `{char,color,background_color}`
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin in characters (optional)
/// * `line-type`, `edge-line-type`, or `elt` - Edge line rendering style (optional). Can be:
///   - **Single** - Single line characters (default)
///   - **Double** - Double line characters
///   - **SingleThick** - Single thick line characters
///   - **Border** - Border-style line characters
///   - **Ascii** - ASCII line characters (-, |, +)
///   - **AsciiRound** - ASCII rounded line characters
///   - **SingleRound** - Single rounded line characters
///   - **Braille** - Braille dot characters for smooth lines
/// * `routing` or `edge-routing` - Edge routing algorithm (optional). Can be:
///   - **Direct** - Direct straight lines between nodes (default)
///   - **Orthogonal** - Orthogonal (right-angle) routing
/// * `arrange` or `arrange-nodes` - Node arrangement algorithm (optional). Can be:
///   - **None** - No automatic arrangement (default)
///   - **Grid** - Simple grid layout
///   - **GridPacked** - Packed grid layout with minimal spacing
///   - **Circular** - Circular arrangement
///   - **Hierarchical** - Hierarchical tree-like arrangement
///   - **HierarchicalPacked** - Packed hierarchical arrangement
///   - **ForceDirected** - Force-directed physics-based layout
/// * `arrow-heads` or `arrows` - Whether to display arrow heads on directed edges (optional, defaults to false)
/// * `highlight-incoming-edges` or `hie` - Whether to highlight incoming edges when a node is selected (optional, defaults to false)
/// * `highlight-outgoing-edges` or `hoe` - Whether to highlight outgoing edges when a node is selected (optional, defaults to false)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic graph view
/// let gv = graphview!("x=1, y=1, width=40, height=20");
///
/// // Graph view with scrollbars and search
/// let gv = graphview!(
///     "flags: ScrollBars+SearchBar,
///     x=2, y=2, width=50, height=25"
/// );
///
/// // Graph with custom styling and layout
/// let gv = graphview!(
///     "flags: ScrollBars,
///     line-type: Double,
///     routing: Orthogonal,
///     arrange: ForceDirected,
///     arrows: true,
///     highlight-incoming-edges: true,
///     highlight-outgoing-edges: true,
///     back: {' ', White, DarkBlue},
///     x=3, y=3, width=60, height=30"
/// );
///
/// // Minimalist graph with ASCII rendering
/// let gv = graphview!(
///     "elt: Ascii,
///     routing: Direct,
///     arrange: Grid,
///     lsm: 2,
///     tsm: 1,
///     dock: fill"
/// );
///
/// // Hierarchical graph with braille lines
/// let gv = graphview!(
///     "line-type: Braille,
///     arrange: Hierarchical,
///     arrows: true,
///     flags: ScrollBars,
///     x=0, y=0, width=80, height=40"
/// );
/// ```
#[proc_macro]
pub fn graphview(input: TokenStream) -> TokenStream {
    crate::controls::graphview::create(input)
}

/// Creates a new TimePicker control for selecting and editing time values.
/// The format is `timepicker!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `time` (optional, first positional parameter) - Initial time in HH:MM:SS format or any format supported by NaiveTime
/// * `flags` - Control flags (optional). Can be:
///   - **Seconds** - Shows seconds in the time picker (format becomes HH:MM:SS)
///   - **AMPM** - Shows AM/PM indicator and uses 12-hour format
///   - Flags can be combined using `|` (e.g., `Seconds|AMPM`)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rustfs
/// use appcui::prelude::*;
///
/// // Basic time picker
/// let tp = timepicker!("'12:34:56', x=1, y=1, width=10");
///
/// // With named parameter and seconds display
/// let tp = timepicker!("time: '14:30:45', flags: Seconds, dock: center, width: 10");
///
/// // With AM/PM format
/// let tp = timepicker!("'09:15', flags: AMPM, x=0, y=0, width=10");
///
/// // With both seconds and AM/PM
/// let tp = timepicker!("time: '21:45:30', flags: [Seconds,AMPM], align: center, width: 13");
/// ```
#[proc_macro]
pub fn timepicker(input: TokenStream) -> TokenStream {
    crate::controls::timepicker::create(input)
}

/// Creates a new [`BufferView`] control for displaying and editing a byte buffer.
/// The format is `bufferview!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// The control is created with a default-constructed backing buffer. Load data at runtime with
/// [`bufferview::BufferView::set_buffer`] or [`bufferview::BufferView::take_buffer`].
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - The [`bufferview::BufferAccess`] type
///   used as the backing store (for example `Vec<u8>` or a custom type)
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars
///   - **SearchBar** - Enables the search bar
///   - **HideHeader** - Hides the column header row
///   - **ShowAddress** - Shows the address column
///   - **ShowIntervalNames** - Shows the interval-name column
///   - **NoPanelDimming** - Disables dimming of inactive panels
///   - **ShowAsciiStrings** - Shows the ASCII strings panel
///   - **ShowUtf16AsciiStrings** - Shows the UTF-16 ASCII strings panel
///   - **DecodeUTF8Characters** - Decodes UTF-8 in the character panel
///   - **ReadOnly** - Disables in-place editing
/// * `offset-format` or `offset` or `address-format` - Address column format (optional). Can be:
///   - **Hex** (default)
///   - **Dec**
/// * `endian` - Multi-byte value endianness (optional). Can be:
///   - **Little**
///   - **Big**
/// * `format` or `data-format` or `representation` - Data panel format (optional). Shorthand values include:
///   - **Hex**, **Hex(Word)**, **Hex(DWord)**, **Hex(QWord)**
///   - **Oct**, **Bin**, **Char**
///   - **UInt**, **UInt(U16)**, **UInt(U32)**, **UInt(U64)**
///   - **Int**, **Int(I16)**, **Int(I32)**, **Int(I64)**
///   - **Float**, **Float(Scientific64)**, **Float(E4M3)**, **Float(E5M2)**
/// * `columns` or `columns-count` - Number of data columns (optional). Can be:
///   - **Auto**
///   - **Fixed(N)** or an integer from 1 to 255
/// * `codepage` or `cp` - Character panel code page (optional). Can be:
///   - **Default**, **ASCII**, **CP437**, **WINDOWS_1252**, or a custom name
/// * `address-width` or `aw` - Address column width in characters (optional, minimum 1)
/// * `address-name` or `address` - Address column title (optional)
/// * `interval-name-width` or `inw` - Interval-name column width in characters (optional, minimum 1)
/// * `interval-name-title` or `interval-title` - Interval-name column title (optional)
/// * `intervals` - Initial interval definitions (optional)
/// * `selection-start` and `selection-end` - Initial byte selection range (optional, both required together)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * `top-scroll-margin` or `tsm` - Top scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Basic hex view with a Vec<u8> backing store
/// let mut bv = bufferview!("Vec<u8>, x=1, y=1, width=60, height=20");
/// bv.set_buffer(vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]);
///
/// // Hex view with scroll bars, search, and display options
/// let mut bv = bufferview!(
///     "Vec<u8>,
///     flags: ScrollBars+ShowAddress+SearchBar,
///     columns: 8,
///     format: Hex,
///     offset: Hex,
///     x=2, y=2, width=60, height=25"
/// );
/// bv.set_buffer(test_buffer_data());
///
/// // Custom BufferAccess type with intervals and initial selection
/// let mut bv = bufferview!(
///     "type: MyBuffer,
///     flags: ShowAddress+ShowIntervalNames,
///     format: Hex(Word),
///     endian: Little,
///     intervals: &[Interval::new(0, 16, CharAttribute::default(), 'header')],
///     selection-start: 4,
///     selection-end: 12,
///     dock: center, width=70, height=30"
/// );
/// ```
///
/// The type `T` must implement [`bufferview::BufferAccess`] and [`Default`].
#[proc_macro]
pub fn bufferview(input: TokenStream) -> TokenStream {
    crate::controls::bufferview::create(input)
}

/// Creates a new vertical bar chart for a numeric series.
/// The format is `vbarchart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the series (for example `i32` or `f64`)
/// * `values` or `data` - Initial bars (optional). Each entry is a number, or a bar description:
///   - `{value, width: 2, space: 1, attr: red, label: 'Jan', dm: Fill}`
///   - `value` / `val` / `v` - Bar value (required; also the first positional value)
///   - `width` / `w` / `thickness` - Thickness in cells
///   - `space` / `spacing` / `s` - Gap in cells before the bar
///   - `attr` / `attribute` / `charattr` - Character attribute, using the same syntax as [`charattr!`]
///   - `label` / `text` / `caption` - Label used by `xlabels: BarLabels` and by the hover tooltip
///   - `draw-mode` / `drawmode` / `dm` / `mode` - Draw mode for this bar (same values as `draw-mode` below)
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows a horizontal scroll bar when the bars are wider than the control
///   - **DimBarsOnSelection** - Draws unselected bars with the inactive chart color
///   - **ShowZeroLineOnYAxis** - Draws a solid line at value zero while the Y-axis grid is visible
///   - Combine flags with `+`, `|`, `,`, or as a list: `flags: ScrollBars+ShowZeroLineOnYAxis`
/// * `scale`, `barscale`, or `bar-scale` - How values map onto the plot height (optional). Can be:
///   - **FromZero** or **zero** - Bars grow from zero (default)
///   - **FitData** or **fit** - Stretches the smallest and largest values across the plot
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzerominrange(min, max)** - From zero, covering at least `min` and `max`
/// * `default-bar-width`, `dbw`, `barwidth`, `bar-width`, or `bw` - Default bar thickness, from 1 to 100 (optional)
/// * `default-bar-spacing`, `dbs`, `bar-spacing`, `spacing`, `space`, or `s` - Default gap before a bar, from 1 to 100 (optional)
/// * `default-bar-draw-mode`, `dbdm`, `bar-draw-mode`, `draw-mode`, or `dm` - Default draw mode (optional). Can be:
///   - **Fill** or **Fill(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `Checkerboard`, `Grid`, `GridDouble`, `CrossHatch`, `Dashed`, `DiagonalUp`, `DiagonalDown`, `Notched`, or a character such as `'#'`
///   - **Line** or **Line(kind)** - `Single` (default), `Double`, `SingleThick` (also `Thick`), `Border`, `Ascii`, `AsciiRound`, `SingleRound` (also `Round`), `Braille`
///   - **Rectangle** or **Rect**, with the same line kinds as **Line**
///   - **FilledRectangle** or **FilledRect**, with the same line kinds as **Line**
///   - **Point(kind)** - `Bullet`, `Diamond`, `Square`, or a character
///   - **LargePoint(kind)** - `RoundSquare` (default), `Square`, `DoubleLineSquare`, `ThickSquare`, `Circle`, `Diamond`, or a character
///   - **FramedPoint(kind)** - a 5x3 marker: `RoundSquare` (default), `Square`, `DoubleLineSquare`, `ThickSquare` (empty frames), `RoundSquareBullet`, `SquareBullet`, `DoubleLineSquareBullet`, `ThickSquareBullet` (frames with a bullet), `BrailleCircle`, `BrailleCircleBullet`, `BrailleFilledCircle`, `Filled`, or a character (fills the whole marker)
///   - **Cap** or **Cap(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `SingleLine`, `DoubleLine`, `SingleThickLine` (also `Thick`), or a character
/// * `default-bar-draw-mode-attr`, `bar-attr`, `barattr`, `bar-color`, or `barcolor` - Default bar color (optional), using the same syntax as [`charattr!`] (for example `red` or `{fore: yellow, back: blue}`)
/// * `numeric-format` or `nf` - Format for Y-axis labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `xlabels`, `x-labels`, `xl`, `xaxis`, or `x-axis` - Labels under the bars (optional). Can be:
///   - **None** - No X axis
///   - **Index(start)** - Labels bar `i` with `start + i`
///   - **BarLabels** - Uses each bar's own label
///   - A list of spans: `[{0, 3, 'Q1'}, {3, 3, 'Q2'}]`. The first value is the starting bar index and the second is how many bars the label covers. Named keys are `start`, `end` or `count` (both are the bar count), and `label`, `text`, or `caption`. A span that overlaps an earlier one is dropped
/// * `yaxis-width`, `y-axis-width`, or `yw` - Characters reserved for Y-axis labels, from 0 to 32 (optional). A value of 0 is treated as 1
/// * `yaxis-step`, `y-axis-step`, `ystep`, or `step` - Rows between horizontal grid lines, from 1 to 255 (optional)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Series of integers that fills its parent
/// let chart = vbarchart!("i32, d:f, values: [1, 2, 3, 4, 5]");
///
/// // Scale, appearance, and indexed X-axis labels
/// let chart = vbarchart!(
///     "type: i32,
///     flags: ScrollBars+ShowZeroLineOnYAxis,
///     scale: Fixed(0, 100),
///     dbw: 3,
///     space: 2,
///     dm: Fill(Shade50),
///     barcolor: yellow,
///     xlabels: Index(1),
///     yw: 8,
///     step: 2,
///     x:1, y:1, width: 50, height: 15,
///     values: [10, 40, 70]"
/// );
///
/// // Per-bar labels and custom spans
/// let chart = vbarchart!(
///     "type: f64,
///     nf: {dec, decimals: 1},
///     xlabels: [{0, 3, 'Q1'}, {3, 3, 'Q2'}],
///     dock: fill,
///     values: [{1.5, label: Jan, w: 2, attr: green}, {4.0, label: Feb}]"
/// );
/// ```
#[proc_macro]
pub fn vbarchart(input: TokenStream) -> TokenStream {
    crate::controls::vbarchart::create(input)
}

/// Creates a vertical stacked bar chart.
/// The format is `vstackedbarchart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// Each stack is a column. Positive segments grow upward from zero and negative segments grow downward.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the segments (for example `i32` or `f64`)
/// * `stacks`, `values`, or `data` - Initial stacks (optional). Each entry is a list of segment values, or a stack description:
///   - `[1, 2, {3, label: 'tax'}]`
///   - `{label: 'Q1', width: 3, space: 1, bars: [1, 2]}` (the first positional value is the label)
///   - `bars` / `values` / `data` - Segments of that stack
///   - `width` / `w` / `thickness` - Column thickness in cells (0 to 255)
///   - `space` / `spacing` / `s` - Gap in cells before the column (0 to 255)
///   - A segment is a number, or `{value, label: 'tax', attr: red, dm: Fill(Shade50)}`
///   - `value` / `val` / `v` - Segment value (required; also the first positional value)
///   - `label` / `text` / `caption` - Segment or stack label
///   - `attr` / `attribute` / `charattr` - Character attribute, using the same syntax as [`charattr!`]
///   - `draw-mode` / `drawmode` / `dm` / `mode` - Draw mode for this segment (same values as `draw-mode` below)
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows a horizontal scroll bar when the stacks are wider than the control
///   - **DimBarsOnSelection** - Draws unselected stacks with the inactive chart color
///   - **ShowZeroLineOnYAxis** - Draws a solid line at value zero while the Y-axis grid is visible
///   - Combine flags with `+`
/// * `scale`, `stacks-scale`, `stacksscale`, or `ss` - How totals map onto the plot height (optional). Can be:
///   - **FromZero** or **zero** - Stacks grow from zero (default)
///   - **FitData** or **fit** - Stretches the smallest and largest totals across the plot
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzerominrange(min, max)** - From zero, covering at least `min` and `max`
///   - **Percentage** or **percent** - Each stack's absolute values sum to 100%
/// * `default-bar-width`, `dbw`, `barwidth`, `bar-width`, or `bw` - Default column thickness, from 1 to 100 (optional)
/// * `default-bar-spacing`, `dbs`, `bar-spacing`, `spacing`, `space`, or `s` - Default gap before a column, from 0 to 100 (optional)
/// * `default-bar-draw-mode`, `dbdm`, `bar-draw-mode`, `draw-mode`, or `dm` - Default draw mode (optional). Can be:
///   - **Fill** or **Fill(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `Checkerboard`, `Grid`, `GridDouble`, `CrossHatch`, `Dashed`, `DiagonalUp`, `DiagonalDown`, `Notched`, or a character such as `'#'`
///   - **Rectangle** or **Rect**, or **FilledRectangle** / **FilledRect** - line kind `Single` (default), `Double`, `SingleThick` (also `Thick`), `Border`, `Ascii`, `AsciiRound`, `SingleRound` (also `Round`), or `Braille`
/// * `default-bar-attr`, `bar-attr`, `barattr`, `bar-color`, or `barcolor` - Default segment color (optional), using the same syntax as [`charattr!`]
/// * `numeric-format` or `nf` - Format for axis labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `percentage-format` or `pf` - Format used while the scale is **Percentage**, and for the share shown in a tooltip (optional)
/// * `xlabels`, `x-labels`, `xl`, `xaxis`, or `x-axis` - Labels under the columns (optional). Can be:
///   - **None** - No category axis
///   - **Index(start)** - Labels stack `i` with `start + i`
///   - **StackLabels**, **stack-labels**, or **labels** - Uses each stack's own label
///   - A list of spans: `[{0, 3, 'Q1'}, {3, 3, 'Q2'}]`. The first value is the starting stack index and the second is how many stacks the label covers. Named keys are `start`, `end` or `count`, and `label`, `text`, or `caption`
/// * `yaxis-width`, `y-axis-width`, or `yw` - Characters reserved for Y-axis labels, from 1 to 32 (optional)
/// * `yaxis-step`, `y-axis-step`, `ystep`, or `step` - Rows between grid lines, from 1 to 255 (optional)
/// * `yaxis-visible`, `y-axis-visible`, or `yaxis` - Shows or hides the Y axis (optional boolean)
/// * `yaxis-grid`, `y-axis-grid`, or `grid` - Shows or hides the horizontal grid (optional boolean)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, and the corner variants
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Fill
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let chart = vstackedbarchart!("i32, d:f, stacks: [[1, 2], [3, 4, 5]]");
///
/// let chart = vstackedbarchart!(
///     "type: i32,
///     flags: ScrollBars+ShowZeroLineOnYAxis,
///     scale: Fixed(0, 100),
///     dbw: 3,
///     dm: Fill(Shade50),
///     xlabels: Index(1),
///     yw: 8,
///     step: 2,
///     x:1, y:1, width: 50, height: 15,
///     stacks: [{label: Q1, bars: [10, 40]}, [70, 20]]"
/// );
/// ```
#[proc_macro]
pub fn vstackedbarchart(input: TokenStream) -> TokenStream {
    crate::controls::vstackedbarchart::create(input)
}

/// Creates a horizontal stacked bar chart.
/// The format is `hstackedbarchart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// Each stack is a row. Positive segments grow to the right of zero and negative segments grow to the left.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the segments (for example `i32` or `f64`)
/// * `stacks`, `values`, or `data` - Initial stacks (optional). Each entry is a list of segment values, or a stack description:
///   - `[1, 2, {3, label: 'tax'}]`
///   - `{label: 'Q1', height: 3, space: 1, bars: [1, 2]}` (the first positional value is the label)
///   - `bars` / `values` / `data` - Segments of that stack
///   - `height` / `h` / `thickness` - Row thickness in cells (0 to 255)
///   - `space` / `spacing` / `s` - Gap in cells before the row (0 to 255)
///   - A segment is a number, or `{value, label: 'tax', attr: red, dm: Rectangle}`
///   - `value` / `val` / `v` - Segment value (required; also the first positional value)
///   - `label` / `text` / `caption` - Segment or stack label
///   - `attr` / `attribute` / `charattr` - Character attribute, using the same syntax as [`charattr!`]
///   - `draw-mode` / `drawmode` / `dm` / `mode` - Draw mode for this segment (same values as `draw-mode` below)
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows a vertical scroll bar when the stacks are taller than the control
///   - **DimBarsOnSelection** - Draws unselected stacks with the inactive chart color
///   - **ShowZeroLineOnXAxis** - Draws a solid line at value zero while the X-axis grid is visible
///   - Combine flags with `+`
/// * `scale`, `stacks-scale`, `stacksscale`, or `ss` - How totals map onto the plot width (optional). Can be:
///   - **FromZero** or **zero** - Stacks grow from zero (default)
///   - **FitData** or **fit** - Stretches the smallest and largest totals across the plot
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzerominrange(min, max)** - From zero, covering at least `min` and `max`
///   - **Percentage** or **percent** - Each stack's absolute values sum to 100%
/// * `default-bar-height`, `dbh`, `barheight`, `bar-height`, or `bh` - Default row thickness, from 1 to 100 (optional)
/// * `default-bar-spacing`, `dbs`, `bar-spacing`, `spacing`, `space`, or `s` - Default gap before a row, from 0 to 100 (optional)
/// * `default-bar-draw-mode`, `dbdm`, `bar-draw-mode`, `draw-mode`, or `dm` - Default draw mode (optional). Can be:
///   - **Fill** or **Fill(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `Checkerboard`, `Grid`, `GridDouble`, `CrossHatch`, `Dashed`, `DiagonalUp`, `DiagonalDown`, `Notched`, or a character such as `'#'`
///   - **Rectangle** or **Rect**, or **FilledRectangle** / **FilledRect** - line kind `Single` (default), `Double`, `SingleThick` (also `Thick`), `Border`, `Ascii`, `AsciiRound`, `SingleRound` (also `Round`), or `Braille`
/// * `default-bar-attr`, `bar-attr`, `barattr`, `bar-color`, or `barcolor` - Default segment color (optional), using the same syntax as [`charattr!`]
/// * `numeric-format` or `nf` - Format for axis labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `percentage-format` or `pf` - Format used while the scale is **Percentage**, and for the share shown in a tooltip (optional)
/// * `ylabels`, `y-labels`, `yl`, `yaxis`, or `y-axis` - Labels beside the rows (optional). Can be:
///   - **None** - No category axis
///   - **Index(start)** - Labels stack `i` with `start + i`
///   - **StackLabels**, **stack-labels**, or **labels** - Uses each stack's own label
///   - A list of spans: `[{0, 3, 'Q1'}, {3, 3, 'Q2'}]`. The first value is the starting stack index and the second is how many stacks the label covers. Named keys are `start`, `end` or `count`, and `label`, `text`, or `caption`
/// * `yaxis-width`, `y-axis-width`, or `yw` - Characters reserved for Y-axis labels, from 1 to 32 (optional)
/// * `xaxis-step`, `x-axis-step`, `xstep`, or `step` - Columns between grid lines, from 1 to 255 (optional)
/// * `xaxis-visible`, `x-axis-visible`, or `xaxis` - Shows or hides the X axis (optional boolean)
/// * `xaxis-grid`, `x-axis-grid`, or `grid` - Shows or hides the vertical grid (optional boolean)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, and the corner variants
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Fill
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let chart = hstackedbarchart!("i32, d:f, stacks: [[1, 2], [3, 4, 5]]");
///
/// let chart = hstackedbarchart!(
///     "type: i32,
///     flags: ScrollBars+ShowZeroLineOnXAxis,
///     scale: percentage,
///     dbh: 2,
///     dm: Fill(Shade50),
///     ylabels: Index(1),
///     yw: 8,
///     step: 4,
///     x:1, y:1, width: 50, height: 15,
///     stacks: [{label: Q1, height: 3, bars: [10, {4, label: returns}]}, [70, 20]]"
/// );
/// ```
#[proc_macro]
pub fn hstackedbarchart(input: TokenStream) -> TokenStream {
    crate::controls::hstackedbarchart::create(input)
}

/// Creates a new horizontal bar chart for a numeric series.
/// The format is `hbarchart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// Bars grow horizontally: the X axis holds the values and the Y axis holds the bar labels.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the series (for example `i32` or `f64`)
/// * `values` or `data` - Initial bars (optional). Each entry is a number, or a bar description:
///   - `{value, width: 2, space: 1, attr: red, label: 'Jan', dm: Fill}`
///   - `value` / `val` / `v` - Bar value (required; also the first positional value)
///   - `width` / `w` / `thickness` - Thickness in cells
///   - `space` / `spacing` / `s` - Gap in cells before the bar
///   - `attr` / `attribute` / `charattr` - Character attribute, using the same syntax as [`charattr!`]
///   - `label` / `text` / `caption` - Label used by `ylabels: BarLabels` and by the hover tooltip
///   - `draw-mode` / `drawmode` / `dm` / `mode` - Draw mode for this bar (same values as `draw-mode` below)
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows a scroll bar when the bars do not fit in the control
///   - **DimBarsOnSelection** - Draws unselected bars with the inactive chart color
///   - **ShowZeroLineOnXAxis** - Draws a solid line at value zero while the X-axis grid is visible
///   - Combine flags with `+`, `|`, `,`, or as a list: `flags: ScrollBars+ShowZeroLineOnXAxis`
/// * `scale`, `barscale`, or `bar-scale` - How values map onto the bar length (optional). Can be:
///   - **FromZero** or **zero** - Bars grow from zero (default)
///   - **FitData** or **fit** - Stretches the smallest and largest values across the plot
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzerominrange(min, max)** - From zero, covering at least `min` and `max`
/// * `default-bar-height`, `dbh`, `barheight`, `bar-height`, or `bh` - Default bar height, from 1 to 100 (optional)
/// * `default-bar-spacing`, `dbs`, `bar-spacing`, `spacing`, `space`, or `s` - Default gap before a bar, from 1 to 100 (optional)
/// * `default-bar-draw-mode`, `dbdm`, `bar-draw-mode`, `draw-mode`, or `dm` - Default draw mode (optional). Can be:
///   - **Fill** or **Fill(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `Checkerboard`, `Grid`, `GridDouble`, `CrossHatch`, `Dashed`, `DiagonalUp`, `DiagonalDown`, `Notched`, or a character such as `'#'`
///   - **Line** or **Line(kind)** - `Single` (default), `Double`, `SingleThick` (also `Thick`), `Border`, `Ascii`, `AsciiRound`, `SingleRound` (also `Round`), `Braille`
///   - **Rectangle** or **Rect**, with the same line kinds as **Line**
///   - **FilledRectangle** or **FilledRect**, with the same line kinds as **Line**
///   - **Point(kind)** - `Bullet`, `Diamond`, `Square`, or a character
///   - **LargePoint(kind)** - `RoundSquare` (default), `Square`, `DoubleLineSquare`, `ThickSquare`, `Circle`, `Diamond`, or a character
///   - **FramedPoint(kind)** - a 5x3 marker: `RoundSquare` (default), `Square`, `DoubleLineSquare`, `ThickSquare` (empty frames), `RoundSquareBullet`, `SquareBullet`, `DoubleLineSquareBullet`, `ThickSquareBullet` (frames with a bullet), `BrailleCircle`, `BrailleCircleBullet`, `BrailleFilledCircle`, `Filled`, or a character (fills the whole marker)
///   - **Cap** or **Cap(kind)** - `Solid` (default), `Shade75`, `Shade50`, `Shade25`, `Braille`, `SingleLine`, `DoubleLine`, `SingleThickLine` (also `Thick`), or a character
/// * `default-bar-draw-mode-attr`, `bar-attr`, `barattr`, `bar-color`, or `barcolor` - Default bar color (optional), using the same syntax as [`charattr!`] (for example `red` or `{fore: yellow, back: blue}`)
/// * `numeric-format` or `nf` - Format for axis labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `ylabels`, `y-labels`, `yl`, `yaxis`, or `y-axis` - Category labels beside the bars (optional). Can be:
///   - **None** - No category axis
///   - **Index(start)** - Labels bar `i` with `start + i`
///   - **BarLabels** - Uses each bar's own label
///   - A list of spans: `[{0, 3, 'Q1'}, {3, 3, 'Q2'}]`. The first value is the starting bar index and the second is how many bars the label covers. Named keys are `start`, `end` or `count` (both are the bar count), and `label`, `text`, or `caption`. A span that overlaps an earlier one is dropped
/// * `xaxis-width`, `x-axis-width`, or `xw` - Characters reserved for X-axis labels, from 0 to 32 (optional). A value of 0 is treated as 1
/// * `xaxis-step`, `x-axis-step`, `xstep`, or `step` - Cells between grid lines, from 1 to 255 (optional)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let chart = hbarchart!("i32, d:f, values: [1, 2, 3, 4, 5]");
///
/// let chart = hbarchart!(
///     "type: i32,
///     flags: ScrollBars+ShowZeroLineOnXAxis,
///     scale: Fixed(0, 100),
///     dbh: 3,
///     space: 2,
///     dm: Fill(Shade50),
///     barcolor: yellow,
///     ylabels: Index(1),
///     xw: 8,
///     step: 2,
///     x:1, y:1, width: 50, height: 15,
///     values: [10, 40, 70]"
/// );
/// ```
#[proc_macro]
pub fn hbarchart(input: TokenStream) -> TokenStream {
    crate::controls::hbarchart::create(input)
}

/// Creates a new line chart that plots one or more numeric series over a shared X axis.
/// The format is `linechart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the values (for example `i32` or `f64`)
/// * `series` - Initial series (optional). A list where every series is described between brackets:
///   - `{CPU, values: [10, 20, 15], line: Braille, attr: red}`
///   - `label` / `name` / `caption` / `text` - Name of the series (also the first positional value)
///   - `values` / `data` / `points` - Points of the series. Each entry is a number, or a point description
///     with the same keys as a [`vbarchart!`] bar, for example `{15, label: peak, dm: FramedPoint}`.
///     The label of a point is a note shown in its tooltip; the draw mode `Point(kind)` or `FramedPoint(kind)` sets its marker
///   - `line` / `line-mode` / `linemode` / `lm` - How the points of this series are connected (same values as `line` below)
///   - `attr` / `attribute` / `charattr` / `color` - Color of the series, using the same syntax as [`charattr!`]
/// * `labels`, `categories`, or `xaxis-labels` - Names of the X positions (optional), for example `labels: [Jan, Feb, Mar]`.
///   Label `i` names the points at index `i` of every series. If `xlabels` is not given, the labels are also drawn under the X axis
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows a horizontal scroll bar when the points do not fit in the control
///   - **ShowZeroLineOnYAxis** - Draws a solid line at value zero while the Y-axis grid is visible
///   - **DimPointsOnSelection** - Draws everything except the selected point with the inactive chart color
///   - **GroupHover** - Hovering highlights every point at the same X position, instead of a single point
///   - Combine flags with `+`, `|`, `,`, or as a list: `flags: ScrollBars+GroupHover`
/// * `scale` or `barscale` - How values map onto the plot height (optional). Can be:
///   - **FromZero** or **zero** - The plot starts at zero (default)
///   - **FitData** or **fit** - Stretches the smallest and largest values across the plot
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzerominrange(min, max)** - From zero, covering at least `min` and `max`
/// * `line`, `default-line`, `line-mode`, or `lm` - Default way of connecting points (optional). Can be:
///   - **None** - Points only
///   - **Braille** - A thin braille line
///   - **Line** or **Line(kind)** - A direct line: `Single` (default), `Double`, `SingleThick` (also `Thick`), `Border`, `Ascii`, `AsciiRound`, `SingleRound` (also `Round`), `Braille`
///   - **Orthogonal**, **Orthogonal(kind)**, or **Orthogonal(kind, direction)** - Horizontal and vertical segments, with the same line kinds as **Line**.
///     The direction is `Auto` (default), `HorizontalFirst`, `VerticalFirst`, `HorizontalUntilMiddle`, or `VerticalUntilMiddle`
/// * `marker`, `default-marker`, or `dmk` - Default point marker (optional). Can be:
///   - **None** - No marker
///   - **Small(kind)** or **Point(kind)** - A one-cell marker: `Bullet` (default), `Diamond`, `Square`, or a character
///   - **Framed(kind)** or **FramedPoint(kind)** - A 5x3 marker: `RoundSquare` (default), `Square`, `DoubleLineSquare`, `ThickSquare`,
///     `RoundSquareBullet`, `SquareBullet`, `DoubleLineSquareBullet`, `ThickSquareBullet`, `BrailleCircle`, `BrailleCircleBullet`,
///     `BrailleFilledCircle`, `Filled`, or a character (fills the whole marker)
/// * `spacing`, `default-spacing`, `space`, or `s` - Empty cells between two consecutive points, from 0 to 100 (optional)
/// * `numeric-format` or `nf` - Format for Y-axis labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `xlabels`, `x-labels`, `xl`, `xaxis`, or `x-axis` - What is drawn under the X axis (optional). Can be:
///   - **None** - No X axis
///   - **Index(start)** - Labels position `i` with `start + i`
///   - **Labels** - Uses the names set with `labels`
///   - A list of spans: `[{0, 3, 'Q1'}, {3, 3, 'Q2'}]`. The first value is the starting position and the second is how many positions the label covers.
///     Named keys are `start`, `end` or `count` (both are the count), and `label`, `text`, or `caption`
/// * `yaxis`, `y-axis`, or `yaxis-visible` - Shows or hides the Y axis (optional, `true` or `false`)
/// * `grid`, `ygrid`, or `yaxis-grid` - Shows or hides the horizontal grid lines (optional, `true` or `false`)
/// * `yaxis-width`, `y-axis-width`, or `yw` - Characters reserved for Y-axis labels, from 0 to 32 (optional)
/// * `yaxis-step`, `y-axis-step`, `ystep`, or `step` - Rows between horizontal grid lines, from 1 to 255 (optional)
/// * `left-scroll-margin` or `lsm` - Left scroll margin in characters (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // One series that fills its parent
/// let chart = linechart!("i32, d:f, series: [{CPU, values: [10, 40, 25, 60]}]");
///
/// // Two series with named X positions, braille lines and framed markers
/// let chart = linechart!(
///     "type: i32,
///     flags: ScrollBars+GroupHover,
///     scale: Fixed(0, 100),
///     line: Braille,
///     marker: Framed(RoundSquareBullet),
///     spacing: 3,
///     labels: [Jan, Feb, Mar, Apr],
///     dock: fill,
///     series: [
///         {CPU, values: [35, 42, {80, label: peak}, 38], attr: green},
///         {RAM, values: [20, 25, 30, 28], line: Orthogonal(Double, Auto), attr: yellow}
///     ]"
/// );
/// ```
#[proc_macro]
pub fn linechart(input: TokenStream) -> TokenStream {
    crate::controls::linechart::create(input)
}

/// Creates a new sparkline: a compact chart that shows the most recent values of a numeric series.
/// The format is `sparkline!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the values (for example `i32` or `f64`)
/// * `values` or `data` - Initial values (optional), written as literals of `type`: `[10, 20, 15]` for `i32`, `[1.0, 2.5]` for `f64`
/// * `style` - Characters used for the bars (optional, `Block` by default):
///   - **Block** - 8 block characters, from a thin bar to a full cell (`▁▂▃▄▅▆▇█`)
///   - **Braille** - 4 Braille characters, filled from the bottom of the cell (`⣀⣤⣶⣿`)
///   - **HeatMap** or **heat-map** - 4 shades, from light to solid (`░▒▓█`)
/// * `scale` - How values map onto the levels of a column (optional). Can be:
///   - **FitData** or **fit** - Stretches the smallest and largest visible values over those levels (default)
///   - **FromZero** or **zero** - The range also includes zero
///   - **Fixed(min, max)** or **fix(min, max)** - Fixed range
///   - **FromZeroMinRange(min, max)**, **zero-min-range(min, max)**, or **fromzero-min-range(min, max)** - From zero, covering at least `min` and `max`
/// * `capacity` - Maximum number of stored values, at least 1 (optional, defaults to 1024). The oldest values are dropped first
/// * `numeric-format` or `nf` - Format of the value text (optional), using the same syntax as [`numericformat!`]
/// * `value-width` or `vw` - Minimum number of cells reserved for the value text, from 0 to 255 (optional, defaults to 6)
/// * `attr` or `color` - Color of the bars (optional), using the same syntax as [`charattr!`]
/// * `flags` - Control flags (optional). Can be:
///   - **ShowValue** - Draws the displayed value to the right of the bars
/// * `displayed-value` or `displayedvalue` - Which number `ShowValue` writes (optional, `Last` by default):
///   - **Last** - The newest value
///   - **VisibleAverage** or **visible-average** - Mean of the finite values drawn as bars
///   - **Average** - Mean of every finite stored value
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions. The height is always one row; a larger `h` is clamped
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let a = sparkline!("i32,x:1,y:1,w:20");
/// let b = sparkline!("type:f32,values:[1.5,2.0,1.0],flags:ShowValue,x:1,y:2,w:20");
/// let c = sparkline!("u32,scale:Fixed(0,100),nf:{dec,suffix:'%'},flags:ShowValue,x:1,y:3,w:20");
/// ```
#[proc_macro]
pub fn sparkline(input: TokenStream) -> TokenStream {
    crate::controls::sparkline::create(input)
}

/// Creates a new pie chart.
/// The format is `piechart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `values`, `data`, or `slices` - Initial slices (optional). Each entry is a positive integer (`u64`), or a slice description:
///   - `{value, label, attr: red}` (for example `{30, 'Rust', attr: green}`)
///   - `value` / `val` / `v` - Slice value (required; also the first positional value)
///   - `label` / `text` / `caption` - Slice label (also the second positional value)
///   - `attr` / `attribute` / `charattr` / `color` - Character attribute, using the same syntax as [`charattr!`]. Without it, the slice uses the theme's chart colors
/// * `flags` - Control flags (optional). Can be:
///   - **DimSlicesOnSelection** - Draws every slice except the selected one with the inactive chart color
/// * `shape` - The shape of the chart (optional). Can be **Circle** (default), **Square**, **RoundSquare** (or **round-square**),
///   **Rectangle** (or **rect**), **RoundRectangle** (or **round-rectangle**, **roundrect**, **round-rect**), **Ellipse**,
///   **Triangle**, or **RoundTriangle** (or **round-triangle**)
/// * `renderer`, `render`, `draw-mode`, or `dm` - How the slices are drawn (optional). Can be **HalfBlocks** (default, also **half-blocks**),
///   **Braille**, **Solid**, **Shade75**, **Shade50**, **Shade25**, **Grid**, **GridDouble** (or **grid-double**), **CrossHatch** (or **cross-hatch**),
///   **DiagonalUp** (or **diagonal-up**), **DiagonalDown** (or **diagonal-down**), **Custom(char)** (for example `Custom('#')` or `Custom(code: 0x2588)`),
///   or a single character such as `'#'`
/// * `hollow`, `hole`, or `hollow-thickness` - The hole in the middle of the chart (optional). Can be:
///   - **None** - No hole (default)
///   - **Percentage(n)** or **n%** - The hole is `n` percent (0 to 100) of the shape's size
///   - **Absolute(n)** - The hole is `n` characters wide (0 to 100)
/// * `labels`, `label-layout`, or `ll` - Where the labels are drawn (optional). Can be **None** (default), **Inside**, or **Outside**
/// * `content`, `label-content`, or `lc` - What the labels show (optional). Can be **Label** (default), **Value**, **Percentage** (or **percent**),
///   **LabelAndValue** (or **label-and-value**, **label+value**), or **LabelAndPercentage** (or **label-and-percentage**, **label+percentage**)
/// * `numeric-format` or `nf` - Format for the values in labels and tooltips (optional), using the same syntax as [`numericformat!`]
/// * `start-angle` or `angle` - Where the first slice starts, in degrees from 0 to 360, measured clockwise from 12 o'clock (optional)
/// * `direction` or `dir` - The direction of the slices (optional). Can be **Clockwise** (default, also **cw**) or
///   **CounterClockwise** (also **counter-clockwise**, **ccw**)
/// * `selected`, `select`, or `selected-slice` - The index of the slice that is selected (optional)
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Three slices with automatic colors that fill the parent
/// let chart = piechart!("d:f, values: [10, 20, 30]");
///
/// // A donut with labels and percentages outside the chart
/// let chart = piechart!(
///     "d:f,
///     shape: Ellipse,
///     hollow: 50%,
///     labels: Outside,
///     content: LabelAndPercentage,
///     values: [{50, 'Rust', attr: red}, {30, 'C++'}, {20, label: 'Go', color: green}]"
/// );
///
/// // Rotated, counter-clockwise, custom character, with the second slice selected
/// let chart = piechart!(
///     "x:1, y:1, w:40, h:15,
///     shape: RoundSquare,
///     renderer: Custom('#'),
///     angle: 90,
///     dir: ccw,
///     flags: DimSlicesOnSelection,
///     nf: {dec, group: 3},
///     selected: 1,
///     values: [1500, 2500, 1000]"
/// );
/// ```
#[proc_macro]
pub fn piechart(input: TokenStream) -> TokenStream {
    crate::controls::piechart::create(input)
}

/// Creates a new chart legend.
/// The format is `chartlegend!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `entries` or `items` - List of entries (optional). Each item is a label or a dictionary
///   (e.g. `{CPU, marker: '▓▓', color: red, description: 'Processor usage'}`):
///   - `label`, `text` or `caption` - The label (required, first positional parameter)
///   - `marker` or `symbol` - Text drawn before the label (optional, `■` by default)
///   - `attr`, `attribute`, `charattr` or `color` - Color of the marker (optional), using the same syntax as [`charattr!`]
///   - `description`, `desc` or `tooltip` - Text shown when the entry is hovered (optional)
/// * `arrangement` - How the entries are placed (optional, `Row` by default):
///   - **Row** - All the entries on one row
///   - **Column** - One entry on each row
///   - **Grid(columns)** - Rows with this number of columns
/// * `text-attr` or `text-color` - Attribute of the labels (optional), using the same syntax as [`charattr!`]
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// let a = chartlegend!("x:1,y:1,w:40,h:1,entries:[CPU,GPU,RAM]");
/// let b = chartlegend!("x:1,y:1,w:40,h:2,arrangement:Grid(3),entries:[Jan,Feb,Mar,Apr,May,Jun]");
/// let c = chartlegend!("d:f,text-color:yellow,entries:[{Duck,marker:'🦆',description:'A bird'},{Horse,marker:'🐎'}]");
/// ```
#[proc_macro]
pub fn chartlegend(input: TokenStream) -> TokenStream {
    crate::controls::chartlegend::create(input)
}

/// Creates a new usage chart.
/// The format is `usagechart!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `segments`, `values`, or `data` - Initial segments (optional). Each entry is a positive integer (`u64`), or a segment description:
///   - `{value, label, fill: Solid, attr: red}` (for example `{48, 'OS', fill: CrossHatch, attr: green}`)
///   - `value` / `val` / `v` - Segment value (required; also the first positional value)
///   - `label` / `text` / `caption` / `name` - Segment label, shown in the tooltip (also the second positional value)
///   - `fill` / `fill-type` / `filltype` / `ft` - How the segment is drawn (optional, **Solid** by default). Can be:
///     **Solid**, **Shade75**, **Shade50**, **Shade25**, **Braille**, **Checkerboard**, **Grid**, **GridDouble** (or **grid-double**),
///     **CrossHatch** (or **cross-hatch**), **Dashed**, **DiagonalUp** (or **diagonal-up**), **DiagonalDown** (or **diagonal-down**),
///     **Notched**, **Custom(char)** (for example `Custom('#')` or `Custom(code: 0x2588)`), or a single character such as `'#'`
///   - `attr` / `attribute` / `charattr` / `color` - Character attribute, using the same syntax as [`charattr!`]. Without it, the segment uses the theme's chart colors
/// * `flags` - Control flags (optional). Can be:
///   - **Margins** - Leaves one empty character around the bar
///   - **DimSegmentsOnSelection** - Draws every segment except the selected one with the inactive chart color
///   - Combine flags with `+`, `|`, `,`, or as a list: `flags: Margins+DimSegmentsOnSelection`
/// * `sort`, `sort-type`, `sorttype`, or `order` - How the segments are ordered (optional). Can be:
///   - **None** - Keeps the order the segments were added in (default)
///   - **HighestToLowest** or **highest-to-lowest** - Largest value first
///   - **LowestToHighest** or **lowest-to-highest** - Smallest value first
///   - **Alphabetical** or **alpha** - By label, A to Z
///   - **ReverseAlphabetical** or **reverse-alphabetical** - By label, Z to A
/// * `total`, `total-usage`, or `totalusage` - What the segments are a part of (optional). Can be:
///   - **Auto** - The total is the sum of the segments (default). The bar is always full
///   - **Fixed(n)**, **fix(n)**, or a positive integer - The total is `n`. Space not covered by a segment stays empty
/// * `numeric-format` or `nf` - Format for the values in tooltips (optional), using the same syntax as [`numericformat!`]
/// * `content`, `label-content`, or `lc` - What the tooltip shows (optional). Can be:
///   - **Value** - The formatted value
///   - **Label** - The segment label
///   - **Percentage** or **percent** - The segment's share of the total usage, with two decimals (for example `18.75%`)
///   - **LabelAndValue** (or **label-and-value**, **label+value**) - `label: value`, or just the value when the label is empty. This is the default
///   - **LabelAndPercentage** (or **label-and-percentage**, **label+percentage**) - `label: percentage`, or just the percentage when the label is empty
/// * `selected`, `select`, or `selected-segment` - The index of the segment that is selected (optional).
///   The index is the position after sorting
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // Three segments that fill the parent
/// let chart = usagechart!("d:f, segments: [10, 20, 30]");
///
/// // A 256 GB drive, with the free space left empty
/// let chart = usagechart!(
///     "d:f,
///     flags: Margins+DimSegmentsOnSelection,
///     total: Fixed(256),
///     sort: HighestToLowest,
///     nf: {dec, suffix: ' GB'},
///     segments: [
///         {48, 'OS', fill: Solid, attr: green},
///         {36, 'Apps', fill: CrossHatch},
///         {22, label: 'Docs', fill: Grid, color: yellow}
///     ]"
/// );
///
/// // Alphabetical labels, with the first segment selected
/// let chart = usagechart!(
///     "x:1, y:1, w:40, h:3,
///     flags: Margins,
///     sort: alpha,
///     selected: 0,
///     values: [{10, 'Cache'}, {20, 'Media'}, {5, fill: Custom('#'), name: 'Other'}]"
/// );
/// ```
#[proc_macro]
pub fn usagechart(input: TokenStream) -> TokenStream {
    crate::controls::usagechart::create(input)
}

/// Creates a new heat map.
/// The format is `heatmap!("attributes")` where the attributes are pairs of key-value, separated by comma.
///
/// # Parameters
/// * `type` or `class` (required, first positional parameter) - Numeric type of the cell values (for example `i32` or `f64`)
/// * `size`, `grid`, `sz`, or `heatmap-size` (required unless `columns` and `rows` are set; also the second positional parameter) - Columns and rows of the grid, written as `24x14` or `24,14`.
///   The first number is the number of columns and the second is the number of rows. Each number is from 1 to 32000
/// * `columns` or `cols`, and `rows` - The same grid size as two numbers, for example `columns: 24, rows: 14`.
///   Use these or `size`, not both
/// * `values`, `data`, or `cells` - Initial cells (optional). Two forms are accepted:
///   - A grid of rows: `[[1, 2], [3, {4, label: Peak}]]`. Each inner list is one row, from top to bottom
///   - A flat list in row order: `[1, 2, 3, 4]`. The first row is filled from left to right, then the next row
///   - A cell is a number, an empty cell (`none` or `_`), or a cell description:
///     - `{value, label, fill: Dots, attr: red}` (for example `{10, 'Peak', fill: Stars, attr: green}`)
///     - `value` / `val` / `v` - Cell value (required; also the first positional value)
///     - `label` / `text` / `caption` / `name` - Tooltip label (also the second positional value). An empty label is allowed
///     - `fill` / `fill-type` / `filltype` / `ft` - Characters used to draw this cell (optional). Without it, the cell uses the heat map's default fill.
///       Same values as `fill` below
///     - `attr` / `attribute` / `charattr` / `color` - Colors of this cell (optional). Without them, the cell uses the heat map's default attribute.
///       Same values as `attr` below
/// * `flags` - Control flags (optional). Can be:
///   - **ScrollBars** - Shows scroll bars when the heat map is larger than the control
///   - **Margins** - Leaves one empty character around the grid
///   - **DimCellsOnSelection** - Draws every cell except the selected one with the inactive chart color
///   - Combine flags with `+`, `|`, `,`, or as a list: `flags: ScrollBars+Margins`
/// * `cell-size`, `cellsize`, or `cs` - Width and height of one cell, in characters (optional, `2x1` by default), for example `cell-size: 3x2`
/// * `tooltip`, `tooltip-format`, or `tf` - What the hover tooltip shows (optional). Can be:
///   - **Value** - The cell value
///   - **Label** - The cell label
///   - **Percentage** or **percent** - The cell's place between the smallest and the largest value
///   - **LabelAndValue** (or **label-and-value**, **label+value**) - `label: value`, or just the value when the label is empty. This is the default
///   - **LabelAndPercentage** (or **label-and-percentage**, **label+percentage**) - `label: percentage`, or just the percentage when the label is empty
/// * `fill` or `default-fill` - Characters used by cells that do not have their own fill (optional). Can be:
///   - **Shades** (default when this is omitted) - A space, `░`, `▒`, `▓`, or `█`
///   - **Dots**, **ASCII**, **Circles**, **Squares**, **Diamonds**, **Crosses**, **Stars**, **Asterisks**, **Flowers**, **Pluses** - A character chosen from the cell's value
///   - **Custom(char)** (for example `Custom('#')` or `Custom(code: 0x2588)`), or a single character such as `'#'`
/// * `attr`, `default-attr`, or `color` - Colors used by cells that do not have their own attribute (optional). Can be:
///   - A character attribute, using the same syntax as [`charattr!`] (for example `red` or `{fore: red, back: black}`). This is one fixed color
///   - **Fixed(attr)** - The same fixed color, written out
///   - **Range(start, end)** - Blends from `start` to `end` as the value goes from the minimum to the maximum (for example `Range(blue, red)`)
///   - Without this parameter, cells use the theme's first chart color
/// * `selected` - The selected cell (optional), as `{row, column}` (for example `{1, 6}`). Named keys are `row` or `r`, and `column`, `col`, or `c`
/// * Position and size:
///   - `x`, `y` - Position coordinates
///   - `width`/`w`, `height`/`h` - Control dimensions
/// * Layout:
///   - `align`/`a` - Alignment: Left, Right, Top, Bottom, Center, etc.
///   - `dock`/`d` - Docking: Left, Right, Top, Bottom, Center, etc.
/// * Margins: `left`/`l`, `right`/`r`, `top`/`t`, `bottom`/`b`
/// * State: `enabled`, `visible`
///
/// # Examples
/// ```rust,compile_fail
/// use appcui::prelude::*;
///
/// // A 4 by 3 grid that fills its parent
/// let map = heatmap!("i32, 4x3, d:f, values: [1, 5, 9, 2, 7, 3]");
///
/// // Rows, a custom cell, shades replaced by dots, and the hot cell selected
/// let map = heatmap!(
///     "type: i32,
///     size: 3x2,
///     flags: ScrollBars+Margins+DimCellsOnSelection,
///     cell-size: 3x2,
///     tooltip: LabelAndValue,
///     fill: Dots,
///     attr: red,
///     dock: fill,
///     values: [
///         [1, {10, 'Peak', fill: Stars, attr: green}, 3],
///         [none, 4, _]
///     ],
///     selected: {0, 1}"
/// );
///
/// // Columns and rows, a color range, and one repeated character
/// let map = heatmap!(
///     "i32, columns: 2, rows: 2, x:1, y:1, w:30, h:10,
///     fill: Custom('#'),
///     color: Range(blue, red),
///     data: [{7, label: Source}, 8, 9]"
/// );
/// ```
#[proc_macro]
pub fn heatmap(input: TokenStream) -> TokenStream {
    crate::controls::heatmap::create(input)
}
