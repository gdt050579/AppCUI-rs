use super::Context;
use crate::graphics::*;
use crate::input::*;

pub trait SharedData {}
pub trait SceneType: Copy + Clone {
    const COUNT: usize;
    fn index(&self) -> usize;
    fn name(&self) -> &'static str;
    fn from_index(index: usize) -> Option<Self>;
}
pub trait Scene<D: SharedData, S: SceneType> {
    fn on_init(&mut self, _ctx: &mut Context<D, S>) {}
    fn on_enter(&mut self, _ctx: &mut Context<D, S>) {}
    fn on_exit(&mut self, _ctx: &mut Context<D, S>) {}
    fn on_close(&mut self, _ctx: &mut Context<D, S>) {}
    fn on_update(&mut self, _ctx: &mut Context<D, S>, _ticks: u64) {}
    fn on_key_pressed(&mut self, _ctx: &mut Context<D, S>, _key: Key, _ch: char) {}
    fn on_mouse_event(&mut self, _ctx: &mut Context<D, S>, _ev: &MouseEvent) {}
    fn on_resize(&mut self, _ctx: &mut Context<D, S>, _size: Size) {}
    fn on_paint(&self, ctx: &Context<D, S>, surface: &mut Surface);
}

pub enum SceneSize {
    Terminal,
    Fixed(Size),
    Fit(Size),
    AspectRatio(u32,u32),
}