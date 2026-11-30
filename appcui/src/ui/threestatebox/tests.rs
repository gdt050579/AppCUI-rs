use crate::prelude::*;

#[test]
fn check_three_state_box_simple() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xD52344AB78EF21D2)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(ThreeStateBox::new(
            "Options",
            layout!("x:1,y:1,w:16,h:4"),
            threestatebox::State::Unchecked,
        ));
        w.add(ThreeStateBox::new(
            "Options",
            layout!("x:1,y:2,w:16,h:4"),
            threestatebox::State::Checked,
        ));
        w.add(ThreeStateBox::new(
            "Options",
            layout!("x:1,y:3,w:16,h:4"),
            threestatebox::State::Unknown,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_three_state_box_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xC4D48739A6B596DE)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(threestatebox!("Options,x:1,y:1,w:16,h:4,state=unchecked"));
        w.add(threestatebox!("Options,x:1,y:2,w:16,h:4,state=checked"));
        w.add(threestatebox!("Options,x:1,y:3,w:16,h:4,state=unknown"));
        w.add(threestatebox!("Options,x:1,y:4,w:16,h:4"));
        w
    }).run().unwrap();
}


#[test]
fn check_three_state_box_events() {
    #[Window(events=ThreeStateBoxEvents,internal=true)]
    struct MyWindow {
        ts: Handle<ThreeStateBox>,
        lb: Handle<Label>,
    }
impl MyWindow {
    fn new() -> MyWindow {
        let mut w = MyWindow{
            base:window!("title,a:c,w:40,h:8"),
            ts: Handle::None,
            lb:Handle::None,
        };
        w.lb = w.add(label!("xyz,x:1,y:1,w:30"));
        w.ts = w.add(ThreeStateBox::new("smth", layout!("x:1,y:2,w:30"), threestatebox::State::Unknown));
        w
    }
}

impl ThreeStateBoxEvents for MyWindow {
    fn on_status_changed(&mut self, _handle: Handle<ThreeStateBox>, state: threestatebox::State) -> EventProcessStatus {
        let s = match state {
            threestatebox::State::Checked => "check",
            threestatebox::State::Unchecked => "uncheck",
            threestatebox::State::Unknown => "unknown",
        };
        let h = self.lb;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(s);
        }

        EventProcessStatus::Processed
    }
}
    let script = "
        { screen.visible = false }
        Screen.Paint('InitialState (unknown)')   
        Screen.Assert(0x8EAE904E2D1BDB2D)
        Keyboard.Press(Enter)
        Screen.Paint('Should be checked')   
        Screen.Assert(0x1E3C577A71C4F2C7)
        Keyboard.Press(Space)
        Screen.Paint('Should be unchecked')  
        Screen.Assert(0xABB26831C7D2F752) 
        Mouse.Click(23,5,left)
        Screen.Paint('Should be unknown')  
        Screen.Assert(0x271B06247758B2FA) 
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(MyWindow::new).run().unwrap();
}

#[test]
fn check_methods() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x3FA2ED544BE2898A)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        let mut t = threestatebox!("Options,x:1,y:1,w:16,h:4,state=unchecked");
        assert_eq!(t.caption(),"Options");
        assert_eq!(t.state(),threestatebox::State::Unchecked);
        t.set_caption("New caption");
        assert_eq!(t.caption(),"New caption");
        t.set_state(threestatebox::State::Unknown);
        assert_eq!(t.state(),threestatebox::State::Unknown);
        w.add(t);
        w
    }).run().unwrap();
}

#[test]
fn check_threestatebox_plusminus_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: PlusMinus')   
        Screen.Assert(0xFB01E18C872A6FAC)  
        Cursor.Assert(7,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=PlusMinus,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=PlusMinus,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=PlusMinus,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=PlusMinus,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=PlusMinus,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=PlusMinus,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}


#[test]
fn check_threestatebox_ascii_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: Ascii')   
        Screen.Assert(0xD0B1AF4745F5E714)  
        Cursor.Assert(8,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Ascii,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=Ascii,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Ascii,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Ascii,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=Ascii,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=Ascii,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_threestatebox_checkbox_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: Checkbox')   
        Screen.Assert(0x5E5E498E662812C4)  
        Cursor.Assert(7,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Checkbox,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=Checkbox,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Checkbox,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Checkbox,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=Checkbox,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=Checkbox,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_threestatebox_checkmark_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: Checkmark')   
        Screen.Assert(0xE0405A261573BF34)  
        Cursor.Assert(7,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=Checkmark,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=Checkmark,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=Checkmark,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=Checkmark,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=Checkmark,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=Checkmark,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_threestatebox_fill_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: FilledBox')   
        Screen.Assert(0x328C09CF38889778)  
        Cursor.Assert(7,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=FilledBox,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=FilledBox,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=FilledBox,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=FilledBox,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=FilledBox,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=FilledBox,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_threestatebox_yes_no_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Mode: YesNo')   
        Screen.Assert(0xB7778A06B2B9C2B4)  
        Cursor.Assert(8,7)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:50,h:10"), window::Flags::None);
        w.add(threestatebox!("'Option 1 (not-checked)',x:1,y:1,w:40,type=YesNo,state=Unchecked"));
        w.add(threestatebox!("'Option 2 (checked)',x:1,y:2,w:40,type=YesNo,state=Checked"));
        w.add(threestatebox!("'Option 3 (disabled and not-checked)',x:1,y:3,w:40,type=YesNo,state:Unchecked, enabled:false"));
        w.add(threestatebox!("'Option 4 (disabled and checked)',x:1,y:4,w:40,type=YesNo,state=Checked, enabled:false"));
        w.add(threestatebox!("'Option 5 (unknown)',x:1,y:5,w:40,type=YesNo,state=unknown"));
        w.add(threestatebox!("'Option 6 (disabled and unknown)',x:1,y:6,w:40,type=YesNo,state=unknown, enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_three_state_box_hot_key() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xC8C53061F55AA476)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(threestatebox!("&Options,x:1,y:1,w:16,h:4,state=unchecked"));
        w.add(threestatebox!("O&ptions,x:1,y:2,w:16,h:4,state=checked"));
        w.add(threestatebox!("Op&tions,x:1,y:3,w:16,h:4,state=unknown"));
        w.add(threestatebox!("Opt&ions,x:1,y:4,w:16,h:4"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_events() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xB6BB128869977206)   
        Mouse.Move(10,3)
        Screen.Paint('2. Mouse Over')   
        Screen.Assert(0x1DEC17777C0BBD81)
        Mouse.Move(0,0)   
        Screen.Paint('3. Mouse Exit')   
        Screen.Assert(0xB6BB128869977206)
        Keyboard.Press(F1)
        Screen.Paint('4. Nothing happens - the key is not processed')   
        Screen.Assert(0xB6BB128869977206)
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(threestatebox!("'&Options with a lot of text',x:1,y:1,w:16,h:4,state=unchecked"));
        w
    }).run().unwrap();
}