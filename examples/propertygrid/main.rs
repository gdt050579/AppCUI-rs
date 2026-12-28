use appcui::prelude::*;
use appcui::ui::propertygrid::PropertyId;
use EnumBitFlags::*;

#[derive(PropertyEnum, Copy, Clone, PartialEq, Eq)]
enum BorderType {
    None,
    Single,
    Double,
    Thick,
    Rounded,
    Dashed,
    Dotted,
    Ascii,
    Border,
    Window,
    Shadow,
    Raised,
    Sunken,
}

#[EnumBitFlags(bits = 8, property_flags = true)]
enum TextStyle {
    Bold = 1,
    Italic = 2,
    Underline = 4,
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct Point3D {
    x: i32,
    y: i32,
    z: i32,
}

#[derive(Properties)]
#[Property(name: "Area", group: "Layout", type: unsigned, get: area)]
struct AnimationMetadata {
    #[Property]
    name: String,
    #[Property(readonly)]
    version: String,
    #[Property(type: password)]
    password: String,
    #[Property(group: "Layout", type: custom, get: origin_text, set: set_origin_text)]
    origin: Point3D,
    #[Property]
    visible: bool,
    #[Property]
    looping: bool,
    #[Property(type: rating(5))]
    quality: u8,
    #[Property(name: "Key for start")]
    start_key: Option<Key>,
    #[Property(min: 1, max: 100)]
    frames: u32,
    #[Property(group: "Layout")]
    position: Point,
    #[Property(group: "Layout")]
    size: Size,
    #[Property(group: "Layout")]
    bounds: Rect,
    #[Property(group: "Layout", format(decimals: 2), set: set_scale)]
    scale: f64,
    #[Property(name: "Fore color", group: "Look & Feel")]
    fore_color: Color,
    #[Property(name: "Back color", group: "Look & Feel")]
    back_color: Color,
    #[Property(group: "Look & Feel")]
    character: char,
    #[Property(name: "Border type", group: "Look & Feel", type: enum)]
    border_type: BorderType,
    #[Property(name: "Text style", group: "Look & Feel", type: flags)]
    text_style: TextStyle,
}

impl AnimationMetadata {
    fn new() -> Self {
        Self {
            name: String::from("Dragoș"),
            version: String::from("1.2.3"),
            password: String::from("secret"),
            origin: Point3D { x: 10, y: -5, z: 3 },
            visible: true,
            looping: false,
            quality: 3,
            start_key: Some(Key::new(KeyCode::F1, KeyModifier::None)),
            frames: 8,
            position: Point::new(9, 8),
            size: Size::new(15, 5),
            bounds: Rect::with_point_and_size(Point::new(-2, 3), Size::new(40, 10)),
            scale: 1.5,
            fore_color: Color::Red,
            back_color: Color::Black,
            character: 'X',
            border_type: BorderType::Single,
            text_style: TextStyle::Bold,
        }
    }

    fn area(&self) -> u32 {
        self.size.width * self.size.height
    }

    fn origin_text(&self) -> String {
        format!("{}, {}, {}", self.origin.x, self.origin.y, self.origin.z)
    }

    fn set_origin_text(&mut self, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = text.split(',').map(|part| part.trim()).collect();
        if parts.len() != 3 {
            return Err(String::from("Origin must be: x, y, z"));
        }
        let parse = |part: &str| part.parse::<i32>().map_err(|_| format!("'{part}' is not a valid number"));
        self.origin = Point3D {
            x: parse(parts[0])?,
            y: parse(parts[1])?,
            z: parse(parts[2])?,
        };
        Ok(())
    }

    fn set_scale(&mut self, value: f64) -> Result<(), String> {
        if value <= 0.0 {
            return Err(String::from("Scale must be greater than 0"));
        }
        self.scale = value;
        Ok(())
    }
}

#[Window(events = PropertyGridEvents)]
struct PropertiesWindow {
    animation_metadata: AnimationMetadata,
}

impl PropertiesWindow {
    fn new() -> Self {
        let mut w = Self {
            base: Window::new("Properties", layout!("a:c,w:50,h:20"), window::Flags::Sizeable),
            animation_metadata: AnimationMetadata::new(),
        };
        let mut grid = PropertyGrid::new(layout!("d:f"), propertygrid::Flags::ScrollBars | propertygrid::Flags::SearchBar);
        grid.set_object(&w.animation_metadata);
        w.add(grid);
        w
    }
}

impl PropertyGridEvents for PropertiesWindow {
    fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: PropertyId) -> EventProcessStatus {
        let _ = Window::update_control_with(handle, &mut self.animation_metadata, |grid, object| grid.apply_change(id, object));
        EventProcessStatus::Processed
    }

    fn on_property_update_error(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId, error: &str) -> EventProcessStatus {
        dialogs::error("Invalid value", error);
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(PropertiesWindow::new).run()
 }
