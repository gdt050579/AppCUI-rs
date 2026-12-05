use super::{SharedData, SceneType};
pub struct Context<D,S> where D: SharedData, S: SceneType {
    data: D,
    next_scene: Option<S>,
}

impl<D,S> Context<D,S> where D: SharedData, S: SceneType {
    pub(crate) fn new(data: D) -> Self {
        Self { data, next_scene: None }
    }
    pub fn shared_data(&self) -> &D {
        &self.data
    }
    pub fn shared_data_mut(&mut self) -> &mut D {
        &mut self.data
    }
    pub fn goto_scene(&mut self, scene: S) {
        self.next_scene = Some(scene);
    }
}