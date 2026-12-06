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
    closing: bool,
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
            closing: false,
        }
    }
    fn check_context_requests(&mut self) {
        if self.closing {
            return;
        }
        if self.context.should_close {
            self.close_app();
            App::close();
            return;
        }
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
        if self.context.should_close {
            self.check_context_requests();
        }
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
    fn close_app(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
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
            self.close_app();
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
        if !self.context.should_close {
            let milis = (1000u32 / self.fps) as u64;
            self.timer().unwrap().start(Duration::from_millis(milis));
        }
    }

    fn on_close(&mut self) -> ActionRequest {
        self.close_app();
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
/// Builder for a scene-based AppCUI application.
///
/// Obtain this builder with [`App::scene_app`](crate::system::App::scene_app).
/// The type parameters come from that call: `D` is the shared data
/// ([`SharedData`](crate::scene::SharedData)) and `S` is the scene identity
/// ([`SceneType`](crate::scene::SceneType)).
///
/// Register one [`Scene`](crate::scene::Scene) for every variant with [`scene`](Self::scene),
/// choose the first screen with [`start_scene`](Self::start_scene), then call
/// [`run`](Self::run). The scene rectangle is the whole terminal unless
/// [`scene_size`](Self::scene_size) says otherwise. The frame rate defaults to 30.
///
/// Terminal settings (`size`, `title`, `backend`, `palette`, `palette_as_rgb`,
/// `log_file`, `restore_screen`, `debug_script`) are available on this builder
/// as well.
///
/// # Examples
///
/// ```rust, no_run
/// use appcui::prelude::*;
///
/// #[derive(SharedData)]
/// struct Data;
///
/// #[derive(SceneType, Copy, Clone)]
/// enum Screens {
///     Main,
/// }
///
/// struct Main;
/// impl Scene<Data, Screens> for Main {
///     fn on_paint(&self, _ctx: &Context<Data, Screens>, surface: &mut Surface) {
///         surface.write_string(0, 0, "Hello", charattr!("white"), false);
///     }
/// }
///
/// fn main() -> Result<(), appcui::system::Error> {
///     App::scene_app(Data)
///         .scene(Screens::Main, Main)
///         .start_scene(Screens::Main)
///         .run()
/// }
/// ```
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
        }
    }
    /// Sets the frame rate.
    ///
    /// The value is clamped to `1..=120`. The default is 30 frames per second.
    /// The timer interval is `1000 / fps` milliseconds (integer division).
    /// [`Scene::on_update`](crate::scene::Scene::on_update) and
    /// [`Scene::on_paint`](crate::scene::Scene::on_paint) run at that rate.
    ///
    /// # Parameters
    /// * `fps` - Requested frames per second.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    ///
    /// App::scene_app::<Data, Screens>(Data).fps(60);
    /// ```
    #[inline(always)]
    pub fn fps(mut self, fps: u32) -> Self {
        self.fps = fps.clamp(1, 120);
        self
    }
    /// Enables or disables closing the application with the `Escape` key.
    ///
    /// When enabled (the default), `Escape` closes the application before
    /// [`Scene::on_key_pressed`](crate::scene::Scene::on_key_pressed).
    /// When disabled, `Escape` is delivered to that method.
    /// [`Context::close`](crate::scene::Context::close) still closes the application.
    ///
    /// # Parameters
    /// * `value` - `true` to close on `Escape`, `false` to handle that key in the scene.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    ///
    /// App::scene_app::<Data, Screens>(Data).auto_close(false);
    /// ```
    #[inline(always)]
    pub fn auto_close(mut self, value: bool) -> Self {
        self.auto_close = value;
        self
    }
    /// Sets the character used to fill the terminal before each paint.
    ///
    /// The default is `None`: clip and origin are reset and the previous frame
    /// stays on screen. Pass `Some(character)` to fill the terminal with that
    /// character before [`Scene::on_paint`](crate::scene::Scene::on_paint).
    ///
    /// # Parameters
    /// * `ch` - The fill character, or `None` to leave the previous frame in place.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    ///
    /// App::scene_app::<Data, Screens>(Data).clear_char(Some(char!("' ', gray, black")));
    /// ```
    #[inline(always)]
    pub fn clear_char(mut self, ch: Option<Character>) -> Self {
        self.clear_screen_char = ch;
        self
    }
    /// Sets how the scene rectangle is sized inside the terminal.
    ///
    /// The default is [`SceneSize::Terminal`](crate::scene::SceneSize::Terminal).
    /// [`SceneSize::Fixed`](crate::scene::SceneSize::Fixed),
    /// [`SceneSize::Fit`](crate::scene::SceneSize::Fit), and
    /// [`SceneSize::AspectRatio`](crate::scene::SceneSize::AspectRatio) center a
    /// smaller rectangle and report its size from [`Context::scene_size`](crate::scene::Context::scene_size).
    /// A width or height of `0` makes [`run`](Self::run) return
    /// [`ErrorKind::InvalidParameter`](crate::system::ErrorKind::InvalidParameter).
    ///
    /// # Parameters
    /// * `size` - The sizing mode.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    ///
    /// App::scene_app::<Data, Screens>(Data).scene_size(SceneSize::AspectRatio(16, 9));
    /// ```
    #[inline(always)]
    pub fn scene_size(mut self, size: SceneSize) -> Self {
        self.scene_size = size;
        self
    }
    /// Registers the implementation for one scene.
    ///
    /// Call this once for every variant of `S`. [`run`](Self::run) returns an
    /// error when a variant is missing, when the same variant is registered
    /// twice, or when `scene_type.index()` is outside `0..S::COUNT`.
    ///
    /// # Parameters
    /// * `scene_type` - The scene this implementation belongs to.
    /// * `scene` - The value that receives that scene's callbacks.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    /// struct Main;
    /// impl Scene<Data, Screens> for Main {
    ///     fn on_paint(&self, _: &Context<Data, Screens>, _: &mut Surface) {}
    /// }
    ///
    /// App::scene_app(Data).scene(Screens::Main, Main);
    /// ```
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
    /// Chooses the scene that is entered when the application starts.
    ///
    /// This call is required. [`run`](Self::run) returns
    /// [`ErrorKind::InvalidParameter`](crate::system::ErrorKind::InvalidParameter)
    /// when it is missing, when `scene_type.index()` is outside `0..S::COUNT`,
    /// or when that variant was not passed to [`scene`](Self::scene).
    ///
    /// # Parameters
    /// * `scene_type` - The first scene.
    ///
    /// # Examples
    ///
    /// ```rust, no_run
    /// use appcui::prelude::*;
    ///
    /// #[derive(SharedData)]
    /// struct Data;
    /// #[derive(SceneType, Copy, Clone)]
    /// enum Screens { Main }
    ///
    /// App::scene_app::<Data, Screens>(Data).start_scene(Screens::Main);
    /// ```
    pub fn start_scene(mut self, scene_type: S) -> Self {
        self.start_scene = Some(scene_type);
        self
    }
    /// Builds the application and starts the event loop.
    ///
    /// This consumes the builder. The start scene is entered (`on_init`, then
    /// `on_enter`), then the frame timer starts. The loop calls `on_update` and
    /// `on_paint` until the application closes.
    ///
    /// # Errors
    ///
    /// Returns [`crate::system::Error`] in these cases:
    ///
    /// * [`ErrorKind::InvalidParameter`](crate::system::ErrorKind::InvalidParameter)
    ///   when [`start_scene`](Self::start_scene) was not called, the start scene
    ///   was not registered, a scene index is outside `0..S::COUNT`, the same
    ///   scene was registered twice, or [`scene_size`](Self::scene_size) has a
    ///   width or height of `0`.
    /// * [`ErrorKind::InitializationFailure`](crate::system::ErrorKind::InitializationFailure)
    ///   when a variant of `S` has no [`scene`](Self::scene) registration, or when
    ///   the terminal cannot be created (including a second application in the
    ///   same process).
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
            should_close: false,
        };
        let mut dsk = AppDesktop::new(ctx, self.scenes);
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
