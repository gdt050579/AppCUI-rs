use crate::prelude::*;
use std::time::Duration;

use super::impl_app_desktop_methods;
use super::impl_terminal_builder_methods;
use super::InternalBuilder;
use crate::scene::*;

pub trait SceneApp {}

#[repr(C)]
struct AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    base: Desktop,
    scenes: Vec<Option<Box<dyn Scene<D, S>>>>,
    fps: u32,
    auto_close: bool,
    current_scene_index: usize,
    context: Context<D, S>,
}
impl_app_desktop_methods!(AppDesktop<D, S> where D: SharedData, S: SceneType);
impl<D, S> AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn new(context: Context<D, S>, scenes: Vec<Option<Box<dyn Scene<D, S>>>>, fps: u32, auto_close: bool, current_scene_index: usize) -> Self {
        Self {
            base: Desktop::new(),
            scenes,
            fps,
            auto_close,
            current_scene_index,
            context,
        }
    }
    #[inline(always)]
    fn current_scene(&self) -> Option<&Box<dyn Scene<D, S>>> {
        if self.current_scene_index >= self.scenes.len() {
            None
        } else {
            self.scenes[self.current_scene_index].as_ref()
        }
    }
    #[inline(always)]
    fn take_current_scene(&mut self) -> Option<Box<dyn Scene<D, S>>> {
        if self.current_scene_index >= self.scenes.len() {
            None
        } else {
            self.scenes[self.current_scene_index].take()
        }
    }
    #[inline(always)]
    fn put_current_scene(&mut self, scene: Box<dyn Scene<D, S>>) {
        if self.current_scene_index < self.scenes.len() && self.scenes[self.current_scene_index].is_none() {
            self.scenes[self.current_scene_index] = Some(scene);
        }
    }
}
impl<D, S> OnPaint for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        if let Some(scene) = self.current_scene() {
            surface.reset_clip_and_origin();
            scene.on_paint(&self.context.shared_data(), surface);
        }
    }
}
impl<D, S> OnKeyPressed for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        if self.auto_close && key.value() == key!("Escape") {
            App::close();
            return EventProcessStatus::Processed;
        }
        if let Some(mut scene) = self.take_current_scene() {
            scene.on_key_pressed(&mut self.context, key, character);
            self.put_current_scene(scene);
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}
impl<D, S> OnMouseEvent for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        if let Some(mut scene) = self.take_current_scene() {
            scene.on_mouse_event(&mut self.context, event);
            self.put_current_scene(scene);
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}
impl<D, S> OnResize for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_resize(&mut self, _: Size, new_size: Size) {
        todo!()
    }
}
impl<D, S> DesktopEvents for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_start(&mut self) {
        let milis = (1000u32 / self.fps) as u64;
        self.timer().unwrap().start(Duration::from_millis(milis));
        //self.frame_app.on_start();
        todo!()
    }

    fn on_close(&mut self) -> ActionRequest {
        todo!()
        // if self.frame_app.on_close() == ActionRequest::Allow {
        //     self.timer().unwrap().stop();
        //     ActionRequest::Allow
        // } else {
        //     ActionRequest::Deny
        // }
    }
}

impl<D, S> TimerEvents for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
        // self.frame_app.on_update(ticks);
        todo!();
        EventProcessStatus::Processed
    }
}
pub struct SceneAppBuilder<T: SceneApp + 'static> {
    builder: InternalBuilder,
    fps: u32,
    auto_close: bool,
    frame_app: T,
}

impl<T: SceneApp + 'static> SceneAppBuilder<T> {
    pub(crate) fn new(frame_app: T) -> Self {
        Self {
            builder: InternalBuilder::new(),
            fps: 30,
            auto_close: true,
            frame_app,
        }
    }
    #[inline(always)]
    pub fn fps(mut self, fps: u32) -> Self {
        self.fps = fps.clamp(1, 120);
        self
    }
    #[inline(always)]
    pub fn auto_close(mut self, value: bool) -> Self {
        self.auto_close = value;
        self
    }
    #[inline(always)]
    pub fn run(mut self) -> Result<(), crate::system::Error> {
        todo!();
        // self.builder
        //     .desktop(AppDesktop::new(self.scenes, self.fps, self.auto_close));
        let app = self.builder.build()?;
        app.start_app()
    }

    impl_terminal_builder_methods!();
}
