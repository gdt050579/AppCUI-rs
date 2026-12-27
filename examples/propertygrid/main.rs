use appcui::prelude::*;
use appcui::ui::propertygrid::{Properties, PropertyDescriptor, PropertyId, PropertyKind, PropertyValue, PropertyValueBuilder, ValueRef};

const BORDER_TYPES: &[&str] = &[
    "None", "Single", "Double", "Thick", "Rounded", "Dashed", "Dotted", "Ascii", "Border", "Window", "Shadow", "Raised", "Sunken",
];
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
const LOOPING: PropertyId = PropertyId::new(13);
const BOUNDS: PropertyId = PropertyId::new(14);
const QUALITY: PropertyId = PropertyId::new(15);

const ANIMATION_METADATA_PROPERTIES: &[PropertyDescriptor] = &[
    PropertyDescriptor::new(NAME, "General", "Name", PropertyKind::String, false),
    PropertyDescriptor::new(VERSION, "General", "Version", PropertyKind::String, true),
    PropertyDescriptor::new(VISIBLE, "General", "Visible", PropertyKind::Bool, false),
    PropertyDescriptor::new(LOOPING, "General", "Looping", PropertyKind::Bool, false),
    PropertyDescriptor::new(QUALITY, "General", "Quality", PropertyKind::Rating(5), false),
    PropertyDescriptor::new(START_KEY, "General", "Key for start", PropertyKind::Key, false).optional(),
    PropertyDescriptor::new(FRAMES, "General", "Frames", PropertyKind::Unsigned(FormatNumber::new(10)), false),
    PropertyDescriptor::new(POSITION, "Layout", "Position", PropertyKind::Point, false),
    PropertyDescriptor::new(SIZE, "Layout", "Size", PropertyKind::Size, false),
    PropertyDescriptor::new(BOUNDS, "Layout", "Bounds", PropertyKind::Rectangle, false),
    PropertyDescriptor::new(SCALE, "Layout", "Scale", PropertyKind::Float(FormatNumber::new(10).decimals(2)), false),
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
    looping: bool,
    quality: u8,
    start_key: Option<Key>,
    frames: u32,
    position: Point,
    size: Size,
    bounds: Rect,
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
            border_type: 1,
            text_style: 1,
        }
    }
}

impl Properties for AnimationMetadata {
    fn descriptors(&self) -> &'static [PropertyDescriptor] {
        ANIMATION_METADATA_PROPERTIES
    }

    fn get<'a>(&self, id: PropertyId, builder: PropertyValueBuilder<'a>) -> Option<PropertyValue<'a>> {
        Some(match id {
            NAME => builder.string(&self.name),
            VERSION => builder.string(&self.version),
            VISIBLE => builder.bool(self.visible),
            LOOPING => builder.bool(self.looping),
            QUALITY => builder.rating(self.quality),
            START_KEY => builder.optional_key(self.start_key),
            FRAMES => builder.unsigned(self.frames),
            POSITION => builder.point(self.position),
            SIZE => builder.size(self.size),
            BOUNDS => builder.rectangle(self.bounds),
            SCALE => builder.float(self.scale),
            FORE_COLOR => builder.color(self.fore_color),
            BACK_COLOR => builder.color(self.back_color),
            CHARACTER => builder.char(self.character),
            BORDER_TYPE => builder.enum_index(self.border_type),
            TEXT_STYLE => builder.flags(self.text_style),
            _ => return None,
        })
    }

    fn set(&mut self, id: PropertyId, value: PropertyValue<'_>) -> Result<(), String> {
        match (id, value.as_ref()) {
            (NAME, ValueRef::String(v)) => {
                self.name.clear();
                self.name.push_str(v);
            }
            (VISIBLE, ValueRef::Bool(v)) => self.visible = v,
            (LOOPING, ValueRef::Bool(v)) => self.looping = v,
            (QUALITY, ValueRef::Rating(v)) => self.quality = v,
            (START_KEY, ValueRef::Key(v)) => self.start_key = Some(v),
            (START_KEY, ValueRef::None) => self.start_key = None,
            (FRAMES, ValueRef::Unsigned(v)) if (1..=100).contains(&v) => self.frames = v as u32,
            (FRAMES, ValueRef::Unsigned(_)) => return Err(String::from("Frames must be between 1 and 100")),
            (POSITION, ValueRef::Point(v)) => self.position = v,
            (SIZE, ValueRef::Size(v)) => self.size = v,
            (BOUNDS, ValueRef::Rectangle(v)) => self.bounds = v,
            (SCALE, ValueRef::Float(v)) if v > 0.0 => self.scale = v,
            (SCALE, ValueRef::Float(_)) => return Err(String::from("Scale must be greater than 0")),
            (FORE_COLOR, ValueRef::Color(v)) => self.fore_color = v,
            (BACK_COLOR, ValueRef::Color(v)) => self.back_color = v,
            (CHARACTER, ValueRef::Char(v)) => self.character = v,
            (BORDER_TYPE, ValueRef::Enum(v)) if (v as usize) < BORDER_TYPES.len() => self.border_type = v,
            (TEXT_STYLE, ValueRef::Flags(v)) => self.text_style = v & ((1 << TEXT_STYLES.len()) - 1),
            _ => return Err(String::from("Invalid property or value")),
        }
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
        let result = Window::update_control_with(handle, &mut self.animation_metadata, |grid, object| grid.apply_change(id, object));
        if let Some(Err(message)) = result {
            dialogs::error("Invalid value", &message);
        }
        EventProcessStatus::Processed
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(PropertiesWindow::new).run()
 }
