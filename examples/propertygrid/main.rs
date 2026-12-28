use appcui::prelude::*;
use appcui::ui::propertygrid::PropertyId;
use std::time::Duration;

const TICK: Duration = Duration::from_millis(50);
const MAX_SPEED: u32 = 10;

#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq)]
enum BallBorder {
    None,
    Single,
    Double,
    #[Property(name: "Thick")]
    SingleThick,
    Border,
    Ascii,
    #[Property(name: "Ascii round")]
    AsciiRound,
    #[Property(name: "Rounded")]
    SingleRound,
    Braille,
}

impl BallBorder {
    fn line_type(self) -> Option<LineType> {
        match self {
            BallBorder::None => None,
            BallBorder::Single => Some(LineType::Single),
            BallBorder::Double => Some(LineType::Double),
            BallBorder::SingleThick => Some(LineType::SingleThick),
            BallBorder::Border => Some(LineType::Border),
            BallBorder::Ascii => Some(LineType::Ascii),
            BallBorder::AsciiRound => Some(LineType::AsciiRound),
            BallBorder::SingleRound => Some(LineType::SingleRound),
            BallBorder::Braille => Some(LineType::Braille),
        }
    }
}

#[derive(Copy, Clone)]
struct Scene {
    position: Point,
    size: Size,
    ball_fore: Color,
    ball_back: Color,
    ball_char: char,
    ball_border: Option<LineType>,
    wall_fore: Color,
    wall_back: Color,
    wall_char: Option<char>,
    background_fore: Color,
    background_back: Color,
    background_char: char,
}

#[derive(Properties)]
struct BallSettings {
    #[Property(group: "Ball")]
    position: Point,
    #[Property(group: "Ball")]
    size: Size,
    #[Property(group: "Ball", min: 1, max: 10)]
    speed: u32,
    #[Property(name: "Fore color", group: "Ball")]
    ball_fore: Option<Color>,
    #[Property(name: "Back color", group: "Ball")]
    ball_back: Option<Color>,
    #[Property(name: "Character", group: "Ball")]
    ball_char: Option<char>,
    #[Property(name: "Border", group: "Ball", type: enum)]
    ball_border: BallBorder,
    #[Property(group: "Ball", type: rating(5))]
    rating: u8,
    #[Property(name: "Fore color", group: "Walls")]
    wall_fore: Option<Color>,
    #[Property(name: "Back color", group: "Walls")]
    wall_back: Option<Color>,
    #[Property(name: "Character", group: "Walls")]
    wall_char: Option<char>,
    #[Property(name: "Fore color", group: "Background")]
    background_fore: Option<Color>,
    #[Property(name: "Back color", group: "Background")]
    background_back: Option<Color>,
    #[Property(name: "Character", group: "Background")]
    background_char: Option<char>,
    #[Property(name: "Size", group: "Background", readonly)]
    background_size: Size,
    #[Property(name: "User name", group: "Login")]
    user_name: String,
    #[Property(group: "Login", type: password)]
    password: String,
    #[Property(group: "Simulation")]
    stop: bool,
    direction: Point,
    ticks: u32,
}

impl BallSettings {
    fn new() -> Self {
        Self {
            position: Point::new(3, 2),
            size: Size::new(6, 3),
            speed: 5,
            ball_fore: None,
            ball_back: None,
            ball_char: None,
            ball_border: BallBorder::Single,
            rating: 3,
            wall_fore: None,
            wall_back: None,
            wall_char: None,
            background_fore: None,
            background_back: None,
            background_char: None,
            background_size: Size::new(0, 0),
            user_name: String::from("guest"),
            password: String::new(),
            stop: false,
            direction: Point::new(1, 1),
            ticks: 0,
        }
    }

    fn scene(&self) -> Scene {
        Scene {
            position: self.position,
            size: self.size,
            ball_fore: self.ball_fore.unwrap_or(Color::White),
            ball_back: self.ball_back.unwrap_or(Color::DarkRed),
            ball_char: self.ball_char.unwrap_or(' '),
            ball_border: self.ball_border.line_type(),
            wall_fore: self.wall_fore.unwrap_or(Color::Yellow),
            wall_back: self.wall_back.unwrap_or(Color::Black),
            wall_char: self.wall_char,
            background_fore: self.background_fore.unwrap_or(Color::Gray),
            background_back: self.background_back.unwrap_or(Color::Black),
            background_char: self.background_char.unwrap_or(' '),
        }
    }

    fn inner_size(&self) -> Size {
        Size::new(
            self.background_size.width.saturating_sub(2),
            self.background_size.height.saturating_sub(2),
        )
    }

    fn step_axis(position: i32, direction: i32, length: u32, room: u32) -> (i32, i32) {
        let max = room.saturating_sub(length) as i32;
        if max <= 0 {
            return (0, direction);
        }
        let mut direction = direction;
        let mut next = position + direction;
        if next < 0 || next > max {
            direction = -direction;
            next = (position + direction).clamp(0, max);
        }
        (next, direction)
    }

    fn advance(&mut self) -> bool {
        if self.stop {
            return false;
        }
        self.ticks += 1;
        if self.ticks < MAX_SPEED + 1 - self.speed.clamp(1, MAX_SPEED) {
            return false;
        }
        self.ticks = 0;
        let room = self.inner_size();
        let (x, dx) = Self::step_axis(self.position.x, self.direction.x, self.size.width, room.width);
        let (y, dy) = Self::step_axis(self.position.y, self.direction.y, self.size.height, room.height);
        self.direction = Point::new(dx, dy);
        let moved = x != self.position.x || y != self.position.y;
        self.position = Point::new(x, y);
        moved
    }
}

#[CustomControl(overwrite = OnPaint)]
struct BallCanvas {
    scene: Scene,
}

impl BallCanvas {
    fn new(scene: Scene) -> Self {
        Self {
            base: ControlBase::new(layout!("d:f"), true),
            scene,
        }
    }

    fn set_scene(&mut self, scene: Scene) {
        self.scene = scene;
    }
}

impl OnPaint for BallCanvas {
    fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
        let s = &self.scene;
        let size = self.size();
        surface.clear(Character::new(s.background_char, s.background_fore, s.background_back, CharFlags::None));
        let walls = Rect::with_point_and_size(Point::new(0, 0), size);
        match s.wall_char {
            Some(c) => {
                let ch = Character::new(c, s.wall_fore, s.wall_back, CharFlags::None);
                surface.fill_horizontal_line_with_size(0, 0, size.width, ch);
                surface.fill_horizontal_line_with_size(0, size.height as i32 - 1, size.width, ch);
                surface.fill_vertical_line_with_size(0, 0, size.height, ch);
                surface.fill_vertical_line_with_size(size.width as i32 - 1, 0, size.height, ch);
            }
            None => surface.draw_rect(walls, LineType::Double, CharAttribute::with_color(s.wall_fore, s.wall_back)),
        }
        let ball = Rect::with_point_and_size(Point::new(s.position.x + 1, s.position.y + 1), s.size);
        surface.fill_rect(ball, Character::new(s.ball_char, s.ball_fore, s.ball_back, CharFlags::None));
        if let Some(line_type) = s.ball_border {
            if s.size.width >= 2 && s.size.height >= 2 {
                surface.draw_rect(ball, line_type, CharAttribute::with_color(s.ball_fore, s.ball_back));
            }
        }
    }
}

#[Window(events = PropertyGridEvents + TimerEvents)]
struct BallWindow {
    settings: BallSettings,
    canvas: Handle<BallCanvas>,
    grid: Handle<PropertyGrid>,
}

impl BallWindow {
    fn new() -> Self {
        let mut w = Self {
            base: window!("'Bouncing ball',d:f,flags:Sizeable"),
            settings: BallSettings::new(),
            canvas: Handle::None,
            grid: Handle::None,
        };
        let mut splitter = vsplitter!("d:f,pos:60%,min-right-width:36");
        w.canvas = splitter.add(vsplitter::Panel::Left, BallCanvas::new(w.settings.scene()));
        let mut grid = propertygrid!("d:f,flags:ScrollBars+SearchBar");
        grid.set_object(&w.settings);
        w.grid = splitter.add(vsplitter::Panel::Right, grid);
        w.add(splitter);
        if let Some(timer) = w.timer() {
            timer.start(TICK);
        }
        w
    }

    fn sync_canvas(&mut self) {
        let scene = self.settings.scene();
        let canvas = self.canvas;
        if let Some(c) = self.control_mut(canvas) {
            c.set_scene(scene);
        }
    }

    fn update_property(&mut self, id: PropertyId) {
        Window::update_control_with(self.grid, &mut self.settings, |grid, object| grid.update_property(id, object));
    }

    fn sync_background_size(&mut self) {
        let canvas = self.canvas;
        let Some(size) = self.control(canvas).map(|c| c.size()) else {
            return;
        };
        if size != self.settings.background_size {
            self.settings.background_size = size;
            self.update_property(BallSettings::BACKGROUND_SIZE);
        }
    }
}

impl TimerEvents for BallWindow {
    fn on_update(&mut self, _ticks: u64) -> EventProcessStatus {
        self.sync_background_size();
        if self.settings.advance() {
            self.sync_canvas();
            self.update_property(BallSettings::POSITION);
        }
        EventProcessStatus::Processed
    }
}

impl PropertyGridEvents for BallWindow {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut self.settings, |grid, object| grid.apply_change(id, object));
        self.sync_canvas();
        EventProcessStatus::Processed
    }

    fn on_property_update_error(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId, error: &str) -> EventProcessStatus {
        dialogs::error("Invalid value", error);
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(BallWindow::new).run()
}
