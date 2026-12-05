use super::Context;
use crate::graphics::*;
use crate::input::*;

pub trait SharedData {}
pub trait SceneType {
    const COUNT: usize;
    fn get_index(&self) -> usize;
}
pub trait Scene<D: SharedData, S: SceneType> {
    fn on_init(&mut self, ctx: &mut Context<D, S>) {}
    fn on_enter(&mut self, ctx: &mut Context<D, S>) {}
    fn on_exit(&mut self, ctx: &mut Context<D, S>) {}
    fn on_close(&mut self, ctx: &mut Context<D, S>) {}
    fn on_update(&mut self, ctx: &mut Context<D, S>, ticks: u64) {}
    fn on_key_pressed(&mut self, ctx: &mut Context<D, S>, key: Key, ch: char) {}
    fn on_mouse_event(&mut self, ctx: &mut Context<D, S>, ev: &MouseEvent) {}
    fn on_resize(&mut self, ctx: &mut Context<D, S>, size: Size) {}
    fn on_paint(&self, data: &D, surface: &mut Surface);
}
