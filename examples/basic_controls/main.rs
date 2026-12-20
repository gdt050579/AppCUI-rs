use appcui::{prelude::*, ui::richtextfield::AttributeText};

struct MyObject {
    name: String,
    description: String,
    symbol: String,
}

impl MyObject {
    fn new(name: &str, description: &str, symbol: &str) -> MyObject {
        MyObject {
            name: name.to_string(),
            description: description.to_string(),
            symbol: symbol.to_string(),
        }
    }
}

impl DropDownListType for MyObject {
    fn name(&self) -> &str {
        &self.name
    }
    fn description(&self) -> &str {
        &self.description
    }
    fn symbol(&self) -> &str {
        &self.symbol
    }
}

#[derive(EnumSelector, Eq, PartialEq, Copy, Clone)]
enum Shape {
    #[VariantInfo(name = "Square", description = "a red square")]
    Square,

    #[VariantInfo(name = "Rectangle", description = "a green rectangle")]
    Rectangle,

    #[VariantInfo(name = "Triangle", description = "a blue triangle")]
    Triangle,

    #[VariantInfo(name = "Circle", description = "a white circle")]
    Circle,
}

#[CustomControl(overwrite = OnPaint)]
struct WindowBackground {}
impl WindowBackground {
    fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self {
            base: ControlBase::new(LayoutBuilder::new().x(x).y(y).width(w).height(h).build(), false),
        }
    }
}
impl OnPaint for WindowBackground {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        surface.clear(Character::with_attributes(' ', theme.window.normal));
    }
}

fn add_description(tab: &mut Tab, index: u32, desc: &str) {
    tab.add(index, vline!("r:30,t:0,b:0"));
    tab.add(index, Label::new(desc, layout!("x:99%,y:1,w:27,h:100%,p:tr")));
}

fn add_buttons(tab: &mut Tab, index: u32) {
    add_description(tab, index, "Buttons are controls that can be used to trigger a command when:\n- the user clicks on them\n- you have focus and you press Enter of Space\n- there is a hot key associated and the user pressed Alt+<HotKey>");
    tab.add(index, button!("'&Normal button',x: 1,y:1, w: 22"));
    tab.add(index, button!("'Inactive button',x: 1,y:4, w: 22, enable: false"));
    tab.add(index, button!("'&Flat button',x: 1,y:7, w: 22, type: Flat"));
    tab.add(index, button!("'&Raised button',x: 1,y:10, w: 22, type: Raised"));
    tab.add(index, button!("'&Border button',x: 24,y:1, w: 22, type: Border"));
    tab.add(index, button!("'&RoundBorder button',x: 24,y:4, w: 22, type: RoundBorder"));
    tab.add(index, button!("'&ThickBorder button',x: 24,y:7, w: 22, type: ThickBorder"));
}

fn add_checkboxes(tab: &mut Tab, index: u32) {
    macro_rules! add {
        ($x: expr, $y: expr, $type: expr, $name: expr) => {
            let mut p = Panel::with_type(
                $name,
                LayoutBuilder::new().x($x).y($y).width(20).height(9).build(),
                panel::Type::Window,
            );
            p.add(CheckBox::with_type(
                "Checked",
                LayoutBuilder::new().x(1).y(1).width(18).build(),
                true,
                $type,
            ));
            p.add(CheckBox::with_type(
                "Un-Checked",
                LayoutBuilder::new().x(1).y(2).width(18).build(),
                false,
                $type,
            ));
            let mut c = CheckBox::with_type("Inactive", LayoutBuilder::new().x(1).y(3).width(18).build(), false, $type);
            c.set_enabled(false);
            p.add(c);
            p.add(CheckBox::with_type(
                "Multi-Line\nText",
                LayoutBuilder::new().x(1).y(4).width(18).height(2).build(),
                false,
                $type,
            ));
            tab.add(index, p);
        };
    }
    add_description(
        tab,
        index,
        "Checkboxes are controls that have two states (checked or unchecked) - a reflection of a boolean value.",
    );
    add!(1, 1, checkbox::Type::Standard, "Standard");
    add!(22, 1, checkbox::Type::CheckBox, "CheckBoxes");
    add!(43, 1, checkbox::Type::CheckMark, "CheckMark");
    add!(1, 11, checkbox::Type::FilledBox, "Filled Box");
    let mut p = panel!("'Tri-State checkboxes',x:22,y:11,w:42,h:9, type: Window");
    p.add(threestatebox!("'Checked',x:1,y:1,w:18,state: checked"));
    p.add(threestatebox!("'Not-Checked',x:1,y:2,w:18,state: unchecked"));
    p.add(threestatebox!("'Unknown/Undefined state',x:1,y:3,w:18,state: unknown"));
    tab.add(index, p);
}

fn add_radioboxes(tab: &mut Tab, index: u32) {
    macro_rules! add {
        ($x: expr, $y: expr, $type: expr, $name: expr) => {
            let mut p = Panel::with_type(
                $name,
                LayoutBuilder::new().x($x).y($y).width(20).height(9).build(),
                panel::Type::Window,
            );
            p.add(RadioBox::with_type(
                "Checked",
                LayoutBuilder::new().x(1).y(1).width(18).build(),
                true,
                $type,
            ));
            p.add(RadioBox::with_type(
                "Un-Checked",
                LayoutBuilder::new().x(1).y(2).width(18).build(),
                false,
                $type,
            ));
            let mut c = RadioBox::with_type("Inactive", LayoutBuilder::new().x(1).y(3).width(18).build(), false, $type);
            c.set_enabled(false);
            p.add(c);
            p.add(RadioBox::with_type(
                "Multi-Line\nText",
                LayoutBuilder::new().x(1).y(4).width(18).height(2).build(),
                false,
                $type,
            ));
            tab.add(index, p);
        };
    }
    add_description(tab, index, "Radioboxes are controls that have two states (checked or unchecked) but unlike a checkbox they are used in groups where only one can be checked at a time.");
    add!(1, 1, radiobox::Type::Standard, "Standard");
    add!(22, 1, radiobox::Type::Circle, "Circular");
    add!(43, 1, radiobox::Type::Diamond, "Diamond");
}

fn add_selectors(tab: &mut Tab, index: u32) {
    add_description(
        tab,
        index,
        "Selctors are component that allows you to chose from multiple variants (such as colors, characters, list of options or numbers).",
    );
    tab.add(index, label!("'Combobox (drop-down)',x:1,y:1, w: 20"));
    let mut c = ComboBox::new(layout!("x:25,y:1,w:30"), combobox::Flags::ShowDescription);
    // data from https://en.wikipedia.org/wiki/Fastest_animals
    c.add_item(combobox::Item::new("Cheetah", "(120 km/h)"));
    c.add_item(combobox::Item::new("Swordfish", "(97 km/h)"));
    c.add_item(combobox::Item::new("Iguana", "(35 km/h)"));
    c.add_item(combobox::Item::new("Gazelle", "(81 km/h)"));
    c.add_item(combobox::Item::new("Lion", "(80 km/h)"));
    c.add_item(combobox::Item::new("Dog", "(60 km/h)"));
    c.add_item(combobox::Item::new("Zebra", "(56 km/h)"));
    tab.add(index, c);

    tab.add(index, label!("'Drop down list',x:1,y:3, w: 20"));
    let mut db = DropDownList::<MyObject>::with_symbol(1, layout!("x:25,y:3,w:30"), dropdownlist::Flags::ShowDescription);
    db.add(MyObject::new("Heart", "(symbol of love)", "♥"));
    db.add(MyObject::new("Spade", "(used in a deck of cards)", "♠"));
    tab.add(index, db);

    tab.add(index, label!("'Enum selector',x:1,y:5, w: 20"));
    tab.add(index, selector!("enum: Shape,x:25,y:5,w:30, flags: AllowNoneVariant"));

    tab.add(index, label!("'Color picker',x:1,y:7, w: 20"));
    tab.add(index, colorpicker!("Yellow,x:25,y:7,w:30"));

    tab.add(index, label!("'Character picker',x:1,y:9, w: 20"));
    tab.add(index, charpicker!("code=65,x:25,y:9,w:30,sets=[Ascii,Arrows,Emoticons,Shapes]"));

    tab.add(index, label!("'Date selector',x:1,y:11, w: 20"));
    tab.add(index, datepicker!("date:2025-09-09,x:25,y:11,w:30"));

    tab.add(index, label!("'Time selector',x:1,y:13, w: 20"));
    tab.add(index, timepicker!("time:'12:34:56',x:25,y:13,w:30, flags: Seconds"));

    tab.add(index, label!("'Numeric selector',x:1,y:15, w: 20"));
    tab.add(index, numericselector!("type:u32,value:5,min:1,max:100,x:25,y:15,w:30"));

    tab.add(index, label!("'Horizontal Slider',x:1,y:17, w: 20"));
    tab.add(
        index,
        hslider!("class: i32, min:0,max:100,step: 10,x:25,y:17,w:30, type: Ruler, flags: ShowValue"),
    );

    tab.add(index, label!("'Rating',x:1,y:19, w: 20"));
    tab.add(index, rating!("value:3,x:25,y:19,w:30, flags:Spaced, max: 5"));
}


fn rtf_parser(at: &mut AttributeText, _: &Theme) {
    // SELECT * FROM db WHERE name=100
    // 0123456789012345678901234567890
    at.set_range_attr(0, 6, charattr!("W,black")); // SELECT
    at.set_range_attr(7, 8, charattr!("gray,black")); // *
    at.set_range_attr(9, 13, charattr!("W,black")); // FROM
    at.set_range_attr(14, 16, charattr!("dg,black")); // DB
    at.set_range_attr(17, 22, charattr!("W,black")); // WHERE
    at.set_range_attr(23, 27, charattr!("aqua,black")); // NAME
    at.set_range_attr(27, 28, charattr!("gray,black")); // =
    at.set_range_attr(28, 31, charattr!("pink,black")); // 100
}
fn add_text(tab: &mut Tab, index: u32) {
    add_description(
        tab,
        index,
        "These controls allow you to insert text in different formats (regular, passwords, numbers, etc)",
    );
    tab.add(index, label!("'Text field',x:1,y:1, w: 20"));
    tab.add(index, textfield!("'This is a text',x:20,y:1,w:45"));
    tab.add(index, label!("'Rich text field',x:1,y:3, w: 20"));
    tab.add(index, richtextfield!("'SELECT * FROM db WHERE name=100',x:20,y:3,w:45, parser: rtf_parser, flags: KeepParserColors"));
    tab.add(index, label!("'Password field',x:1,y:5, w: 20"));
    tab.add(index, password!("pass:'1234',x:20,y:5,w:45"));
    tab.add(index, label!("'Key selector',x:1,y:7, w: 20"));
    tab.add(index, keyselector!("Ctrl+Alt+Shift+F1,x:20,y:7,w:45"));
    tab.add(index, label!("'Text Area\nEditor',x:1,y:9, w: 20, h:2"));
    let mut ta = textarea!("x:20,y:9,w:45,h:7,flags: ShowLineNumber");
    ta.set_text(
        r#"Multi line support:

[Different features]
- line numbers
- scrollbars
- cursor highlighting
    "#,
    );
    tab.add(index, ta);
}

fn add_containers(tab: &mut Tab, index: u32) {
    add_description(
        tab,
        index,
        "Containers are a set of special controls that contains other controls (allowing one to select how the other controls are aligned)",
    );
    tab.add(index, label!("'Panels',x:1,y:1, w: 10"));
    tab.add(index, panel!("'Border',x:15,y:1,w:15,h:3, type: Border"));
    tab.add(index, panel!("'Window',x:35,y:1,w:15,h:3, type: Window"));
    tab.add(index, panel!("'Sunken',x:55,y:1,w:15,h:3, type: Sunken"));

    tab.add(index, label!("'Tabs',x:1,y:5, w: 10"));
    tab.add(index, WindowBackground::new(15, 5, 22, 7));
    tab.add(index, tab!("x:16,y:6,w:20,h:5,tabs:[A,B,C], tw:3"));

    tab.add(index, label!("'Accordeon',x:1,y:14, w: 10"));
    tab.add(index, WindowBackground::new(15, 14, 22, 9));
    tab.add(index, accordion!("x:16,y:15,w:20,h:7, panels:[Panel-1,Panel-2,Panel-3]"));

    tab.add(index, label!("'Splitters (Vertical/Horizontal)',x:40,y:5, w: 30"));
    let mut p = panel!("x:40,y:6,w:30,h:17");
    let mut sh = hsplitter!("d:f,pos:75%, flags:MergeBorders");
    sh.add(hsplitter::Panel::Top, vsplitter!("d:f,pos:50%, flags:MergeBorders"));
    p.add(sh);
    tab.add(index, p);
}

#[MainWindow()]
struct MyWin {}
impl MyWin {
    fn new() -> Self {
        let mut w = Self { base: MainWindow::new() };
        let mut t = tab!("d:f, tabs:[Buttons,CheckBoxes,RadioBoxes,Selectors,Text,Containers], type: OnLeft");
        add_buttons(&mut t, 0);
        add_checkboxes(&mut t, 1);
        add_radioboxes(&mut t, 2);
        add_selectors(&mut t, 3);
        add_text(&mut t, 4);
        add_containers(&mut t, 5);
        w.add(t);
        w
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::main_window(MyWin::new).size(Size::new(120, 30)).run()
}
