//! Application builders used to configure and start an AppCUI application.
//!
//! Obtain a builder from the matching [`App`](crate::system::App) constructor, chain
//! configuration methods, then call `run` to start the event loop.
//!
//! | Constructor | Builder | Typical use |
//! |-------------|---------|-------------|
//! | [`App::new`](crate::system::App::new) | [`MultiWindowAppBuilder`] | Desktop with one or more windows |
//! | [`App::main_window`](crate::system::App::main_window) | [`MainWindowAppBuilder`] | A single window that fills the desktop |
//! | [`App::frame_app`](crate::system::App::frame_app) | [`FrameAppBuilder`] | Games or animations that update every frame |
//! | [`App::input_app`](crate::system::App::input_app) | [`InputAppBuilder`] | Custom paint and input without window chrome |
//! | [`App::scene_app`](crate::system::App::scene_app) | [`SceneAppBuilder`] | Several scenes that share data and paint every frame |
//!
//! Every builder shares terminal settings such as size, title, backend, logging,
//! color schema, and screen restore. Window-based builders also expose desktop
//! UI settings (app bar, command bar, theme, timers, and a custom desktop).

mod internal_builder;
mod app_desktop;
mod multi_window_app_builder;
mod main_window_app_builder;
mod frame_app_builder;
mod scene_app_builder;
mod input_app_builder;
#[cfg(test)]
mod tests;

pub(crate) use internal_builder::impl_terminal_builder_methods;
pub(crate) use internal_builder::impl_ui_builder_methods;
pub(crate) use app_desktop::impl_app_desktop_methods;
pub(crate) use internal_builder::InternalBuilder;

pub use multi_window_app_builder::MultiWindowAppBuilder;
pub use main_window_app_builder::MainWindowAppBuilder;
pub use frame_app_builder::FrameAppBuilder;
pub use frame_app_builder::FrameApp;
pub use frame_app_builder::FrameAppRepaint;
pub use input_app_builder::InputAppBuilder;
pub use input_app_builder::InputApp;
pub use scene_app_builder::SceneAppBuilder;
