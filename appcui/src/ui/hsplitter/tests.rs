use crate::prelude::*;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xEFFB94F1E8AA29ED)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:11,flags: Sizeable");
        let mut hs = HSplitter::new(0.5,layout!("d:f"),hsplitter::ResizeBehavior::PreserveAspectRatio, hsplitter::Flags::None);
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_create_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xEFFB94F1E8AA29ED)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:11,flags: Sizeable");
        let mut hs = hsplitter!("pos:50%,d:f");
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_movement() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('2. Top panel smaller by 1 (spliter at y:14)')   
        Screen.Assert(0x1B65D92441AE29EE)
        Keyboard.Press(Ctrl+Alt+Down)
        Screen.Paint('3. Back to original state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Keyboard.Press(Ctrl+Alt+Up,100)
        Screen.Paint('4. Top most (spliter at y:6)')   
        Screen.Assert(0xFD38E7685209A5EE)
        Keyboard.Press(Ctrl+Alt+Down,100)
        Screen.Paint('5. Bottom most (spliter at y:24)')   
        Screen.Assert(0x2FA69898CA587A1E)
        Keyboard.Press(Ctrl+Alt+Shift+Up)
        Screen.Paint('6. Top most (spliter at y:6)')   
        Screen.Assert(0xFD38E7685209A5EE)
        Keyboard.Press(Ctrl+Alt+Shift+Down)
        Screen.Paint('7. Bottom most (spliter at y:24)')   
        Screen.Assert(0x2FA69898CA587A1E)
    ";
    App::new().size(Size::new(60, 30)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:30,flags: Sizeable");
        let mut hs = HSplitter::new(14,layout!("d:f"),hsplitter::ResizeBehavior::PreserveAspectRatio, hsplitter::Flags::None);
        hs.set_min_height(hsplitter::Panel::Top, 5);
        hs.set_min_height(hsplitter::Panel::Bottom, 4);
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_movement_with_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('2. Top panel smaller by 1 (spliter at y:14)')   
        Screen.Assert(0x1B65D92441AE29EE)
        Keyboard.Press(Ctrl+Alt+Down)
        Screen.Paint('3. Back to original state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Keyboard.Press(Ctrl+Alt+Up,100)
        Screen.Paint('4. Top most (spliter at y:6)')   
        Screen.Assert(0xFD38E7685209A5EE)
        Keyboard.Press(Ctrl+Alt+Down,100)
        Screen.Paint('5. Bottom most (spliter at y:24)')   
        Screen.Assert(0x2FA69898CA587A1E)
        Keyboard.Press(Ctrl+Alt+Shift+Up)
        Screen.Paint('6. Top most (spliter at y:6)')   
        Screen.Assert(0xFD38E7685209A5EE)
        Keyboard.Press(Ctrl+Alt+Shift+Down)
        Screen.Paint('7. Bottom most (spliter at y:24)')   
        Screen.Assert(0x2FA69898CA587A1E)
    ";
    App::new().size(Size::new(60, 30)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:30,flags: Sizeable");
        let mut hs = hsplitter!("pos:14,d:f,mth:5,mbh:4");
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_buttons() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Mouse.Move(7,15)
        Screen.Paint('2. Hover over Up button')   
        Screen.Assert(0x14FD6D04583F4D18)
        Mouse.Move(8,15)
        Screen.Paint('3. Hover over Down button')   
        Screen.Assert(0xE36BC3FF8A484AFC)
        Mouse.Click(7,15,left)
        Screen.Paint('4. Top most (spliter at y:6)')   
        Screen.Assert(0xFD38E7685209A5EE)
        Mouse.Click(8,6,left)
        Screen.Paint('5. Bottom most (spliter at y:24)')   
        Screen.Assert(0x2FA69898CA587A1E)
    ";
    App::new().size(Size::new(60, 30)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:30,flags: Sizeable");
        let mut hs = HSplitter::new(14,layout!("d:f"),hsplitter::ResizeBehavior::PreserveAspectRatio, hsplitter::Flags::None);
        hs.set_min_height(hsplitter::Panel::Top, 5);
        hs.set_min_height(hsplitter::Panel::Bottom, 4);
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_drag() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:15)')   
        Screen.Assert(0xA9EBF9E5AF1C996E)
        Mouse.Move(10,15)
        Screen.Paint('2. Hover over splitter')   
        Screen.Assert(0xDD8DB62E8EE34896)
        Mouse.Press(10,15,left)
        Screen.Paint('3. Press mouse over the splitter')   
        Screen.Assert(0xEF2B96EADD67B66)
        Mouse.Move(10,11)
        Screen.Paint('4. Move splitter upper (spliter at y:11)')   
        Screen.Assert(0x7851C97E8F4CF2A6)
        Mouse.Move(10,0)
        Screen.Paint('5. Top most (spliter at y:6) and highligheed')   
        Screen.Assert(0x3E5331A6A833E486)
        Mouse.Move(10,15)
        Screen.Paint('6. Move to original position (spliter at y:15)')   
        Screen.Assert(0xEF2B96EADD67B66)
        Mouse.Move(10,55)
        Screen.Paint('7. Bottom Most (spliter at y:24)')   
        Screen.Assert(0x14CA40672CB2CAF6)
        Mouse.Move(10,17)
        Screen.Paint('8. Move to another pos (spliter at y:17)')   
        Screen.Assert(0x1C2EDF83228C0096)
        Mouse.Release(10,17,left)
        Screen.Paint('9. Same position (no selection, but highlighed) (spliter at y:17)')   
        Screen.Assert(0x63F99D1AAC4D3606)
        Mouse.Move(10,6)
        Screen.Paint('10. Same position (no selection, no highlighed) (spliter at y:17)')   
        Screen.Assert(0xC1C21089B42AE13E)
    ";
    App::new().size(Size::new(60, 30)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:30,flags: Sizeable");
        let mut hs = HSplitter::new(14,layout!("d:f"),hsplitter::ResizeBehavior::PreserveAspectRatio, hsplitter::Flags::None);
        hs.set_min_height(hsplitter::Panel::Top, 5);
        hs.set_min_height(hsplitter::Panel::Bottom, 4);
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preserve_aspect_ratio() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:9)')   
        Screen.Assert(0x86FBFACC75BE4F5D)
        Mouse.Drag(54,19,54,8)
        Screen.Paint('Same height (spliter at y:5)')   
        Screen.Assert(0x4944D9828A81B459)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:20,flags: Sizeable");
        w.add(hsplitter!("50%,d:f"));
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preserve_bottom_size() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:13) - bottom height = 5')   
        Screen.Assert(0x73FBA06DE697449D)
        Mouse.Drag(54,19,54,8)
        Screen.Paint('Same height (spliter at y:2) - bottom height = 5')   
        Screen.Assert(0x68B1E9E699BB2E9)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:20,flags: Sizeable");
        w.add(hsplitter!("75%,d:f,rb:PreserveBottomPanelSize"));
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preserve_top_size() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (spliter at y:5) - top height = 4')   
        Screen.Assert(0xB75D3BE3E241C5D)
        Mouse.Drag(54,19,54,8)
        Screen.Paint('Same height (spliter at y:5) - top height = 4')   
        Screen.Assert(0x8138F6FBC5169A49)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:20,flags: Sizeable");
        w.add(hsplitter!("25%,d:f,rb:PreserveTopPanelSize"));
        w
    }).run().unwrap();
}

#[test]
fn check_merge_borders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xC91D70C78B2CEABC)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:11,flags: Sizeable");
        let mut hs = HSplitter::new(0.5,layout!("d:f"),hsplitter::ResizeBehavior::PreserveAspectRatio, hsplitter::Flags::MergeBorders);
        hs.add(hsplitter::Panel::Top,panel!("Top,l:1,r:1,t:1,b:1"));
        hs.add(hsplitter::Panel::Bottom,panel!("Bottom,l:1,r:1,t:1,b:1"));
        w.add(hs);
        w
    }).run().unwrap();
}