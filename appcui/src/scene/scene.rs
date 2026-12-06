use super::Context;
use crate::graphics::*;
use crate::input::*;

/// Marker for the value shared by every scene.
///
/// Implement this on the struct passed to [`App::scene_app`](crate::system::App::scene_app).
/// Scenes read and write that value through [`Context::data`] and [`Context::data_mut`].
///
/// `#[derive(SharedData)]` on a struct is the usual implementation. A manual
/// `impl SharedData for MyData {}` is equivalent: the trait has no methods.
/// The derive accepts a struct.
///
/// # Examples
///
/// ```rust
/// use appcui::prelude::*;
///
/// #[derive(SharedData)]
/// struct Score {
///     points: u32,
/// }
///
/// let mut score = Score { points: 0 };
/// score.points += 1;
/// assert_eq!(score.points, 1);
/// ```
pub trait SharedData {}

/// Identity of one scene in a scene application.
///
/// `S` in [`Scene<D, S>`](Scene) and [`Context<D, S>`](Context) implements this
/// trait. Each value is one scene slot.
/// [`SceneAppBuilder::scene`](crate::system::SceneAppBuilder::scene) registers
/// an implementation for a value, and [`Context::goto_scene`] switches to one.
///
/// `#[derive(SceneType, Copy, Clone)]` on a unit enum implements this trait.
/// `Copy` and `Clone` are required by the trait; the derive does not add them.
/// Indices follow declaration order, starting at `0`. [`COUNT`](Self::COUNT) is
/// the number of variants. [`name`](Self::name) is the variant name.
/// [`from_index`](Self::from_index) returns `None` when `index` is outside `0..COUNT`.
///
/// # Examples
///
/// ```rust
/// use appcui::prelude::*;
///
/// #[derive(SceneType, Copy, Clone)]
/// enum Screens {
///     Title,
///     Play,
/// }
///
/// assert_eq!(Screens::COUNT, 2);
/// assert_eq!(Screens::Title.index(), 0);
/// assert_eq!(Screens::Play.name(), "Play");
/// assert!(matches!(Screens::from_index(1), Some(Screens::Play)));
/// assert!(Screens::from_index(2).is_none());
/// ```
pub trait SceneType: Copy + Clone {
    /// Number of scenes. For a derived enum this is the number of variants.
    const COUNT: usize;

    /// Position of this scene in `0..COUNT`.
    fn index(&self) -> usize;

    /// Name of this scene. For a derived enum this is the variant name.
    fn name(&self) -> &'static str;

    /// Scene at `index`, or `None` when `index` is outside `0..COUNT`.
    fn from_index(index: usize) -> Option<Self>;
}

/// One screen of a scene application.
///
/// Implement this trait for each variant of the [`SceneType`] enum and register
/// the value with [`SceneAppBuilder::scene`](crate::system::SceneAppBuilder::scene).
///
/// Only [`on_paint`](Self::on_paint) is required. The other methods are empty
/// by default.
///
/// `D` is the shared data ([`SharedData`]). `S` is the scene identity
/// ([`SceneType`]). Both stay fixed for the whole application.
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
/// ```
pub trait Scene<D: SharedData, S: SceneType> {
    /// Called the first time this scene becomes current, before [`on_enter`](Self::on_enter).
    ///
    /// Later visits skip this method and call [`on_enter`](Self::on_enter) only.
    /// [`Context::goto_scene`] during this method is rejected: a debug build
    /// panics and a release build drops the request.
    fn on_init(&mut self, _ctx: &mut Context<D, S>) {}

    /// Called every time this scene becomes current, after [`on_init`](Self::on_init) on the first visit.
    ///
    /// [`Context::goto_scene`] during this method is rejected: a debug build
    /// panics and a release build drops the request.
    fn on_enter(&mut self, _ctx: &mut Context<D, S>) {}

    /// Called when this scene stops being current, including when the application closes.
    ///
    /// [`Context::goto_scene`] during this method is rejected: a debug build
    /// panics and a release build drops the request.
    fn on_exit(&mut self, _ctx: &mut Context<D, S>) {}

    /// Called when the application closes, if this scene was entered at least once.
    ///
    /// The current scene receives [`on_exit`](Self::on_exit) first. Then every
    /// scene that was entered receives this method, in index order.
    /// [`Context::goto_scene`] during this method is rejected: a debug build
    /// panics and a release build drops the request.
    fn on_close(&mut self, _ctx: &mut Context<D, S>) {}

    /// Called once per frame, before [`on_paint`](Self::on_paint).
    ///
    /// The rate is the value set with [`SceneAppBuilder::fps`](crate::system::SceneAppBuilder::fps)
    /// (30 frames per second by default).
    ///
    /// # Parameters
    /// * `ticks` - Number of timer ticks since the application started.
    fn on_update(&mut self, _ctx: &mut Context<D, S>, _ticks: u64) {}

    /// Called when a key is pressed.
    ///
    /// When [`SceneAppBuilder::auto_close`](crate::system::SceneAppBuilder::auto_close)
    /// is enabled (the default), `Escape` closes the application before this method runs.
    ///
    /// # Parameters
    /// * `key` - The pressed key, including modifiers.
    /// * `ch` - The character produced by the key, or `'\0'` when the key has none.
    fn on_key_pressed(&mut self, _ctx: &mut Context<D, S>, _key: Key, _ch: char) {}

    /// Called when a mouse event occurs (move, press, release, drag, or wheel).
    ///
    /// For [`SceneSize::Fixed`], [`SceneSize::Fit`], and [`SceneSize::AspectRatio`],
    /// the positions in `Over`, `Pressed`, `Released`, `DoubleClick`, and `Drag`
    /// are relative to the top-left of the scene rectangle. `Enter`, `Leave`,
    /// and `Wheel` carry no position.
    ///
    /// # Parameters
    /// * `ev` - The mouse event.
    fn on_mouse_event(&mut self, _ctx: &mut Context<D, S>, _ev: &MouseEvent) {}

    /// Called when [`Context::scene_size`] changes.
    ///
    /// A terminal resize updates the scene size for [`SceneSize::Terminal`],
    /// [`SceneSize::Fit`], and [`SceneSize::AspectRatio`].
    /// [`SceneSize::Fixed`] keeps its size, so a terminal resize does not call
    /// this method in that mode.
    ///
    /// # Parameters
    /// * `size` - The new scene size, in character cells.
    fn on_resize(&mut self, _ctx: &mut Context<D, S>, _size: Size) {}

    /// Draws the current scene.
    ///
    /// Called after [`on_update`](Self::on_update) and after the optional clear
    /// from [`SceneAppBuilder::clear_char`](crate::system::SceneAppBuilder::clear_char).
    /// This method takes `&self`. Change state in the other methods.
    ///
    /// For [`SceneSize::Fixed`], [`SceneSize::Fit`], and [`SceneSize::AspectRatio`],
    /// the surface origin and clip are the centered scene rectangle, so `(0, 0)`
    /// is the top-left of the scene. [`SceneSize::Terminal`] paints the whole terminal.
    ///
    /// # Parameters
    /// * `ctx` - Shared data and the current scene size.
    /// * `surface` - The surface to paint. Clip and origin are already set for the scene.
    fn on_paint(&self, ctx: &Context<D, S>, surface: &mut Surface);
}

/// Size of the scene rectangle inside the terminal.
///
/// Pass a value to [`SceneAppBuilder::scene_size`](crate::system::SceneAppBuilder::scene_size).
/// The default is [`SceneSize::Terminal`].
///
/// Every variant except [`SceneSize::Terminal`] centers the rectangle in the
/// terminal. [`Context::scene_size`] reports the resulting size in character cells.
/// Paint coordinates and mouse positions then use that rectangle.
pub enum SceneSize {
    /// The scene fills the terminal.
    ///
    /// Paint coordinates and mouse positions match the terminal. The scene size
    /// changes with the terminal.
    Terminal,

    /// A constant size, centered in the terminal.
    ///
    /// Width and height must be greater than 0, or [`SceneAppBuilder::run`](crate::system::SceneAppBuilder::run)
    /// returns [`ErrorKind::InvalidParameter`](crate::system::ErrorKind::InvalidParameter).
    /// A terminal resize leaves this size unchanged.
    Fixed(Size),

    /// The largest integer multiple of `size` that fits in the terminal, centered.
    ///
    /// The scale is `min(terminal_width / width, terminal_height / height)`, using
    /// integer division, and is at least `1`. The scene size is
    /// `(width * scale, height * scale)`. Width and height must be greater than 0.
    /// When the terminal is smaller than `size`, the scale stays `1` and the scene
    /// stays at `size`.
    Fit(Size),

    /// The largest rectangle with the ratio `width:height` that fits in the terminal, centered.
    ///
    /// `width` and `height` are the ratio, not a character count. Both must be
    /// greater than 0. The fitted size is that ratio scaled by
    /// `min(terminal_width / width, terminal_height / height)`, rounded to whole
    /// cells, and at least 1 by 1.
    AspectRatio(u32, u32),
}
