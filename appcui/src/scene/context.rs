use crate::graphics::Size;

use super::{SharedData, SceneType};
pub struct Context<D,S> where D: SharedData, S: SceneType {
    pub(crate) data: D,
    pub(crate) next_scene: Option<S>,
    pub(crate) size: Size,
}

impl<D,S> Context<D,S> where D: SharedData, S: SceneType {
    pub fn shared_data(&self) -> &D {
        &self.data
    }
    pub fn shared_data_mut(&mut self) -> &mut D {
        &mut self.data
    }
    pub fn goto_scene(&mut self, scene: S) {
        self.next_scene = Some(scene);
    }
    pub fn scene_size(&self) -> Size {
        self.size
    }
}