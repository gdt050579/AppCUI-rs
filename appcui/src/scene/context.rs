use crate::{graphics::Size, system::RuntimeManager};
use crate::system::PaintMethods;
use super::{SceneType, SharedData};

/// Access to shared data and scene changes for the scene that is running.
///
/// Every [`Scene`](super::Scene) callback receives a `Context<D, S>`. `D` is the
/// value passed to [`App::scene_app`](crate::system::App::scene_app). `S` is the
/// [`SceneType`](super::SceneType) enum that names the scenes.
///
/// [`goto_scene`](Self::goto_scene) and [`close`](Self::close) take effect after
/// the current callback returns. [`repaint`](Self::repaint) requests a paint
/// before the next frame.
pub struct Context<D, S>
where
    D: SharedData,
    S: SceneType,
{
    pub(crate) data:         D,
    pub(crate) next_scene:   Option<S>,
    pub(crate) size:         Size,
    pub(crate) should_close: bool,
}

impl<D, S> Context<D, S>
where
    D: SharedData,
    S: SceneType,
{
    /// Borrows the shared data.
    pub fn data(&self) -> &D {
        &self.data
    }

    /// Mutably borrows the shared data.
    ///
    /// [`Scene::on_paint`](super::Scene::on_paint) receives `&Context`, so change
    /// the data from `on_update`, `on_enter`, or an input callback.
    pub fn data_mut(&mut self) -> &mut D {
        &mut self.data
    }

    /// Switches to `scene` after the current callback returns.
    ///
    /// The scene that is current then receives [`Scene::on_exit`](super::Scene::on_exit).
    /// The target receives [`Scene::on_init`](super::Scene::on_init) the first time
    /// it is entered, then [`Scene::on_enter`](super::Scene::on_enter) on every visit.
    /// Switching to the scene that is already current does nothing.
    ///
    /// Calling this from `on_init`, `on_enter`, `on_exit`, or `on_close` is rejected.
    /// A debug build panics. A release build drops the request.
    ///
    /// # Parameters
    /// * `scene` - The scene to enter.
    pub fn goto_scene(&mut self, scene: S) {
        self.next_scene = Some(scene);
    }

    /// Size of the scene rectangle, in character cells.
    ///
    /// This is the size produced by [`SceneSize`](super::SceneSize) for the
    /// current terminal. For [`SceneSize::Terminal`](super::SceneSize::Terminal)
    /// it is the terminal size. For the other variants it is the centered rectangle.
    pub fn scene_size(&self) -> Size {
        self.size
    }

    /// Closes the application after the current callback returns.
    ///
    /// The current scene receives [`Scene::on_exit`](super::Scene::on_exit).
    /// Every scene that has been entered receives [`Scene::on_close`](super::Scene::on_close),
    /// in index order.
    pub fn close(&mut self) {
        self.should_close = true;
    }

    /// Requests a paint before the next frame.
    ///
    /// A key, and any mouse event other than
    /// [`MouseEvent::Over`](crate::input::MouseEvent::Over), already requests a
    /// paint. `Over` waits for the next frame. Call this from
    /// [`Scene::on_mouse_event`](super::Scene::on_mouse_event) when a mouse move
    /// should update the screen sooner, for example to show a tooltip.
    ///
    /// This matters when the frame rate set with
    /// [`SceneAppBuilder::fps`](crate::system::SceneAppBuilder::fps) is low
    /// (such as `1`). At the default of 30 frames per second the next frame
    /// arrives soon enough.
    pub fn repaint(&mut self) {
        RuntimeManager::get().request_repaint();
    }
}
