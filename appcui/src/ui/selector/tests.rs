use crate::prelude::*;

use super::EnumSelector;

#[derive(Copy, Clone, Eq, PartialEq, EnumSelector)]
enum Options {
    A,
    B,
    C,
}

#[derive(Copy, Clone, Eq, PartialEq, EnumSelector)]
enum Cars {
    #[VariantInfo(description="list of cars :)")]
    Dacia,
    #[VariantInfo(description="list of cars :)")]
    Toyota,
    #[VariantInfo(description="list of cars :)", name: "BMW")]
    Bmw,
    #[VariantInfo(description="list of cars :)")]
    Mazda,
    #[VariantInfo(description="list of cars :)")]
    Mercedes,
    #[VariantInfo(description="list of cars :)")]
    Ford,
    #[VariantInfo(description="list of cars :)")]
    Ferrari,
    #[VariantInfo(description="list of cars :)")]
    Lamborghini,
    #[VariantInfo(description="list of cars :)")]
    Skoda,
    #[VariantInfo(description="list of cars :)")]
    Renault,
}

#[test]
fn check_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x8E402A80F606DBF1)
        Keyboard.Press(Up)
        Screen.Paint('B si C (focus on second)')   
        Screen.Assert(0xEB02B5C40538168)
        Keyboard.Press(Up,4)
        Screen.Paint('B si A (focus on second)')   
        Screen.Assert(0xF7DF3DA7C92F6506)
        Keyboard.Press(Down,4)
        Screen.Paint('B si None (focus on second)')   
        Screen.Assert(0x8E402A80F606DBF1)
        Keyboard.Press(Tab)
        Screen.Paint('B si None (focus on first)')   
        Screen.Assert(0x4C0C850934401A61)
        Keyboard.Press(Up)
        Screen.Paint('A si None (focus on first)')   
        Screen.Assert(0xBDA211EA6A9555A2)
        Keyboard.Press(Up)
        Screen.Paint('A si None (focus on first) - nothing changes')   
        Screen.Assert(0xBDA211EA6A9555A2)
        Keyboard.Press(Down,4)
        Screen.Paint('C si None (focus on first)')   
        Screen.Assert(0xBC99794D98A96264)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:36,h:7");
        w.add(Selector::<Options>::new(
            Some(Options::B),
            layout!("x:1,y:1,w:10"),
            selector::Flags::None,
        ));
        w.add(Selector::<Options>::new(
            None,
            layout!("x:1,y:3,w:10"),
            selector::Flags::AllowNoneVariant,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x8E402A80F606DBF1)
        Keyboard.Press(Up)
        Screen.Paint('B si C (focus on second)')   
        Screen.Assert(0xEB02B5C40538168)
        Keyboard.Press(Up,4)
        Screen.Paint('B si A (focus on second)')   
        Screen.Assert(0xF7DF3DA7C92F6506)
        Keyboard.Press(Down,4)
        Screen.Paint('B si None (focus on second)')   
        Screen.Assert(0x8E402A80F606DBF1)
        Keyboard.Press(Tab)
        Screen.Paint('B si None (focus on first)')   
        Screen.Assert(0x4C0C850934401A61)
        Keyboard.Press(Up)
        Screen.Paint('A si None (focus on first)')   
        Screen.Assert(0xBDA211EA6A9555A2)
        Keyboard.Press(Up)
        Screen.Paint('A si None (focus on first) - nothing changes')   
        Screen.Assert(0xBDA211EA6A9555A2)
        Keyboard.Press(Down,4)
        Screen.Paint('C si None (focus on first)')   
        Screen.Assert(0xBC99794D98A96264)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:36,h:7");
        w.add(selector!("Options,value:B,x:1,y:1,w:10"));
        w.add(selector!("Options,x:1,y:3,w:10,flags: AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_expand_pack() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Ferari (focus), B (not-focus)')   
        Screen.Assert(0xEEC6C631F8745D86)
        Keyboard.Press(Tab)
        Screen.Paint('Ferari (not-focus), B (focus)')   
        Screen.Assert(0xFDB5C05259D5E41A)
        Keyboard.Press(Space)
        Screen.Paint('Ferari (not-focus), B (focus+expanded)')   
        Screen.Assert(0x1F5694B15DBA6047)
        Keyboard.Press(Down)
        Screen.Paint('Ferari (not-focus), C (focus+expanded)')   
        Screen.Assert(0x252F7D4697BB1DF)
        Keyboard.Press(Tab)
        // control C should be packed
        Screen.Paint('Ferari (focus), C (not-focus)')   
        Screen.Assert(0xDB04242D9F2D9B3)
        Keyboard.Press(Enter)
        Screen.Paint('Ferari (focus-expanded), C (not-focus)')   
        Screen.Assert(0xC9B87A3C51E97477)
        Keyboard.Press(Home)
        Screen.Paint('Dacia (focus-expanded), C (not-focus)')   
        Screen.Assert(0xC560A1D708693D8C)
        Keyboard.Press(Tab)
        // Control Dacia shoud be packed
        Screen.Paint('Dacia (not-focus), C (focus)')   
        Screen.Assert(0xE947715F06C97410)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:36,h:7");
        w.add(selector!("Options,value:B,x:1,y:1,w:20"));
        w.add(selector!("Cars,value:Ferrari,x:1,y:3,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_movement_keys_expand() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Space)
        Screen.Paint('Mazda,Mercedes,Ford,[Ferari]')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(Up)
        Screen.Paint('Mazda,Mercedes,[Ford],Ferari')   
        Screen.Assert(0x2B2EC2641591323B)
        Keyboard.Press(Up,2)
        Screen.Paint('[Mazda],Mercedes,Ford,Ferari')   
        Screen.Assert(0x6056BD2A0F71A6A3)
        Keyboard.Press(Up,2)
        Screen.Paint('[Toyota],BMW,Mazda,Mercedes')   
        Screen.Assert(0x7806AE51A75CF8FE)
        Keyboard.Press(Down,3)
        Screen.Paint('Toyota,BMW,Mazda,[Mercedes]')   
        Screen.Assert(0xC7E09CB60639C054)
        Keyboard.Press(Down)
        Screen.Paint('BMW,Mazda,Mercedes,[Ford]')   
        Screen.Assert(0x40729635B9A03C0E)
        Keyboard.Press(Home)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda')   
        Screen.Assert(0x668B915504B8FAAC)
        Keyboard.Press(Up)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda (nothing changes)')   
        Screen.Assert(0x668B915504B8FAAC)
        Keyboard.Press(End)
        Screen.Paint('Ferarri,Lamborghini,Skoda,[Renault]')   
        Screen.Assert(0x385754AAEE74FE3A)
        Keyboard.Press(Down)
        Screen.Paint('Ferarri,Lamborghini,Skoda,[Renault] (nothing changes)')   
        Screen.Assert(0x385754AAEE74FE3A)
        Keyboard.Press(Up,2)
        Screen.Paint('Ferarri,[Lamborghini],Skoda,Renault')   
        Screen.Assert(0xB22AD47B8725FAAD)
        Keyboard.Press(PageUp)
        Screen.Paint('[Mazda],Mercedes,Ford,Ferrar')   
        Screen.Assert(0x6056BD2A0F71A6A3)
        Keyboard.Press(PageUp)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda')   
        Screen.Assert(0x668B915504B8FAAC)
        Keyboard.Press(PageDown)
        Screen.Paint('Toyota,BMW,Mazda,[Mercedes]')   
        Screen.Assert(0xC7E09CB60639C054)
        Keyboard.Press(PageDown)
        Screen.Paint('Ford,Ferrari,Lamborghini,[Skoda]')   
        Screen.Assert(0x6FE834D546EB9957)
        Keyboard.Press(PageDown)
        Screen.Paint('Ferrari,Lamborghini,Skoda,[Renault]')   
        Screen.Assert(0x385754AAEE74FE3A)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_movement_keys_packed() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.Ferari')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(Up)
        Screen.Paint('2.Ford')   
        Screen.Assert(0xF6AF2FA25E408A22)
        Keyboard.Press(Up,2)
        Screen.Paint('3.Mazda')   
        Screen.Assert(0xD93C83FFFEE3151A)
        Keyboard.Press(Up,2)
        Screen.Paint('4.Toyota')   
        Screen.Assert(0x412BB7B9C2C736F1)
        Keyboard.Press(Down,3)
        Screen.Paint('5.Mercedes')   
        Screen.Assert(0x139A7D66A92482B3)
        Keyboard.Press(Down)
        Screen.Paint('6.Ford')   
        Screen.Assert(0xF6AF2FA25E408A22)
        Keyboard.Press(Home)
        Screen.Paint('7.Dacia')   
        Screen.Assert(0xF3BF1B9540CD5A5B)
        Keyboard.Press(Up)
        Screen.Paint('8.Dacia (nothing changes)')   
        Screen.Assert(0xF3BF1B9540CD5A5B)
        Keyboard.Press(End)
        Screen.Paint('9.Renault')   
        Screen.Assert(0x3FC6F7D52AD87990)
        Keyboard.Press(Down)
        Screen.Paint('10.Renault (nothing changes)')   
        Screen.Assert(0x3FC6F7D52AD87990)
        Keyboard.Press(Up,2)
        Screen.Paint('11.Lamborghini')   
        Screen.Assert(0xA441EC0C730FA1CF)
        Keyboard.Press(PageUp)
        // pack mode --> PageUp moves one element at time
        Screen.Paint('12.Ferrari')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(PageUp)
        Screen.Paint('13.Ford')   
        Screen.Assert(0xF6AF2FA25E408A22)
        Keyboard.Press(PageDown,2)
        // pack mode --> PageDown moves one element at time
        Screen.Paint('14.Lamborghini')   
        Screen.Assert(0xA441EC0C730FA1CF)
        Keyboard.Press(PageDown)
        Screen.Paint('15.Skoda')   
        Screen.Assert(0xD46BF7EA6F08B293)
        Keyboard.Press(PageDown,10)
        Screen.Paint('16.Renault')   
        Screen.Assert(0x3FC6F7D52AD87990)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_scroll_view() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Space)
        Screen.Paint('Mazda,Mercedes,Ford,[Ferari]')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('Mercedes,Ford,[Ferari],Lamborghini')   
        Screen.Assert(0xD56D26E736D7B5DC)
        Keyboard.Press(Ctrl+Down,2)
        Screen.Paint('[Ferari],Lamborghini,Skoda,Renault')   
        Screen.Assert(0x6650D85CD5812D3A)
        Keyboard.Press(Ctrl+Down,2)
        Screen.Paint('Ferari,Lamborghini,[Skoda],Renault')   
        Screen.Assert(0xC148E101DB80BD9)
        Keyboard.Press(Ctrl+Up)
        Screen.Paint('Ford,Ferari,Lamborghini,[Skoda]')   
        Screen.Assert(0x6FE834D546EB9957)
        Keyboard.Press(Ctrl+Up)
        Screen.Paint('Mercedes,Ford,Ferari,[Lamborghini]')   
        Screen.Assert(0x53D0DC3BE6A4E553)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_quick_search_expanded() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Space)
        Screen.Paint('Mazda,Mercedes,Ford,[Ferari]')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(M)
        Screen.Paint('[Mazda],Mercedes,Ford,Ferari')   
        Screen.Assert(0x6056BD2A0F71A6A3)
        Keyboard.Press(M)
        Screen.Paint('Mazda,[Mercedes],Ford,Ferari')   
        Screen.Assert(0xDD4C5FFCF03E4BD6)
        Keyboard.Press(M)
        Screen.Paint('[Mazda],Mercedes,Ford,Ferari')   
        Screen.Assert(0x6056BD2A0F71A6A3)
        Keyboard.Press(F)
        Screen.Paint('Mazda,Mercedes,[Ford],Ferari')   
        Screen.Assert(0x2B2EC2641591323B)
        Keyboard.Press(F)
        Screen.Paint('Mazda,Mercedes,Ford,[Ferari]')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(R)
        Screen.Paint('Ferari,Lamborghini,Skoda,[Renault]')   
        Screen.Assert(0x385754AAEE74FE3A)
        Keyboard.Press(D)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda')   
        Screen.Assert(0x668B915504B8FAAC)
        Keyboard.Press(X)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda - no car with `X`')   
        Screen.Assert(0x668B915504B8FAAC)

    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_quick_search_packed() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1.Ferari')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(M)
        Screen.Paint('2.Mazda')   
        Screen.Assert(0xD93C83FFFEE3151A)
        Keyboard.Press(M)
        Screen.Paint('3.Mercedes')   
        Screen.Assert(0x139A7D66A92482B3)
        Keyboard.Press(M)
        Screen.Paint('4.Mazda')   
        Screen.Assert(0xD93C83FFFEE3151A)
        Keyboard.Press(F)
        Screen.Paint('5.Ford')   
        Screen.Assert(0xF6AF2FA25E408A22)
        Keyboard.Press(F)
        Screen.Paint('6.Ferari')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(R)
        Screen.Paint('7.Renault')   
        Screen.Assert(0x3FC6F7D52AD87990)
        Keyboard.Press(D)
        Screen.Paint('8.Dacia')   
        Screen.Assert(0xF3BF1B9540CD5A5B)
        Keyboard.Press(X)
        Screen.Paint('9.Dacia - no car with `X`')   
        Screen.Assert(0xF3BF1B9540CD5A5B)

    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_escape_key() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(Enter)
        Screen.Paint('Expanded')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(Escape)
        Screen.Paint('Back to initial state')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(Escape)
        Screen.Paint('Now the window closes (empty desktop)')   
        Screen.Assert(0xAB06844D69595285)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events = SelectorEvents<Cars>,internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("x:1,y:1,w:30,h:8,caption:Win"),
            };
            w.add(selector!("enum:Cars,value:Renault,x:1,y:1,w:20,flags:AllowNoneVariant"));
            w
        }
    }
    impl SelectorEvents<Cars> for MyWin {
        fn on_selection_changed(&mut self, _: Handle<Selector<Cars>>, value: Option<Cars>) -> EventProcessStatus {
            if let Some(val) = value {
                self.set_title(val.name());
            } else {
                self.set_title("None");
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0x9881715A3EAA1684)
        Keyboard.Press(Up)
        Screen.Paint('Window title: Skoda')   
        Screen.Assert(0x11FDA2E612720F15)
        Keyboard.Press(Space)
        Screen.Paint('Window title: Skoda, expanded')   
        Screen.Assert(0xAFFC1660D08EBD8C)
        Keyboard.Press(Down)
        Screen.Paint('Window title: Renault, expanded')   
        Screen.Assert(0x152BB3E5C33E4764)
        Keyboard.Press(Down)
        Screen.Paint('Window title: None, expanded')   
        Screen.Assert(0x8077DD177D7FB53B)
        Keyboard.Press(Down,4)
        Screen.Paint('Window title: None, expanded (nothing changes)')   
        Screen.Assert(0x8077DD177D7FB53B)
        Keyboard.Press(Escape)
        Screen.Paint('Window title: None')   
        Screen.Assert(0xD99A74E9CD19C9BE)
        Keyboard.Press(Home)
        Screen.Paint('Window title: Dacia')   
        Screen.Assert(0xD22ED284CAF9BD9)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_none_value_scenario() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Keyboard.Press(Enter)
        Screen.Paint('Expanded')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Keyboard.Press(End)
        Screen.Paint('Lamborghini,Skoda,Renault,[None]')   
        Screen.Assert(0x3542CEA13D858F82)
        Keyboard.Press(Down,10)
        Screen.Paint('Lamborghini,Skoda,Renault,[None] (nothing changes)')   
        Screen.Assert(0x3542CEA13D858F82)
        Keyboard.Press(Up)
        Screen.Paint('Lamborghini,Skoda,[Renault],None')   
        Screen.Assert(0x136ABAE2F97FAC5D)
        Keyboard.Press(Escape)
        Screen.Paint('Renault')
        Screen.Assert(0x3FC6F7D52AD87990)
        Keyboard.Press(Down)
        Screen.Paint('None')
        Screen.Assert(0xA2FD5F80F94CD11B)        
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_up_down_buttons() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Mouse.Click(16,1,left)     
        Screen.Paint('Expanded (Mazda,Mercedes,Ford,[Ferrari])')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Mouse.Move(16,4)
        Screen.Paint('Hovered over Mercedes (Mazda,Mercedes,Ford,[Ferrari])')   
        Screen.Assert(0xF4C3E1C47C2FFB45)
        Mouse.Move(17,2)
        Screen.Paint('Hovered over Up Button (Mazda,Mercedes,Ford,[Ferrari])')   
        Screen.Assert(0x19079C5374C7B9FD)
        Mouse.Press(16,2,left)
        Screen.Paint('Pressed Up Button (Mazda,Mercedes,[Ford],Ferrari)')   
        Screen.Assert(0x59696BB058528C5F)
        Mouse.Release(16,2,left)
        Screen.Paint('Release Up Button (Mazda,Mercedes,[Ford],Ferrari)')   
        Screen.Assert(0x258A40181DFDFE03)
        Mouse.Click(16,2,left)
        Mouse.Click(17,2,left)
        Mouse.Click(18,2,left)
        Screen.Paint('Now ([BMW],Mazda,Mercedes,Ford)')   
        Screen.Assert(0x5ACB598F5ECEC9D9)
        Mouse.Click(17,2,left)
        Screen.Paint('Now ([Toyota],BMW,Mazda,Mercedes)')   
        Screen.Assert(0x8ADAE9B5E15D42A6)
        Mouse.Click(17,2,left)
        Screen.Paint('Up button inactive ([Dacia],Toyota,BMW,Mazda)')   
        Screen.Assert(0x668B915504B8FAAC)
        Mouse.Click(17,2,left)
        Screen.Paint('Up button inactive ([Dacia],Toyota,BMW,Mazda) - nothing changes')   
        Screen.Assert(0x668B915504B8FAAC)
        Keyboard.Press(PageDown,2)
        Screen.Paint('Ford,Ferrari,Lamborghini,[Skoda]')   
        Screen.Assert(0x6FE834D546EB9957)
        Mouse.Click(17,7,left)
        Screen.Paint('Ferrari,Lamborghini,Skoda,[Renault]')   
        Screen.Assert(0xC6C48AF71E8F54DA)
        Mouse.Click(17,7,left)
        Screen.Paint('DownButton inactive - Lamborghini,Skoda,Renault,[None]')   
        Screen.Assert(0x3542CEA13D858F82)
        Mouse.Click(17,7,left)
        Screen.Paint('DownButton inactive - Lamborghini,Skoda,Renault,[None] - nothing changes')   
        Screen.Assert(0x3542CEA13D858F82)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_click() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Mouse.Click(16,1,left)     
        Screen.Paint('Expanded (Mazda,Mercedes,Ford,[Ferrari])')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Mouse.Click(16,3,left)
        Screen.Paint('Packed -> [Mazda],Mercedes,Ford,Ferrari)')   
        Screen.Assert(0xD93C83FFFEE3151A)
        Mouse.Click(16,1,left)
        Screen.Paint('Expanded -> [Mazda],Mercedes,Ford,Ferrari)')   
        Screen.Assert(0x6056BD2A0F71A6A3)
        Mouse.Move(16,4)
        Screen.Paint('Hovered over Mercedes -> [Mazda],Mercedes,Ford,Ferrari)')   
        Screen.Assert(0x1F679526B9D9C0B3)
        Mouse.Click(16,4,left)
        Screen.Paint('Packed -> Mazda,[Mercedes],Ford,Ferrari)')   
        Screen.Assert(0x139A7D66A92482B3)
        Mouse.Click(30,1,left)
        Screen.Paint('Expanded -> Mazda,[Mercedes],Ford,Ferrari)')   
        Screen.Assert(0xDD4C5FFCF03E4BD6)
        Mouse.Click(0,0,left)
        Screen.Paint('Packed -> Mazda,[Mercedes],Ford,Ferrari)')   
        Screen.Assert(0x139A7D66A92482B3)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w
    }).run().unwrap();
}


#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x4D5DD26CD625E51C)
        Mouse.Click(16,1,left)     
        Screen.Paint('Expanded (Mazda,Mercedes,Ford,[Ferrari])')   
        Screen.Assert(0xEFFDEFE5806F6E75)
        Mouse.Move(20,4)
        Mouse.Scroll(20,4,up,1)
        Screen.Paint('Mazda,Mercedes,[Ford],Ferrari)')   
        Screen.Assert(0x9DD4AFF02416E60B)    
        Mouse.Scroll(20,4,up,1)
        Screen.Paint('Mazda,[Mercedes],Ford,Ferrari)')   
        Screen.Assert(0xDD4C5FFCF03E4BD6)    
        Mouse.Scroll(20,4,up,10)
        Screen.Paint('[Dacia],Toyota,BMW,Mazda')   
        Screen.Assert(0x668B915504B8FAAC)    
        Mouse.Scroll(20,4,down,1)
        Screen.Paint('Dacia,[Toyota],BMW,Mazda')   
        Screen.Assert(0x243C9F25A37EE0EA)    
        Mouse.Scroll(20,4,down,3)
        Screen.Paint('Toyota,BMW,Mazda,[Mercedes]')   
        Screen.Assert(0xC7E09CB60639C054)    
        Mouse.Scroll(20,4,down,10)
        Screen.Paint('Lamborghini,Skoda,Renault,[None]')   
        Screen.Assert(0x3542CEA13D858F82)    
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_collapsed() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (Mazda)')   
        Screen.Assert(0xD93C83FFFEE3151A)
        Mouse.Scroll(16,1,down,1)
        Screen.Paint('Mercedes')   
        Screen.Assert(0xA4B0411487C866F9)
        Mouse.Scroll(16,1,down,2)
        Screen.Paint('Ferrari')   
        Screen.Assert(0xF2AE1F2EED597952)
        Mouse.Scroll(16,1,up,1)
        Screen.Paint('Ford')   
        Screen.Assert(0x4270F3B4F8E591D4)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Mazda,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_collapsed_limits() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (Toyota)')   
        Screen.Assert(0x412BB7B9C2C736F1)
        Mouse.Scroll(16,1,up,10)
        Screen.Paint('Dacia (first value)')   
        Screen.Assert(0x926E77CD0119EF51)
        Mouse.Scroll(16,1,up,1)
        Screen.Paint('Dacia (nothing changes)')   
        Screen.Assert(0x926E77CD0119EF51)
        Mouse.Scroll(16,1,down,20)
        Screen.Paint('Renault (last value)')   
        Screen.Assert(0x8B6FFFC2B832B8E6)
        Mouse.Scroll(16,1,down,1)
        Screen.Paint('Renault (nothing changes)')   
        Screen.Assert(0x8B6FFFC2B832B8E6)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Toyota,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_collapsed_limits_with_none() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (Skoda)')   
        Screen.Assert(0xD46BF7EA6F08B293)
        Mouse.Scroll(16,1,down,10)
        Screen.Paint('None (after the last value)')   
        Screen.Assert(0x319FB9F5360C9411)
        Mouse.Scroll(16,1,down,1)
        Screen.Paint('None (nothing changes)')   
        Screen.Assert(0x319FB9F5360C9411)
        Mouse.Scroll(16,1,up,1)
        Screen.Paint('Renault')   
        Screen.Assert(0x8B6FFFC2B832B8E6)
        Mouse.Scroll(16,1,up,20)
        Screen.Paint('Dacia (first value)')   
        Screen.Assert(0x926E77CD0119EF51)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Skoda,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_horizontal_ignored() {
    let script = "
        { screen.visible = false }
        Mouse.Move(16,1)
        Screen.Paint('Initial state (Mazda, hovered)')   
        Screen.Assert(0x65AE7317CC5C489C)
        Mouse.Scroll(16,1,left,1)
        Screen.Paint('Mazda (nothing changes)')   
        Screen.Assert(0x65AE7317CC5C489C)
        Mouse.Scroll(16,1,right,1)
        Screen.Paint('Mazda (still nothing changes)')   
        Screen.Assert(0x65AE7317CC5C489C)
        Mouse.Click(16,1,left)
        Mouse.Move(16,4)
        Screen.Paint('Expanded (Dacia,Toyota,BMW,[Mazda]), hovered over Toyota')   
        Screen.Assert(0xF30212F7D978771D)
        Mouse.Scroll(16,4,left,1)
        Mouse.Scroll(16,4,right,1)
        Screen.Paint('Expanded (nothing changes)')   
        Screen.Assert(0xF30212F7D978771D)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Mazda,x:1,y:0,w:30"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_events() {
    #[Window(events = SelectorEvents<Cars>,internal: true)]
    struct MyWin {
        events: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("x:1,y:1,w:30,h:8,caption:Win"),
                events: 0,
            };
            w.add(selector!("enum:Cars,value:Lamborghini,x:1,y:3,w:20,flags:AllowNoneVariant"));
            w
        }
    }
    impl SelectorEvents<Cars> for MyWin {
        fn on_selection_changed(&mut self, _: Handle<Selector<Cars>>, value: Option<Cars>) -> EventProcessStatus {
            self.events += 1;
            let name = value.map(|v| v.name()).unwrap_or("None");
            let title = format!("{name}, events: {}", self.events);
            self.set_title(&title);
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (title: Win)')   
        Screen.Assert(0x50B824B24B390353)
        Mouse.Scroll(10,5,down,1)
        Screen.Paint('Title: Skoda, events: 1')   
        Screen.Assert(0xEFE49BCFBFE5D712)
        Mouse.Scroll(10,5,down,2)
        Screen.Paint('Title: None, events: 3')   
        Screen.Assert(0xF1EFF195CF643ED3)
        Mouse.Scroll(10,5,down,3)
        Screen.Paint('Title: None, events: 3 (no event once None is reached)')   
        Screen.Assert(0xF1EFF195CF643ED3)
        Mouse.Scroll(10,5,up,1)
        Screen.Paint('Title: Renault, events: 4')   
        Screen.Assert(0x3892F68B95E402EF)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_description_on_hover() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (closed)')   
        Screen.Assert(0x371A30F83F6AE4E) 
        Mouse.Move(20,1)
        Screen.Paint('Tootltip with description for cars')   
        Screen.Assert(0x58E1F498C9A61D16) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        w.add(selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant"));
        w.add(selector!("enum: Options,x:1,y:3,w:20,flags: AllowNoneVariant"));
        w
    }).run().unwrap();
}

#[test]
fn check_value_set_value_clear_value() {
    #[derive(Copy, Clone, Eq, PartialEq, EnumSelector)]
    enum TestEnum {
        #[VariantInfo(description = "First option", name = "First")]
        Option1,
        
        #[VariantInfo(description = "Second option", name = "Second")]
        Option2,
        
        #[VariantInfo(description = "Third option", name = "Third")]
        Option3,
    }
    
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state with Option2 (Second) selected')
        Screen.Assert(0x70EB221DBE8E6B0D)
        Keyboard.Press(F1)
        Screen.Paint('Value changed to Option1 (First)')
        Screen.Assert(0x9FD131F018F686AE)
        Keyboard.Press(F2)
        Screen.Paint('Value changed to Option3 (Third)')
        Screen.Assert(0x48FE8E14449A2776)
        Keyboard.Press(F3)
        Screen.Paint('Value cleared (None selected)')
        Screen.Assert(0xB31AEF8F0870D4EA)
        Keyboard.Press(F4)
        Screen.Paint('Value set back to Option2 (Second)')
        Screen.Assert(0x70EB221DBE8E6B0D)
    ";

    #[Window(events=CommandBarEvents+SelectorEvents<TestEnum>,commands:A+B+C+D, internal:true)]
    struct MyWin {
        selector_handle: Handle<Selector<TestEnum>>,
        info_handle: Handle<Label>,
    }
    
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Test,x:1,y:1,w:78,h:10"),
                selector_handle: Handle::None,
                info_handle: Handle::None,
            };
            
            // Create selector with Option2 as initial value and AllowNoneVariant flag
            let sel = Selector::<TestEnum>::new(
                Some(TestEnum::Option2),
                layout!("x:1,y:1,w:30"),
                selector::Flags::AllowNoneVariant
            );
            
            // Create a label to display value information
            let l = Label::new("", layout!("x:1,y:3,w:76,h:5"));
            
            w.selector_handle = w.add(sel);
            w.info_handle = w.add(l);
            
            // Update the info label with initial values
            w.update_info_label();
            
            w
        }
        
        fn update_info_label(&mut self) {
            let h = self.selector_handle;
            let mut info_text = String::new();
            
            if let Some(sel) = self.control(h) {
                // Check if we have a value using try_value()
                match sel.try_value() {
                    Some(value) => {
                        // We have a value, so we can also use value() safely
                        info_text.push_str(&format!("try_value(): Some({})\n", value.name()));
                        info_text.push_str(&format!("value(): {}\n", sel.value().name()));
                        info_text.push_str(&format!("Description: {}", value.description()));
                    },
                    None => {
                        info_text.push_str("try_value(): None\n");
                        info_text.push_str("value(): Would panic!\n");
                        info_text.push_str("Description: N/A");
                    }
                }
            } else {
                info_text = "Error: Selector not found".to_string();
            }
            
            // Update the label
            let h = self.info_handle;
            if let Some(label) = self.control_mut(h) {
                label.set_caption(&info_text);
            }
        }
        
        // Set value to Option1
        fn set_to_option1(&mut self) {
            let h = self.selector_handle;
            if let Some(sel) = self.control_mut(h) {
                sel.set_value(TestEnum::Option1);
            }
            self.update_info_label();
        }
        
        // Set value to Option3
        fn set_to_option3(&mut self) {
            let h = self.selector_handle;
            if let Some(sel) = self.control_mut(h) {
                sel.set_value(TestEnum::Option3);
            }
            self.update_info_label();
        }
        
        // Clear the value
        fn clear_value(&mut self) {
            let h = self.selector_handle;
            if let Some(sel) = self.control_mut(h) {
                sel.clear_value();
            }
            self.update_info_label();
        }
        
        // Set value back to Option2
        fn set_to_option2(&mut self) {
            let h = self.selector_handle;
            if let Some(sel) = self.control_mut(h) {
                sel.set_value(TestEnum::Option2);
            }
            self.update_info_label();
        }
    }
    
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Set Option1", mywin::Commands::A);
            commandbar.set(key!("F2"), "Set Option3", mywin::Commands::B);
            commandbar.set(key!("F3"), "Clear Value", mywin::Commands::C);
            commandbar.set(key!("F4"), "Set Option2", mywin::Commands::D);
        }
        
        fn on_event(&mut self, command_id: mywin::Commands) {
            match command_id {
                mywin::Commands::A => self.set_to_option1(),
                mywin::Commands::B => self.set_to_option3(),
                mywin::Commands::C => self.clear_value(),
                mywin::Commands::D => self.set_to_option2(),
            }
        }
    }
    
    impl SelectorEvents<TestEnum> for MyWin {
        fn on_selection_changed(&mut self, _handle: Handle<Selector<TestEnum>>, _value: Option<TestEnum>) -> EventProcessStatus {
            self.update_info_label();
            EventProcessStatus::Processed
        }
    }
    
    App::new().size(Size::new(80, 12)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}


#[test]
#[should_panic(expected = "You can not instantiate a selector with `None` value without setting the flags `AllowNoneVariant`. Have you forgot to do this ?")]
fn check_create_with_panic() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x0)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:36,h:7");
        let s = Selector::<Options>::new(
            None,
            layout!("x:1,y:1,w:10"),
            selector::Flags::None,
        );
        w.add(s);
        w
    }).run().unwrap();
}

#[test]
#[should_panic(expected = "You can not clear the value of a selector unless flag `AllowNoneVariant` was set. Have you forgot to do this ?")]
fn check_clear_value_with_panic() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x0)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:36,h:7");
        let mut s = Selector::<Options>::new(
            Some(Options::B),
            layout!("x:1,y:1,w:10"),
            selector::Flags::None,
        );
        s.clear_value(); // should panic here
        w.add(s);
        w
    }).run().unwrap();
}

#[test]
fn check_on_default_action() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (closed)')   
        Screen.Assert(0x686CC81380DCE865) 
        Keyboard.Press(Alt+S)
        Screen.Paint('2. Selector is opened (default action)')   
        Screen.Assert(0xEFFDEFE5806F6E75) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:36,h:7");
        let mut s = selector!("Cars,value:Ferrari,x:1,y:0,w:30,flags:AllowNoneVariant");
        s.set_hotkey(key!("Alt+S"));
        w.add(s);
        w.add(button!("Button,x:1,y:2,w:10"));
        w
    }).run().unwrap();
}