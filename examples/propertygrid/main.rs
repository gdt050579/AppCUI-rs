use appcui::prelude::*;
use appcui::ui::propertygrid::{Properties, PropertyDescriptor, PropertyId, PropertyKind, Value};

const BORDER_TYPES: &[&str] = &["None", "Single", "Double", "Thick"];
const TEXT_STYLES: &[&str] = &["Bold", "Italic", "Underline"];

const NAME: PropertyId = PropertyId::new(0);
const VERSION: PropertyId = PropertyId::new(1);
const VISIBLE: PropertyId = PropertyId::new(2);
const START_KEY: PropertyId = PropertyId::new(3);
const FRAMES: PropertyId = PropertyId::new(4);
const POSITION: PropertyId = PropertyId::new(5);
const SIZE: PropertyId = PropertyId::new(6);
const SCALE: PropertyId = PropertyId::new(7);
const FORE_COLOR: PropertyId = PropertyId::new(8);
const BACK_COLOR: PropertyId = PropertyId::new(9);
const CHARACTER: PropertyId = PropertyId::new(10);
const BORDER_TYPE: PropertyId = PropertyId::new(11);
const TEXT_STYLE: PropertyId = PropertyId::new(12);

const ANIMATION_METADATA_PROPERTIES: &[PropertyDescriptor] = &[
    PropertyDescriptor::new(NAME, "General", "Name", PropertyKind::String, false),
    PropertyDescriptor::new(VERSION, "General", "Version", PropertyKind::String, true),
    PropertyDescriptor::new(VISIBLE, "General", "Visible", PropertyKind::Bool, false),
    PropertyDescriptor::new(START_KEY, "General", "Key for start", PropertyKind::Key, false),
    PropertyDescriptor::new(FRAMES, "General", "Frames", PropertyKind::Integer, false),
    PropertyDescriptor::new(POSITION, "Layout", "Position", PropertyKind::Point, false),
    PropertyDescriptor::new(SIZE, "Layout", "Size", PropertyKind::Size, false),
    PropertyDescriptor::new(SCALE, "Layout", "Scale", PropertyKind::Float, false),
    PropertyDescriptor::new(FORE_COLOR, "Look & Feel", "Fore color", PropertyKind::Color, false),
    PropertyDescriptor::new(BACK_COLOR, "Look & Feel", "Back color", PropertyKind::Color, false),
    PropertyDescriptor::new(CHARACTER, "Look & Feel", "Character", PropertyKind::Char, false),
    PropertyDescriptor::new(BORDER_TYPE, "Look & Feel", "Border type", PropertyKind::Enum(BORDER_TYPES), false),
    PropertyDescriptor::new(TEXT_STYLE, "Look & Feel", "Text style", PropertyKind::Flags(TEXT_STYLES), false),
];

struct AnimationMetadata {
    name: String,
    version: String,
    visible: bool,
    start_key: Key,
    frames: i32,
    position: Point,
    size: Size,
    scale: f64,
    fore_color: Color,
    back_color: Color,
    character: char,
    border_type: u32,
    text_style: u64,
}

impl AnimationMetadata {
    fn new() -> Self {
        Self {
            name: String::from("Dragoș"),
            version: String::from("1.2.3"),
            visible: true,
            start_key: Key::new(KeyCode::F1, KeyModifier::None),
            frames: 8,
            position: Point::new(9, 8),
            size: Size::new(15, 5),
            scale: 1.5,
            fore_color: Color::Red,
            back_color: Color::Black,
            character: 'X',
            border_type: 1,
            text_style: 1,
        }
    }
}

impl Properties for AnimationMetadata {
    fn descriptors(&self) -> &'static [PropertyDescriptor] {
        ANIMATION_METADATA_PROPERTIES
    }

    fn get(&self, id: PropertyId) -> Value {
        match id {
            NAME => Value::String(self.name.clone()),
            VERSION => Value::String(self.version.clone()),
            VISIBLE => Value::Bool(self.visible),
            START_KEY => Value::Key(self.start_key),
            FRAMES => Value::Integer(self.frames as i64),
            POSITION => Value::Point(self.position),
            SIZE => Value::Size(self.size),
            SCALE => Value::Float(self.scale),
            FORE_COLOR => Value::Color(self.fore_color),
            BACK_COLOR => Value::Color(self.back_color),
            CHARACTER => Value::Char(self.character),
            BORDER_TYPE => Value::Enum(self.border_type),
            TEXT_STYLE => Value::Flags(self.text_style),
            _ => Value::Custom("?".into()),
        }
    }

    fn set(&mut self, id: PropertyId, value: Value) -> Result<(), String> {
        match (id, value) {
            (NAME, Value::String(v)) => self.name = v,
            (VISIBLE, Value::Bool(v)) => self.visible = v,
            (START_KEY, Value::Key(v)) => self.start_key = v,
            (FRAMES, Value::Integer(v)) if (1..=100).contains(&v) => self.frames = v as i32,
            (FRAMES, Value::Integer(_)) => return Err(String::from("Frames must be between 1 and 100")),
            (POSITION, Value::Point(v)) => self.position = v,
            (SIZE, Value::Size(v)) => self.size = v,
            (SCALE, Value::Float(v)) if v > 0.0 => self.scale = v,
            (SCALE, Value::Float(_)) => return Err(String::from("Scale must be greater than 0")),
            (FORE_COLOR, Value::Color(v)) => self.fore_color = v,
            (BACK_COLOR, Value::Color(v)) => self.back_color = v,
            (CHARACTER, Value::Char(v)) => self.character = v,
            (BORDER_TYPE, Value::Enum(v)) if (v as usize) < BORDER_TYPES.len() => self.border_type = v,
            (TEXT_STYLE, Value::Flags(v)) => self.text_style = v & ((1 << TEXT_STYLES.len()) - 1),
            _ => return Err(String::from("Invalid property or value")),
        }
        Ok(())
    }
}

#[Window()]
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

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(PropertiesWindow::new).run()
 }
