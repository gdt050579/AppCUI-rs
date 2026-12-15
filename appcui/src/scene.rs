//! Scenes for [`App::scene_app`](crate::system::App::scene_app).
//!
//! A scene application is a set of screens that share one data value and take
//! turns painting the terminal. The types in this module are the pieces of that
//! application. They are re-exported by [`crate::prelude`].
//!
//! | Item | Role |
//! | --- | --- |
//! | [`SharedData`] | Marker for the value passed to `App::scene_app`. Derive it on a struct. |
//! | [`SceneType`] | Identity of each scene. Derive it on a unit enum together with `Copy` and `Clone`. |
//! | [`Scene`] | Paint, input, and lifetime callbacks for one scene. |
//! | [`SceneSize`] | How large the scene rectangle is inside the terminal. |
//! | [`Context`] | Shared data, the current scene size, scene changes, and close. |
//!
//! Register each scene with [`SceneAppBuilder::scene`](crate::system::SceneAppBuilder::scene)
//! and choose the first one with [`SceneAppBuilder::start_scene`](crate::system::SceneAppBuilder::start_scene).

mod context;
mod scene;

pub use context::Context;
pub use scene::Scene;
pub use scene::SceneSize;
pub use scene::SceneType;
pub use scene::SharedData;
