//! Common UI components and utilities shared across multiple control types.
//!
//! The components module provides reusable elements and helpers that are used by various
//! UI controls to implement common functionality like item rendering and event handling.

mod combobox_component;
mod searchbar;
mod scrollbars_components;
mod listscrollbars;
mod scrollbars;
mod symbol;
mod bar;
mod stackbar;
pub mod column;
mod columns_header;
mod navigator_component;
mod list_items_cache;
mod virtual_list_component;
mod text_edit_component;
mod char_class;
mod textfield_selection;
pub mod listitem;

// pub(crate) use self::scrollbars::VScrollBar;
// pub(crate) use self::horizontal_scrollbar::HScrollBar;
// use self::process_event_result::ProcessEventResult;
pub(crate) use self::combobox_component::ComboBoxComponent;
pub(crate) use self::combobox_component::ComboBoxComponentDataProvider;
pub(crate) use self::navigator_component::NavigatorComponent;
pub(crate) use self::navigator_component::NavigatorComponentControlFunctions;
pub(crate) use self::list_items_cache::ListItemStatus;
pub(crate) use self::virtual_list_component::VirtualListComponent;
pub(crate) use self::text_edit_component::TextEditComponent;
pub(crate) use self::text_edit_component::TextEditFlags;
pub(crate) use self::char_class::CharClass;
pub(crate) use self::textfield_selection::TextFieldSelection;
pub(crate) use self::symbol::Symbol;
pub(crate) use self::bar::BarLayout;
pub(crate) use self::bar::BarDefaults;
pub(crate) use self::bar::BarWithLayout;
pub(crate) use self::stackbar::paint_segment_vertical;
pub(crate) use self::stackbar::paint_segment_horizontal;
pub(crate) use self::stackbar::resolve_attr;
pub(crate) use self::stackbar::segment_rows;
pub(crate) use self::stackbar::segment_cols;
pub(crate) use self::stackbar::StackWithLayout;
pub(crate) use self::stackbar::ValueMapping;

pub use self::listitem::*;

pub use self::scrollbars::ScrollBars;
pub use self::listscrollbars::ListScrollBars;
pub use self::column::Column;
pub use self::listitem::ListItem;
pub use self::columns_header::ColumnsHeader;
pub use self::columns_header::ColumnsHeaderAction;
pub use self::bar::BarDrawMode;
pub use self::bar::BarFillType;
pub use self::bar::BarCapType;
pub use self::bar::BarPointType;
pub use self::bar::BarLargePointType;
pub use self::bar::BarFramedPointType;
pub use self::bar::BarBuilder;
pub use self::bar::Bar;
pub use self::bar::BarSpan;
pub use self::bar::Bars;
pub use self::bar::BarScale;
pub use self::stackbar::StackBar;
pub use self::stackbar::StackBarBuilder;
pub use self::stackbar::StackBarDrawMode;
pub use self::stackbar::StackBarScale;
pub use self::stackbar::BarsStack;
pub use self::stackbar::BarsStackBuilder;
