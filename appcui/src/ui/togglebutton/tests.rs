use crate::prelude::*;

#[test]
fn check_keyboard_normal() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x142F4584D04C8610)
        Keyboard.Press(Tab)
        Screen.Paint('AB has focus')   
        Screen.Assert(0xC693EA917E95659C)
        Keyboard.Press(Tab)
        Screen.Paint('CD has focus')   
        Screen.Assert(0xE5E073DD34B95DAC)
        Keyboard.Press(Enter)
        Screen.Paint('CD is selected')   
        Screen.Assert(0xC5A22BCDE79CB224)
        Keyboard.Press(Tab)
        Screen.Paint('Back to the button')   
        Screen.Assert(0x4A798672ABE15E48)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:10");
        w.add(togglebutton!("text:AB,desc:'Push Me',x:2,y:2,w:2"));
        w.add(togglebutton!("CD,'Push Me',x:5,y:2,w:2"));
        w.add(button!("'Test',x:2,y:6,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_underlined() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x93A7E5D7693BF8D0)
        Keyboard.Press(Tab)
        Screen.Paint('AB has focus')   
        Screen.Assert(0xB94DD2BA100CE5C)
        Keyboard.Press(Tab)
        Screen.Paint('CD has focus')   
        Screen.Assert(0x69781B504B82B86C)
        Keyboard.Press(Enter)
        Screen.Paint('CD is selected')   
        Screen.Assert(0x282B46F06C7E118C)
        Keyboard.Press(Tab)
        Screen.Paint('Back to the button')   
        Screen.Assert(0x84C7AA7D2395DF10)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:10");
        w.add(togglebutton!("text:AB,desc:'Push Me',x:2,y:2,w:2,type:Underlined"));
        w.add(togglebutton!("CD,'Push Me',x:5,y:2,w:2,type:Underlined"));
        w.add(button!("'Test',x:2,y:6,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_hover_normal() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x142F4584D04C8610)
        Mouse.Move(19,3)
        Screen.Paint('Hover over AB')
        Screen.Assert(0xB0F4840FAB2A1BF2)
        Mouse.Move(22,3)
        Screen.Paint('Hover over CD')
        Screen.Assert(0xEF3CCBA28E4FB9BD)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:40,h:10");
        w.add(togglebutton!("text:AB,desc:'Push Me',x:2,y:2,w:2"));
        w.add(togglebutton!("CD,'Push Me',x:5,y:2,w:2"));
        w.add(button!("'Test',x:2,y:6,w:15"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events = ToggleButtonEvents, internal=true)]
    struct MyWin {
        info: Handle<Label>,
        but1: Handle<ToggleButton>,
        but2: Handle<ToggleButton>,
        but3: Handle<ToggleButton>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: Window::new("Win-1", layout!("a:c,w:47,h:7"), window::Flags::None),
                info: Handle::None,
                but1: Handle::None,
                but2: Handle::None,
                but3: Handle::None,
            };
            me.info = me.add(Label::new("<none>", layout!("x:0,y:0,w:35")));
            me.but1 = me.add(togglebutton!("<>,'Some button',x:1,y:3,w:2"));
            me.but2 = me.add(togglebutton!("(),'Some button 2',x:4,y:3,w:2"));
            let mut b3 = togglebutton!("Update,'Some button 2',x:10,y:3,w:8");
            b3.set_enabled(false);
            me.but3 = me.add(b3);
            me
        }
        fn set_info(&mut self, txt: &str) {
            let h_label = self.info;
            if let Some(label) = self.control_mut(h_label) {
                label.set_caption(txt);
            }
        }
    }
    impl ToggleButtonEvents for MyWin {
        fn on_selection_changed(&mut self, handle: Handle<ToggleButton>, selected: bool) -> EventProcessStatus {
            if handle == self.but1 {
                self.set_info(format!("Button <> was pressed -> {selected}").as_str());
            } else if handle == self.but2 {
                self.set_info(format!("Button () was pressed -> {selected}").as_str());
            }
            EventProcessStatus::Ignored
        }
    }


    let script = "
        { screen.visible = false }
        Screen.Paint('Button () has focus (default)')   
        Screen.Assert(0xB30105347DAB4CF8)   
        Keyboard.Press(Tab)
        Screen.Paint('Button <> has focus (default)') 
        Screen.Assert(0xA7AA3274BE5B67EC) 
        Keyboard.Press(Enter)
        Screen.Paint('Message: Button <> was pressed -> true')
        Screen.Assert(0x144E815C6F5EC959) 
        Mouse.Move(13,6)
        Screen.Paint('Button () is hovered')
        Screen.Assert(0xAE9B6DC41EF0E793) 
        Mouse.Click(13,6,left)
        Screen.Paint('Button () was pressed -> Button () was pressed -> true')
        Screen.Assert(0x7EA0CD4C1C6DF0AE)
        Mouse.Click(13,6,left)
        Screen.Paint('Button () was pressed -> Button () was pressed -> false')
        Screen.Assert(0x146C22653FBA0A06)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_events_single_selection() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.Initial State')   
        Screen.Assert(0x5F20CF032E36FB91)  
        Keyboard.Press(Enter)
        Screen.Paint('2. Update is selected (underlined)')   
        Screen.Assert(0xC3E317298CA63C61)  
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('3. <> is selected, () & {} are not, Update is still selected')   
        Screen.Assert(0xB1A37854E603B011)  
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('4. () is selected, <> & {} are not, Update is still selected')   
        Screen.Assert(0x8842F6BFD83CD8A5)  
        Keyboard.Press(Tab)
        Keyboard.Press(Space)
        Screen.Paint('5. {} is selected, () & <> are not, Update is still selected')   
        Screen.Assert(0xBEFCBDB7BF12FF5D)  
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f");
        w.add(togglebutton!("<>,'Some button',x:1,y:3,w:2, group: true, type: Underlined"));
        w.add(togglebutton!("(),'Some button 2',x:4,y:3,w:2, group: true, type: Underlined"));
        w.add(togglebutton!("'{}','Some button 3',x:7,y:3,w:2, single_selection: true, type: Underlined"));
        w.add(togglebutton!("'Update','Some button 4',x:30,y:3,w:6, type: Underlined"));
        w
    }).run().unwrap();
}