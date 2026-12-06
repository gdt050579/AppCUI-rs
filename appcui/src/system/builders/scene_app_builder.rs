use crate::prelude::*;
use std::time::Duration;

use super::impl_app_desktop_methods;
use super::impl_terminal_builder_methods;
use super::InternalBuilder;

#[repr(C)]
struct AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    base: Desktop,
    scenes: Vec<Option<Box<dyn Scene<D, S>>>>,
    initialized: Vec<bool>,
    fps: u32,
    auto_close: bool,
    current_scene_index: usize,
    context: Context<D, S>,
    clear_screen_char: Option<Character>,
    scene_size: SceneSize,
    scene_rect: Rect,
    on_close_request: Option<fn(data: &mut D) -> ActionRequest>,
}
impl_app_desktop_methods!(AppDesktop<D, S> where D: SharedData, S: SceneType);
impl<D, S> AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn new(context: Context<D, S>, scenes: Vec<Option<Box<dyn Scene<D, S>>>>) -> Self {
        let mut initialized = Vec::with_capacity(S::COUNT);
        initialized.resize_with(S::COUNT, || false);
        Self {
            base: Desktop::new(),
            scenes,
            initialized,
            fps: 30,
            auto_close: true,
            current_scene_index: usize::MAX,
            context,
            clear_screen_char: None,
            scene_size: SceneSize::Terminal,
            scene_rect: Rect::with_point_and_size(Point::ORIGIN, Size::ZERO),
            on_close_request: None,
        }
    }
    fn check_context_requests(&mut self) {
        if let Some(next_scene) = self.context.next_scene.take() {
            self.goto_scene(next_scene.index());
        }
    }
    fn call(&mut self, f: impl FnOnce(&mut dyn Scene<D, S>, &mut Context<D, S>)) {
        if let Some(Some(scene)) = self.scenes.get_mut(self.current_scene_index) {
            f(scene.as_mut(), &mut self.context);
        }
        self.check_context_requests();
    }
    fn goto_scene(&mut self, index: usize) {
        if index >= S::COUNT {
            // panic on debug mode
            #[cfg(debug_assertions)]
            {
                panic!("Invalid scene index: {} - expected: 0..{}", index, S::COUNT);
            }
            // log on release mode
            #[cfg(not(debug_assertions))]
            {
                return;
            }
        }
        if index == self.current_scene_index {
            return;
        }
        // call on_exit on the current scene
        if let Some(Some(scene)) = self.scenes.get_mut(self.current_scene_index) {
            scene.on_exit(&mut self.context);
            self.clear_next_scene();
        }
        if !self.initialized[index] {
            self.scenes[index].as_mut().unwrap().on_init(&mut self.context);
            self.initialized[index] = true;
            self.clear_next_scene();
        }
        self.scenes[index].as_mut().unwrap().on_enter(&mut self.context);
        self.current_scene_index = index;
        self.clear_next_scene();
    }
    fn compute_scene_rect(&mut self, size: Size, terminal_size: Size) {
        self.context.size = size;
        let point = Point::new(
            (terminal_size.width as i32 - size.width as i32) / 2,
            (terminal_size.height as i32 - size.height as i32) / 2,
        );
        self.scene_rect = Rect::with_point_and_size(point, size);
    }
    fn update_context_size(&mut self, new_size: Size) {
        match self.scene_size {
            SceneSize::Terminal => self.compute_scene_rect(new_size, new_size),
            SceneSize::Fixed(size) => self.compute_scene_rect(size, new_size),
            SceneSize::Fit(size) => {
                let rap_width = (new_size.width / size.width).max(1);
                let rap_height = (new_size.height / size.height).max(1);
                let rap = rap_width.min(rap_height);
                let sz = Size::new(size.width * rap, size.height * rap);
                self.compute_scene_rect(sz, new_size);
            }
            SceneSize::AspectRatio(width, height) => {
                let rap_width = new_size.width as f32 / width as f32;
                let rap_height = new_size.height as f32 / height as f32;
                let rap = rap_width.min(rap_height);
                let sz = Size::new(
                    ((width as f32 * rap).round() as u32).max(1),
                    ((height as f32 * rap).round() as u32).max(1),
                );
                self.compute_scene_rect(sz, new_size);
            }
        }
    }
    fn clear_next_scene(&mut self) {
        if self.context.next_scene.take().is_some() {
            #[cfg(debug_assertions)]
            {
                panic!("You can not call goto_scene(...) while in on_init(...), on_enter(....), on_exit(...) or on_close(...) !");
            }
        }
    }
}
impl<D, S> OnPaint for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        surface.reset_clip_and_origin();
        if let Some(ch) = self.clear_screen_char {
            surface.reset(ch);
        }
        match self.scene_size {
            SceneSize::Terminal => {}
            SceneSize::Fixed(_) | SceneSize::Fit(_) | SceneSize::AspectRatio(_, _) => {
                surface.set_base_clip(
                    self.scene_rect.left(),
                    self.scene_rect.top(),
                    self.scene_rect.right(),
                    self.scene_rect.bottom(),
                );
                surface.set_base_origin(self.scene_rect.left(), self.scene_rect.top());
                surface.reset_origin();
                surface.reset_clip();
            }
        }
        if let Some(Some(scene)) = self.scenes.get(self.current_scene_index) {
            scene.on_paint(&self.context, surface);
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
            if let Some(on_close_request) = self.on_close_request {
                if on_close_request(&mut self.context.data) == ActionRequest::Deny {
                    return EventProcessStatus::Ignored;
                }
            }
            App::close();
            return EventProcessStatus::Processed;
        }
        self.call(|scene, context| scene.on_key_pressed(context, key, character));
        EventProcessStatus::Processed
    }
}
impl<D, S> OnMouseEvent for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        let mut event = *event;
        if matches!(self.scene_size, SceneSize::Fixed(_) | SceneSize::Fit(_) | SceneSize::AspectRatio(_, _)) {
            let x_dif = self.scene_rect.left();
            let y_dif = self.scene_rect.top();
            match &mut event {
                MouseEvent::Enter | MouseEvent::Leave | MouseEvent::Wheel(_) => {}
                MouseEvent::Over(point) => {
                    point.x -= x_dif;
                    point.y -= y_dif;
                }
                MouseEvent::Pressed(ed) | MouseEvent::Released(ed) | MouseEvent::DoubleClick(ed) | MouseEvent::Drag(ed) => {
                    ed.x -= x_dif;
                    ed.y -= y_dif;
                }
            }
        }
        self.call(|scene, context| scene.on_mouse_event(context, &event));
        if matches!(event, MouseEvent::Over(_)) {
            EventProcessStatus::Ignored
        } else {
            EventProcessStatus::Processed
        }
    }
}
impl<D, S> OnResize for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_resize(&mut self, _: Size, new_size: Size) {
        let old = self.context.size;
        self.update_context_size(new_size);
        if self.context.size != old {
            let sz = self.context.size;
            self.call(|scene, ctx| scene.on_resize(ctx, sz));
        }
    }
}
impl<D, S> DesktopEvents for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_start(&mut self) {
        self.update_context_size(self.base.size());
        let idx = self.current_scene_index;
        self.current_scene_index = usize::MAX;
        self.goto_scene(idx);
        let milis = (1000u32 / self.fps) as u64;
        self.timer().unwrap().start(Duration::from_millis(milis));
    }

    fn on_close(&mut self) -> ActionRequest {
        if let Some(on_close_request) = self.on_close_request {
            if  on_close_request(&mut self.context.data) == ActionRequest::Deny {
                return ActionRequest::Deny;
            }
        }
        self.timer().unwrap().stop();
        if let Some(Some(scene)) = self.scenes.get_mut(self.current_scene_index) {
            scene.on_exit(&mut self.context);
            self.clear_next_scene();
        }
        for (index, value) in self.initialized.iter().enumerate() {
            if *value {
                self.scenes[index].as_mut().unwrap().on_close(&mut self.context);
            }
        }
        self.clear_next_scene();
        ActionRequest::Allow
    }
}

impl<D, S> TimerEvents for AppDesktop<D, S>
where
    D: SharedData,
    S: SceneType,
{
    fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
        self.call(|scene, context| scene.on_update(context, ticks));
        EventProcessStatus::Processed
    }
}
pub struct SceneAppBuilder<D, S>
where
    D: SharedData + 'static,
    S: SceneType + 'static,
{
    builder: InternalBuilder,
    fps: u32,
    auto_close: bool,
    data: D,
    scenes: Vec<Option<Box<dyn Scene<D, S>>>>,
    start_scene: Option<S>,
    clear_screen_char: Option<Character>,
    scene_size: SceneSize,
    invalid_scene_index: Option<S>,
    duplicate_scene: Option<S>,
    on_close_request: Option<fn(data: &mut D) -> ActionRequest>,
}

impl<D, S> SceneAppBuilder<D, S>
where
    D: SharedData + 'static,
    S: SceneType + 'static,
{
    pub(crate) fn new(data: D) -> Self {
        let mut scenes = Vec::with_capacity(S::COUNT);
        scenes.resize_with(S::COUNT, || None);
        Self {
            builder: InternalBuilder::new(),
            fps: 30,
            auto_close: true,
            data,
            scenes,
            start_scene: None,
            clear_screen_char: None,
            scene_size: SceneSize::Terminal,
            invalid_scene_index: None,
            duplicate_scene: None,
            on_close_request: None,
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
    pub fn clear_char(mut self, ch: Option<Character>) -> Self {
        self.clear_screen_char = ch;
        self
    }
    #[inline(always)]
    pub fn scene_size(mut self, size: SceneSize) -> Self {
        self.scene_size = size;
        self
    }
    pub fn scene(mut self, scene_type: S, scene: impl Scene<D, S> + 'static) -> Self {
        if scene_type.index() >= S::COUNT {
            self.invalid_scene_index = Some(scene_type);
            return self;
        }
        if self.scenes[scene_type.index()].is_some() {
            self.duplicate_scene = Some(scene_type);
            return self;
        }
        self.scenes[scene_type.index()] = Some(Box::new(scene));
        self
    }
    pub fn start_scene(mut self, scene_type: S) -> Self {
        self.start_scene = Some(scene_type);
        self
    }
    pub fn on_close_request(mut self, calback: fn(data: &mut D) -> ActionRequest) -> Self {
        self.on_close_request = Some(calback);
        self
    }
    #[inline(always)]
    pub fn run(mut self) -> Result<(), crate::system::Error> {
        if let Some(invalid_scene_index) = self.invalid_scene_index {
            return Err(crate::system::Error::new(
                ErrorKind::InvalidParameter,
                format!(
                    "Scene index out of bounds (value: {} for scene: {}) - expected: 0..{}",
                    invalid_scene_index.index(),
                    invalid_scene_index.name(),
                    S::COUNT
                ),
            ));
        }
        if let Some(duplicate_scene) = self.duplicate_scene {
            return Err(crate::system::Error::new(
                ErrorKind::InvalidParameter,
                format!("Scene '{}' was added multiple times !", duplicate_scene.name()),
            ));
        }
        if self.start_scene.is_none() {
            return Err(crate::system::Error::new(
                ErrorKind::InvalidParameter,
                "Start scene not defined (have you add .start_scene(...) before .run()?)".to_string(),
            ));
        }
        let start_scene = self.start_scene.unwrap();
        if start_scene.index() >= S::COUNT {
            return Err(crate::system::Error::new(
                ErrorKind::InvalidParameter,
                format!(
                    "Start scene index out of bounds (value: {} for scene: {}) - expected: 0..{}",
                    start_scene.index(),
                    start_scene.name(),
                    S::COUNT
                ),
            ));
        }
        if self.scenes[start_scene.index()].is_none() {
            return Err(crate::system::Error::new(
                ErrorKind::InvalidParameter,
                format!(
                    "Start scene not defined (have you add .scene(...) association for Scene : {} before .run()?)",
                    start_scene.name()
                ),
            ));
        }
        match self.scene_size {
            SceneSize::Terminal => {}
            SceneSize::Fixed(size) | SceneSize::Fit(size) => {
                if !size.is_valid() {
                    return Err(crate::system::Error::new(
                        ErrorKind::InvalidParameter,
                        format!(
                            "Scene size is not valid (width: {}, height: {}) - width and height must be greater than 0",
                            size.width, size.height
                        ),
                    ));
                }
            }
            SceneSize::AspectRatio(width, height) => {
                if width == 0 || height == 0 {
                    return Err(crate::system::Error::new(
                        ErrorKind::InvalidParameter,
                        format!(
                            "Aspect ratio is not valid (width: {}, height: {}) - width and height must be greater than 0",
                            width, height
                        ),
                    ));
                }
            }
        }
        // check if each scene was added
        for (index, scene) in self.scenes.iter().enumerate().take(S::COUNT) {
            if scene.is_none() {
                let name = S::from_index(index).map(|s| s.name()).unwrap_or("???");
                return Err(crate::system::Error::new(
                    ErrorKind::InitializationFailure,
                    format!("No scene was added for `{}` (index: {})", name, index),
                ));
            }
        }
        let ctx = Context {
            data: self.data,
            next_scene: None,
            size: Size::new(0, 0),
        };
        let mut dsk = AppDesktop::new(ctx, self.scenes);
        dsk.on_close_request = self.on_close_request;
        dsk.fps = self.fps;
        dsk.auto_close = self.auto_close;
        dsk.clear_screen_char = self.clear_screen_char;
        dsk.scene_size = self.scene_size;
        dsk.current_scene_index = start_scene.index();
        self.builder.desktop(dsk);
        let app = self.builder.build()?;
        app.start_app()
    }

    impl_terminal_builder_methods!();
}