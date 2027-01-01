//! User interface components and controls for AppCUI.
//!
//! This module provides a comprehensive set of UI controls and components for building
//! terminal-based user interfaces in the AppCUI framework. The UI module includes:
//!
//! # Core Components
//!
//! - [`Desktop`]: The main container for the application UI
//! - [`Window`]: Standard application windows
//! - [`Panel`]: Container for grouping related controls
//! - [`Layout`]: Management of control positioning and sizing
//!
//! # Input Controls
//!
//! - [`Button`]: Clickable button control
//! - [`TextField`]: Single-line text input
//! - [`TextArea`]: Multi-line text input and editing
//! - [`Password`]: Masked text input for secure data
//! - [`CheckBox`]: Boolean selection control
//! - [`RadioBox`]: Single selection from multiple options
//! - [`ThreeStateBox`]: Three-state checkbox (checked, unchecked, indeterminate)
//! - [`ComboBox`]: Editable dropdown list
//! - [`DropDownList`]: Non-editable dropdown list
//! - [`NumericSelector`]: Numeric value input and adjustment
//! - [`DatePicker`]: Date selection control
//! - [`KeySelector`]: Keyboard shortcut selector
//! - [`ColorPicker`]: Color selection control
//!
//! # Display Controls
//!
//! - [`Label`]: Static text display
//! - [`ProgressBar`]: Visual representation of progress
//! - [`Sparkline`]: Compact trend of a numeric series
//! - [`ChartLegend`]: Markers and labels that explain a chart
//! - [`ImageViewer`]: Display and manipulation of images
//! - [`Canvas`]: Custom drawing surface
//! - [`HLine`]/[`VLine`]: Horizontal and vertical separators
//!
//! # Navigation and Organization
//!
//! - [`Tab`]: Tabbed interface for organizing content
//! - [`Accordion`]: Collapsible sections of controls
//! - [`VSplitter`]/[`HSplitter`]: Resizable split views (vertical/horizontal)
//! - [`TreeView`]: Hierarchical data presentation
//! - [`ListBox`]: Simple list of selectable items
//! - [`ListView`]: Multi-column list with headers
//! - [`VirtualListBox`]: List of text items (up to millions) that are provided on demand
//! - [`PathFinder`]: File system navigation control
//! - [`PropertyGrid`]: Grouped list of an object's properties that the user can edit
//!
//! # Menus and Commands
//!
//! - [`Menu`]: Application menus
//! - [`CommandBar`]: Shortcut command interface
//!
//! # Example
//!
//! Creating a simple hello world window:
//!
//! ```rust, no_run
//! use appcui::prelude::*;
//!
//! fn main() -> Result<(), appcui::system::Error> {
//!     // Initialize the application
//!     App::new()
//!         .window(|| {
//!             // Create a window with centered layout and specific size
//!             let mut win = Window::new(
//!                 "First Window", 
//!                 LayoutBuilder::new().alignment(Alignment::Center).width(30).height(9).build(), 
//!                 window::Flags::Sizeable
//!             );
//!     
//!             // Add a label to the window
//!             win.add(Label::new("Hello World !", layout!("a:center,width:13,height:1")));
//!             
//!             // return the window
//!             win
//!         })
//!         // run the application
//!         .run()
//! }

pub mod layout;
pub mod common;


// controls
pub mod desktop;
pub mod checkbox;
pub mod radiobox;
pub mod rating;
pub mod threestatebox;
pub mod label;
pub mod panel;
pub mod password;
pub mod textfield;
pub mod richtextfield;
pub mod menu;
pub mod appbar;
pub mod command_bar;
pub mod window;
pub mod button;
pub mod tab;
pub mod accordion;
pub mod colorpicker;
pub mod charpicker;
pub mod canvas;
pub mod imageviewer;
pub mod keyselector;
pub mod components;
pub mod selector;
pub mod combobox;
pub mod dropdownlist;
pub mod numericselector;
pub mod vsplitter;
pub mod hsplitter;
pub mod hline;
pub mod hyperlink;
pub mod vline;
pub mod datepicker;
pub mod listbox;
pub mod listview;
pub mod togglebutton;
pub mod markdown;
pub mod pathfinder;
pub mod treeview;
pub mod progressbar;
pub mod textarea;
pub mod graphview;
pub mod timepicker;
pub mod bufferview;
pub mod hslider;
pub mod markdown_composer;
pub mod vbarchart;
pub mod hbarchart;
pub mod piechart;
pub mod linechart;
pub mod sparkline;
pub mod usagechart;
pub mod chartlegend;
pub mod heatmap;
pub mod vstackedbarchart;
pub mod hstackedbarchart;
pub mod propertygrid;
pub mod virtuallistbox;

// re-export
pub use common::ControlBase;
pub use common::ContainerBase;
pub use desktop::Desktop;
pub use checkbox::CheckBox;
pub use radiobox::RadioBox;
pub use rating::Rating;
pub use password::Password;
pub use textfield::TextField;
pub use richtextfield::RichTextField;
pub use threestatebox::ThreeStateBox;
pub use label::Label;
pub use panel::Panel;
pub use window::Window;
pub use window::ModalWindow;
pub use window::MainWindow;
pub use button::Button;
pub use tab::Tab;
pub use accordion::Accordion;
pub use canvas::Canvas;
pub use imageviewer::ImageViewer;
pub use keyselector::KeySelector;
pub use colorpicker::ColorPicker;
pub use charpicker::CharPicker;
pub use selector::Selector;
pub use combobox::ComboBox;
pub use dropdownlist::DropDownList;
pub use command_bar::CommandBar;
pub use layout::Layout;
pub use layout::LayoutBuilder;
pub use layout::Dock;
pub use layout::Alignment;
pub use layout::Pivot;
pub use numericselector::NumericSelector;
pub use vsplitter::VSplitter;
pub use hsplitter::HSplitter;
pub use hline::HLine;
pub use hyperlink::HyperLink;
pub use vline::VLine;
pub use datepicker::DatePicker;
pub use listbox::ListBox;
pub use listview::ListView;
pub use togglebutton::ToggleButton;
pub use markdown::Markdown;
pub use pathfinder::PathFinder;
pub use treeview::TreeView;
pub use progressbar::ProgressBar;
pub use textarea::TextArea;
pub use timepicker::TimePicker;
pub use bufferview::BufferView;
pub use bufferview::BufferAccess;
pub use menu::Menu;
pub use appbar::AppBar;
pub use graphview::GraphView;
pub use hslider::HSlider;
pub use vbarchart::VBarChart;
pub use hbarchart::HBarChart;
pub use piechart::PieChart;
pub use linechart::LineChart;
pub use markdown_composer::MarkdownComposer;
pub use sparkline::Sparkline;
pub use usagechart::UsageChart;
pub use chartlegend::ChartLegend;
pub use heatmap::HeatMap;
pub use vstackedbarchart::VStackedBarChart;
pub use hstackedbarchart::HStackedBarChart;
pub use propertygrid::PropertyGrid;
pub use virtuallistbox::VirtualListBox;