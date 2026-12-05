use super::{SharedData, SceneType};
pub struct Context<D,S> where D: SharedData, S: SceneType {
    data: D,
    scene: S,
}