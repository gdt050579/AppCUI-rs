use super::{SharedData, SceneType};
pub struct Context<D,S> where D: SharedData, S: SceneType {
    data: D,
    scene: S,
}

impl<D,S> Context<D,S> where D: SharedData, S: SceneType {
    pub fn shared_data(&self) -> &D {
        &self.data
    }
    pub fn shared_data_mut(&mut self) -> &mut D {
        &mut self.data
    }
}