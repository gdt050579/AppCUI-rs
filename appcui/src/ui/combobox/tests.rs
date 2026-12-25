use crate::prelude::*;

#[test]
fn check_empty_combobox() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xD3338F888B5B6D69)
        Keyboard.Press(Space)
        Screen.Paint('Opened')   
        Screen.Assert(0xB34B803556F629E9)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:7");
        let c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_show_description() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x6B9CEEE64BE5336A)
        Keyboard.Press(Space)
        Screen.Paint('Opened')   
        Screen.Assert(0x9B224EA337A5BDC6)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:60,h:7");
        let mut c = ComboBox::new(layout!("x:1,y:1,w:50"), combobox::Flags::ShowDescription);
        c.add_item(combobox::Item::new("Option 1", "(Description for option 1)"));
        c.add_item(combobox::Item::new("Option 2", "(Description for option 2)"));
        c.add_item(combobox::Item::new("Option 3", "(Description for option 3)"));
        c.add_item(combobox::Item::new("Option 4", "(Description for option 4)"));
        c.set_index(3);
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_macro_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xDFFF12815B314ED0)
        Keyboard.Press(Space)
        Screen.Paint('2nd opened (BMW selected)')   
        Screen.Assert(0x3E4501DFCFB4948A)
        Keyboard.Press(Space)
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('1st selected')   
        Screen.Assert(0xCD6CE57B63BBE3DD)
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('1st selected (Item-1)')   
        Screen.Assert(0x9D5F6C4A639F82FC)
    ";
    App::new().size(Size::new(40, 12)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:60,h:7");
        w.add(combobox!("x:1,y:1,w:30,items=['Item 1','Item 2','Item 3']"));
        w.add(combobox!("x:1,y:3,w:30,items=['Toyota','Dacia','BMW'],index:2"));
        w
    }).run().unwrap();
}

#[test]
fn check_open_unselected_combobox() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xD3338F888B5B6D69)
        Keyboard.Press(Space)
        Screen.Paint('Opened (nothing selected)')   
        Screen.Assert(0xB6B348402DAF8E22)
        Keyboard.Press(Space)
        Screen.Paint('closed (nothing selected)')   
        Screen.Assert(0xD3338F888B5B6D69)
        Keyboard.Press(Space)
        Screen.Paint('Opened (nothing selected)')   
        Screen.Assert(0xB6B348402DAF8E22)
        Keyboard.Press(Down)
        Screen.Paint('First item selected')   
        Screen.Assert(0xB28AF987ED8D20B0)
        Keyboard.Press(Down)
        Screen.Paint('Second item selected')   
        Screen.Assert(0x43E2E38DE5C81DC7)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:7");
        let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
        c.add("option 1");
        c.add("option 2");
        c.add("option 3");
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_select_item_from_unselected() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xD3338F888B5B6D69)
        Keyboard.Press(Space)
        Screen.Paint('Opened (nothing selected)')   
        Screen.Assert(0xB6B348402DAF8E22)
        Mouse.Click(10,5,left)
        Screen.Paint('Second item selected')   
        Screen.Assert(0x4A4D0C1E30FE00E4)        
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:7");
        let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
        c.add("option 1");
        c.add("option 2");
        c.add("option 3");
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_from_unselected() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xD3338F888B5B6D69)
        Mouse.Scroll(10,2,down,1)
        Screen.Paint('First item selected')   
        Screen.Assert(0x29C9EBFEA839A513)
        Mouse.Scroll(10,2,down,1)
        Screen.Paint('Second item selected')   
        Screen.Assert(0x4A4D0C1E30FE00E4)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:7");
        let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
        c.add("option 1");
        c.add("option 2");
        c.add("option 3");
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_clear_items_when_closed() {
    #[Window(events=CommandBarEvents,commands:A, internal:true)]
    struct MyWin {
        h: Handle<ComboBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Win,x:1,y:1,w:38,h:8"),
                h: Handle::None,
            };
            let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
            c.add("option 1");
            c.add("option 2");
            c.add("option 3");
            c.set_index(1);
            w.h = w.add(c);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Clear", mywin::Commands::A);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            if command_id == mywin::Commands::A {
                let h = self.h;
                if let Some(cb) = self.control_mut(h) {
                    cb.clear();
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (option 2)')   
        Screen.Assert(0x677F305E06C6CC2A)
        Keyboard.Press(F1)
        Screen.Paint('Items are clear')   
        Screen.Assert(0xA48FE4D6600B53E3)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_clear_items_when_opened() {
    #[Window(events=CommandBarEvents,commands:A, internal:true)]
    struct MyWin {
        h: Handle<ComboBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Win,x:1,y:1,w:38,h:8"),
                h: Handle::None,
            };
            let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
            c.add("option 1");
            c.add("option 2");
            c.add("option 3");
            c.set_index(1);
            w.h = w.add(c);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Clear", mywin::Commands::A);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            if command_id == mywin::Commands::A {
                let h = self.h;
                if let Some(cb) = self.control_mut(h) {
                    cb.clear();
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state (option 2)')   
        Screen.Assert(0x677F305E06C6CC2A)
        Keyboard.Press(Space)
        Screen.Paint('Opened')
        Screen.Assert(0xDCB81C344C555A2D)
        Keyboard.Press(F1)
        Screen.Paint('Items are clear (larger)')   
        Screen.Assert(0x3A0D2563A2353DAB)
        Keyboard.Press(Space)
        Screen.Paint('Items are clear (closed)')   
        Screen.Assert(0xA48FE4D6600B53E3)
        Keyboard.Press(Space)
        Screen.Paint('Items are clear (opened and smaller)')   
        Screen.Assert(0x7D591AE22C8A7DFB)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_complex_behavior() {
    #[Window(events = ComboBoxEvents+CommandBarEvents, commands: Add+Clear, internal: true)]
    struct MyWin {
        h: Handle<ComboBox>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("x:1,y:1,w:30,h:6,caption:Win"),
                h: Handle::None,
            };
            w.h = w.add(ComboBox::new(layout!("x:1,y:1,w:26"), combobox::Flags::None));
            w
        }
    }
    impl ComboBoxEvents for MyWin {
        fn on_selection_changed(&mut self, handle: Handle<ComboBox>) -> EventProcessStatus {
            let title = if let Some(cb) = self.control_mut(handle) {
                if let Some(item) = cb.selected_item() {
                    item.value().to_string()
                } else {
                    String::from("[None]")
                }
            } else {
                String::from("?")
            };
            self.set_title(&title);
            EventProcessStatus::Processed
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Add", mywin::Commands::Add);
            commandbar.set(key!("F2"), "Clear", mywin::Commands::Clear);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let handle = self.h;
            if let Some(cb) = self.control_mut(handle) {
                match command_id {
                    mywin::Commands::Add => {
                        let s = format!("Option {}", cb.count() + 1);
                        cb.add(&s);
                    }
                    mywin::Commands::Clear => {
                        cb.clear();
                    }
                }
            }
        }
    }

    let script = "
            { screen.visible = false }
            Screen.Paint('Initial state')
            Screen.Assert(0xEF14CE41B51A027A)
            Mouse.Move(27,3)
            Mouse.Press(27,3,left)
            Screen.Paint('State_7')
            Screen.Assert(0x24f37694ee4cea2)
            Mouse.Release(27,3,left)
            Mouse.Move(27,2)
            Mouse.Press(27,2,left)
            Screen.Paint('State_8')
            Screen.Assert(0x98d4aa04e3bb5506)
            Mouse.Release(27,2,left)
            Screen.Paint('State_9')
            Screen.Assert(0xef14ce41b51a027a)
            Mouse.Move(4,19)
            Screen.Paint('State_10')
            Screen.Assert(0xd978c3b8b53dd98a)
            Mouse.Move(3,19)
            Mouse.Press(3,19,left)
            Screen.Paint('State_11')
            Screen.Assert(0x32a7a8079d00b3e2)
            Mouse.Release(3,19,left)
            Screen.Paint('State_12')
            Screen.Assert(0xd978c3b8b53dd98a)
            Mouse.Press(3,19,left)
            Screen.Paint('State_13')
            Screen.Assert(0x32a7a8079d00b3e2)
            Mouse.Release(3,19,left)            
            Screen.Paint('State_14')
            Screen.Assert(0xd978c3b8b53dd98a)
            Mouse.Move(27,3)
            Screen.Paint('State_15')
            Screen.Assert(0xef14ce41b51a027a)
            Mouse.Press(27,3,left)
            Screen.Paint('State_16')
            Screen.Assert(0x4862e7f64490578d)
            Mouse.Release(27,3,left)
            Mouse.Move(21,5)
            Screen.Paint('State_17')
            Screen.Assert(0x47cfa8393abbe4cd)
            Mouse.Move(17,6)
            Screen.Paint('State_18')
            Screen.Assert(0x365daeb90efe297d)
            Mouse.Move(14,6)
            Mouse.Press(14,6,left)
            Screen.Paint('State_19')
            Screen.Assert(0xb7cfa3c4c6bc1bd)
            Mouse.Release(14,6,left)
            Keyboard.Press(F1,3)
            Keyboard.Press(Space)
            Screen.Paint('State_20')
            Screen.Assert(0x88d92072819f686f)
            Keyboard.Press(Left,3)
            Keyboard.Press(Down)
            Screen.Paint('State_21')
            Screen.Assert(0x17abf7f60725e53f)
            Keyboard.Press(Down)
            Screen.Paint('State_22')
            Screen.Assert(0xe4fbc1f9aeb2ad7)
            Keyboard.Press(Enter)
            Screen.Paint('State_23')
            Screen.Assert(0x57a60816885fc225)
            Keyboard.Press(F1)
            Keyboard.Press(Space)
            Screen.Paint('State_24')
            Screen.Assert(0xba979690bf150b9e)
            Keyboard.Press(F2)
            Screen.Paint('State_25')
            Screen.Assert(0x847a0a45181eaada)
            Keyboard.Press(Up)
            Keyboard.Press(M)
            Keyboard.Press(Up)
            Keyboard.Press(Down)
            Keyboard.Press(Space)
            Screen.Paint('State_26')
            Screen.Assert(0xce9427b743a13f4e)
            Keyboard.Press(Space)
            Screen.Paint('State_27')
            Screen.Assert(0x809b4661c1e058c6)
            Keyboard.Press(Space)
            Screen.Paint('State_28')
            Screen.Assert(0xce9427b743a13f4e)
            Keyboard.Press(F1,2)
            Keyboard.Press(Space)
            Screen.Paint('State_29')
            Screen.Assert(0x38e5395a8c33a931)
            Keyboard.Press(Down)
            Screen.Paint('State_30')
            Screen.Assert(0x870199ddc880e2a)
            Keyboard.Press(Down)
            Screen.Paint('State_31')
            Screen.Assert(0x976f560bd889d68a)
            Keyboard.Press(Enter)
            Screen.Paint('State_32')
            Screen.Assert(0xb7cfa3c4c6bc1bd)
            Keyboard.Press(F2)
            Screen.Paint('State_33')
            Screen.Assert(0xfb5994be8d656874)
            Keyboard.Press(Space)
            Screen.Paint('State_34')
            Screen.Assert(0x9a27eb95c77d169c)
            Keyboard.Press(Space)
            Screen.Paint('State_35')
            Screen.Assert(0xfb5994be8d656874)
            Keyboard.Press(F1,8)
            Keyboard.Press(Space)
            Screen.Paint('State_36')
            Screen.Assert(0x993ffc50ddb79434)
            Keyboard.Press(Down)
            Screen.Paint('State_37')
            Screen.Assert(0xf33a5205ffde9dbd)
            Keyboard.Press(Down)
            Screen.Paint('State_38')
            Screen.Assert(0xc3ddebebbdfc8d1d)
            Keyboard.Press(Down)
            Screen.Paint('State_39')
            Screen.Assert(0xd0064f9f78fe354d)
            Keyboard.Press(Down)
            Screen.Paint('State_40')
            Screen.Assert(0x872e0421927e63f5)
            Keyboard.Press(Down)
            Screen.Paint('State_41')
            Screen.Assert(0xbaecde2d61ea0175)
            Keyboard.Press(Down)
            Screen.Paint('State_42')
            Screen.Assert(0x39526f9c882c6e4d)
            Keyboard.Press(Down)
            Screen.Paint('State_43')
            Screen.Assert(0x30e17dcad167b695)
            Keyboard.Press(Down)
            Screen.Paint('State_44')
            Screen.Assert(0xe5a977411e9b259d)
            Keyboard.Press(Enter)
            Screen.Paint('State_45')
            Screen.Assert(0xc41002a96ff6939d)
            Keyboard.Press(Escape)
            Screen.Paint('State_46')
            Screen.Assert(0x2d11fcbd531710fd)
    ";

    App::new().size(Size::new(60, 20)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_value_and_try_value() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state with selected value')   
        Screen.Assert(0x25A5B9F75E16317D)
        Keyboard.Press(Down)
        Screen.Paint('Option 3 selected')   
        Screen.Assert(0xD5F489B17E3182B8)
        Keyboard.Press(Space)
        Keyboard.Press(Up,2)
        Keyboard.Press(Enter)
        Screen.Paint('Option 1 selected')   
        Screen.Assert(0xF6273124ADFC889A)
        Keyboard.Press(F1)
        Screen.Paint('No items, no selection')   
        Screen.Assert(0x64D6F4DC72C8C23A)
    ";
    
    #[Window(events=CommandBarEvents+ComboBoxEvents,commands:A, internal:true)]
    struct MyWin {
        combo_handle: Handle<ComboBox>,
        output_handle: Handle<Label>,
    }
    
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Win,x:1,y:1,w:38,h:10"),
                combo_handle: Handle::None,
                output_handle: Handle::None,
            };
            
            let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
            c.add("option 1");
            c.add("option 2");
            c.add("option 3");
            c.set_index(1); // Select "option 2" initially
            
            // Create a label to display values from value() and try_value()
            let l = Label::new("",layout!("x:1,y:3,w:36,h:4"));
            
            w.combo_handle = w.add(c);
            w.output_handle = w.add(l);
            
            // Update the label with initial values
            w.update_output_label();
            
            w
        }
        
        fn update_output_label(&mut self) {
            let h = self.combo_handle;
            let output_text = if let Some(combo) = self.control_mut(h) {
                let try_value_result = match combo.try_value() {
                    Some(value) => format!("try_value(): Some(\"{value}\")"),
                    None => "try_value(): None".to_string(),
                };
                
                let value_result = if combo.has_selection() {
                    format!("value(): \"{}\"", combo.value())
                } else {
                    "value(): would panic!".to_string()
                };
                
                format!("{value_result}\n{try_value_result}")
            } else {
                "Error: ComboBox not found".to_string()
            };
            
            let h = self.output_handle;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(&output_text);
            }
        }
    }
    
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Clear Items", mywin::Commands::A);
        }
        
        fn on_event(&mut self, command_id: mywin::Commands) {
            if command_id == mywin::Commands::A {
                let h = self.combo_handle;
                if let Some(cb) = self.control_mut(h) {
                    cb.clear();
                    self.update_output_label();
                }
            }
        }
    }
    
    impl ComboBoxEvents for MyWin {
        fn on_selection_changed(&mut self, _handle: Handle<ComboBox>) -> EventProcessStatus {
            self.update_output_label();
            EventProcessStatus::Processed
        }
    }
    
    App::new().size(Size::new(40, 12)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_selected_item_and_index() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state with option 2 selected')   
        Screen.Assert(0x7363825F4B6E3EB3)
        Keyboard.Press(Down)
        Screen.Paint('Option 3 selected')   
        Screen.Assert(0x8DFD8437672B64FC)
        Keyboard.Press(Space)
        Keyboard.Press(Up,2)
        Keyboard.Press(Enter)
        Screen.Paint('Option 1 selected')   
        Screen.Assert(0x294E16814CE44163)
        Keyboard.Press(F1)
        Screen.Paint('Modified option 1')   
        Screen.Assert(0xE3DA449FEC38F268)
        Keyboard.Press(F2)
        Screen.Paint('No items, no selection')   
        Screen.Assert(0xF61AF9C9E2DC1793)
    ";
    
    #[Window(events=CommandBarEvents+ComboBoxEvents,commands:A+B, internal:true)]
    struct MyWin {
        combo_handle: Handle<ComboBox>,
        output_handle: Handle<Label>,
    }
    
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Win,x:1,y:1,w:78,h:10"),
                combo_handle: Handle::None,
                output_handle: Handle::None,
            };
            
            let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::ShowDescription);
            c.add_item(combobox::Item::new("option 1", "first item"));
            c.add_item(combobox::Item::new("option 2", "second item"));
            c.add_item(combobox::Item::new("option 3", "third item"));
            c.set_index(1); // Select "option 2" initially
            
            // Create a label to display info about selected_item and index
            let l = Label::new("", layout!("x:1,y:3,w:76,h:5"));
            
            w.combo_handle = w.add(c);
            w.output_handle = w.add(l);
            
            // Update the label with initial values
            w.update_output_label();
            
            w
        }
        
        fn update_output_label(&mut self) {
            let h = self.combo_handle;
            let output_text = if let Some(combo) = self.control_mut(h) {
                let index = combo.index();
                
                let selected_item_result = match combo.selected_item() {
                    Some(item) => format!("selected_item(): Some({}, \"{}\")", item.value(), item.description()),
                    None => "selected_item(): None".to_string(),
                };
                
                let selected_item_mut_result = if combo.has_selection() {
                    "selected_item_mut(): Available"
                } else {
                    "selected_item_mut(): Would return None"
                };
                
                format!("index(): {index:?}\n{selected_item_result}\n{selected_item_mut_result}")
            } else {
                "Error: ComboBox not found".to_string()
            };
            
            let h = self.output_handle;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(&output_text);
            }
        }
        
        // Modify the selected item's description using selected_item_mut
        fn modify_selected_item(&mut self) {
            let h = self.combo_handle;
            if let Some(combo) = self.control_mut(h) {
                if let Some(item) = combo.selected_item_mut() {
                    // Modify the description of the selected item
                    item.set_description("MODIFIED description");
                    
                    // Also test setting the value
                    item.set_value(&format!("MODIFIED {}", item.value()));
                }
            }
            self.update_output_label();
        }
    }
    
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Modify Item", mywin::Commands::A);
            commandbar.set(key!("F2"), "Clear Items", mywin::Commands::B);
        }
        
        fn on_event(&mut self, command_id: mywin::Commands) {
            match command_id {
                mywin::Commands::A => self.modify_selected_item(),
                mywin::Commands::B => {
                    let h = self.combo_handle;
                    if let Some(cb) = self.control_mut(h) {
                        cb.clear();
                        self.update_output_label();
                    }
                }
            }
        }
    }
    
    impl ComboBoxEvents for MyWin {
        fn on_selection_changed(&mut self, _handle: Handle<ComboBox>) -> EventProcessStatus {
            self.update_output_label();
            EventProcessStatus::Processed
        }
    }
    
    App::new().size(Size::new(80, 12)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

fn run_mouse_wheel_script(script: &str, empty: bool) {
    App::new().size(Size::new(40, 10)).debug_script(script).window(move || {
        let mut w = window!("Title,x:0,y:0,w:40,h:7");
        let mut c = ComboBox::new(layout!("x:1,y:1,w:30"), combobox::Flags::None);
        if !empty {
            for item in ["First", "Second", "Third", "Fourth", "Fifth"] {
                c.add(item);
            }
            c.set_index(0);
        }
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_collapsed() {
    run_mouse_wheel_script("
        { screen.visible = false }
        Screen.Paint('initial')
        Screen.Assert(0x2577A5ECB65BA01B)
        Mouse.Scroll(10,2,down,1)
        Screen.Paint('second')
        Screen.Assert(0x4FD4FB381823A425)
        Mouse.Scroll(10,2,down,2)
        Screen.Paint('fourth')
        Screen.Assert(0xE0B8D8ED3BF77FA7)
        Mouse.Scroll(10,2,up,1)
        Screen.Paint('third')
        Screen.Assert(0xEB710AB62AB5A0F6)
    ", false);
}

#[test]
fn check_mouse_wheel_limits() {
    run_mouse_wheel_script("
        { screen.visible = false }
        Screen.Paint('initial')
        Screen.Assert(0x2577A5ECB65BA01B)
        Mouse.Scroll(10,2,up,10)
        Screen.Paint('first')
        Screen.Assert(0x2577A5ECB65BA01B)
        Mouse.Scroll(10,2,down,10)
        Screen.Paint('last')
        Screen.Assert(0x630A455E90E02E68)
        Mouse.Scroll(10,2,down,10)
        Screen.Paint('still last')
        Screen.Assert(0x630A455E90E02E68)
    ", false);
}

#[test]
fn check_mouse_wheel_expanded() {
    run_mouse_wheel_script("
        { screen.visible = false }
        Mouse.Click(10,2,left)
        Screen.Paint('expanded')
        Screen.Assert(0x5C05EAF0B3D4E05C)
        Mouse.Scroll(10,3,down,4)
        Screen.Paint('scrolled')
        Screen.Assert(0x793429B46FEA6B9E)
        Mouse.Scroll(10,3,up,2)
        Screen.Paint('scrolled back')
        Screen.Assert(0x4BDD6081A8F0AA94)
    ", false);
}

#[test]
fn check_mouse_wheel_empty() {
    run_mouse_wheel_script("
        { screen.visible = false }
        Screen.Paint('empty')
        Screen.Assert(0xD3338F888B5B6D69)
        Mouse.Scroll(10,2,down,3)
        Screen.Paint('still empty')
        Screen.Assert(0xD3338F888B5B6D69)
        Mouse.Click(10,2,left)
        Screen.Paint('expanded empty')
        Screen.Assert(0xB34B803556F629E9)
        Mouse.Scroll(10,3,up,3)
        Screen.Paint('still expanded empty')
        Screen.Assert(0xB34B803556F629E9)
    ", true);
}
