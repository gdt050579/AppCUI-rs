use crate::prelude::*;

#[test]
fn check_create(){
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xBE767D638014E39A)
    ";
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:50,h:11");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:3,w:16")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:5,w:14")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:7,w:10")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:1,w:23")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:3,w:7")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:5,w:6")));
        w
    }).run().unwrap();
}

#[test]
fn check_on_hover(){
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xBE767D638014E39A)
        Mouse.Move(10,8)
        Screen.Paint('Mouse hover')
        Screen.Assert(0x5F940267F4247C82)
        Mouse.Move(31,6)
        Screen.Paint('Mouse hover 2')
        Screen.Assert(0x93797768E0658943)
        
    ";
 
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:50,h:11");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:3,w:16")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:5,w:14")));
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:7,w:10")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:1,w:23")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:3,w:7")));
        w.add(DatePicker::new("2024-06-13", layout!("x:23,y:5,w:6")));
        w
    }).run().unwrap();
}


#[test]
fn check_expand(){
    let script = "
        { screen.visible = false }
        Screen.Paint('Init')
        Screen.Assert(0x1100da21cab3453)
        Mouse.Move(25,9)
        Mouse.Drag(25,9,25,2)
        Mouse.Move(30,5)
        Mouse.Click(30,5,left)
        Screen.Paint('State_expand_down')
        Screen.Assert(0x6ccfdecb94f80585)
        Mouse.Move(34,2)
        Mouse.Drag(34,2,34,17)
        Mouse.Move(37,20)
        Mouse.Click(37,20,left)
        Screen.Paint('State_expand_top')
        Screen.Assert(0x5f66995970a9aa50)

    ";
    
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:25,h:6");
        w.add(DatePicker::new("2024-06-13", layout!("a:c,w:19,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_hovers(){
    let script = "
        { screen.visible = false }
        Mouse.Drag(30,9,30,4)
        Screen.Paint('State_init')
        Screen.Assert(0x953c1eccb3b87233)
        Mouse.Click(29,7,left)
        Mouse.Move(24,9)
        Screen.Paint('State_double_arrow_left')
        Screen.Assert(0xa616044e29413d05)
        Mouse.Move(26,7)
        Mouse.Click(26,7,left)
        Mouse.Move(27,7)
        Mouse.Click(27,7,left)
        Mouse.Move(26,9)
        Screen.Paint('State_arrow_left_year')
        Screen.Assert(0x46af07784f59f86d)
        Mouse.Move(27,7)
        Mouse.Click(27,7,left)
        Mouse.Move(28,7)
        Mouse.Click(28,7,left)
        Mouse.Move(33,9)
        Screen.Paint('State_arrow_right_year')
        Screen.Assert(0xd9f41585513d720d)
        Mouse.Move(38,7)
        Mouse.Click(38,7,left)
        Mouse.Move(37,7)
        Mouse.Click(37,7,left)
        Mouse.Move(36,9)
        Screen.Paint('State_double_arrow_right')
        Screen.Assert(0x5b9bf42dfc65635)
        Mouse.Move(33,7)
        Mouse.Click(33,7,left)
        Mouse.Click(33,7,left)
        Mouse.Move(41,9)
        Screen.Paint('State_arrow_month_left')
        Screen.Assert(0xd0c18993aa112d2d)
        Mouse.Move(36,7)
        Mouse.Click(36,7,left)
        Mouse.Move(38,7)
        Mouse.Click(38,7,left)
        Mouse.Move(47,9)
        Screen.Paint('State_arrow_month_right')
        Screen.Assert(0x9eea1c0f81538e1d)
        Mouse.Move(38,7)
        Mouse.Click(38,7,left)
        Mouse.Click(38,7,left)
        Mouse.Move(40,16)
        Screen.Paint('State_hover_date')
        Screen.Assert(0x1125aa027ca09f95)
    ";
    
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:25,h:6");
        w.add(DatePicker::new("2024-06-13", layout!("a:c,w:19,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_procmacro(){
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xBE767D638014E39A)
    ";
    
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:50,h:11");
        w.add(datepicker!("2024-06-13, x:1,y:1,w:19"));
        w.add(datepicker!("2024-06-13, x:1,y:3,w:16"));
        w.add(datepicker!("2024-06-13, x:1,y:5,w:14"));
        w.add(datepicker!("2024-06-13, x:1,y:7,w:10"));
        w.add(datepicker!("2024-06-13, x:23,y:1,w:23"));
        w.add(datepicker!("2024-06-13, x:23,y:3,w:7"));
        w.add(datepicker!("2024-06-13, x:23,y:5,w:6"));
        w
    }).run().unwrap();
}

#[test]
fn check_buttons(){
    let script = "
        { screen.visible = false }
        Mouse.Move(28,9)
        Mouse.Drag(28,9,28,3)
        Mouse.Move(29,6)
        Mouse.Click(29,6,left)
        Mouse.Move(24,8)
        Mouse.Click(24,8,left)
        Screen.Paint('Button_years_1')
        Screen.Assert(0xe5df54cad2d7be8e)
        Mouse.Move(25,6)
        Mouse.Click(25,6,left)
        Mouse.Click(25,6,left)
        Mouse.Move(26,8)
        Mouse.Click(26,8,left)
        Screen.Paint('Button_years_2')
        Screen.Assert(0xb7402fa256f0885e)
        Mouse.Move(27,6)
        Mouse.Click(27,6,left)
        Mouse.Click(27,6,left)
        Mouse.Move(33,8)
        Mouse.Click(33,8,left)
        Screen.Paint('Button_years_3')
        Screen.Assert(0xec33bab3a1c76b84)
        Mouse.Move(31,6)
        Mouse.Click(31,6,left)
        Mouse.Click(31,6,left)
        Mouse.Move(35,8)
        Mouse.Click(35,8,left)
        Mouse.Move(36,8)
        Screen.Paint('Button_years_4')
        Screen.Assert(0xe2ef0a41903eb27c)
        Mouse.Move(32,6)
        Mouse.Click(32,6,left)
        Mouse.Release(32,6,left)
        Mouse.Click(32,6,left)
        Mouse.Move(41,8)
        Mouse.Click(41,8,left)
        Screen.Paint('Button_months_1')
        Screen.Assert(0xa2d4145f01441587)
        Mouse.Move(32,6)
        Mouse.Click(32,6,left)
        Mouse.Release(32,6,left)
        Mouse.Click(32,6,left)
        Mouse.Move(47,8)
        Mouse.Click(47,8,left)
        Screen.Paint('Button_months_2')
        Screen.Assert(0x6ad910e6be120a15)
        Mouse.Move(33,6)
        Mouse.Click(33,6,left)
        Mouse.Click(33,6,left)
        Mouse.Move(31,15)
        Mouse.Click(31,15,left)
        Screen.Paint('Button_date')
        Screen.Assert(0x9bd1097ed71b821d)
    ";
    
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:25,h:6");
        w.add(DatePicker::new("2024-06-13", layout!("a:c,w:19,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_packed_keys(){
    let script = "
    { screen.visible = false }
    Terminal.Resize(60,25)
    Screen.Paint('State_1')
    Screen.Assert(0x1100da21cab3453)
    Screen.Paint('State_3')
    Screen.Assert(0x1100da21cab3453)
    Keyboard.Press(Up)
    Screen.Paint('State_4')
    Screen.Assert(0x8a5f1c5d44ddbd70)
    Keyboard.Press(Up)
    Screen.Paint('State_5')
    Screen.Assert(0x486f45de1a093741)
    Keyboard.Press(Up)
    Screen.Paint('State_6')
    Screen.Assert(0x9201d6d9671d051e)
    Keyboard.Press(Up)
    Screen.Paint('State_7')
    Screen.Assert(0x70d20e4672d0298f)
    Keyboard.Press(Down)
    Screen.Paint('State_8')
    Screen.Assert(0x9201d6d9671d051e)
    Keyboard.Press(Down)
    Screen.Paint('State_9')
    Screen.Assert(0x486f45de1a093741)
    Keyboard.Press(Down)
    Screen.Paint('State_10')
    Screen.Assert(0x8a5f1c5d44ddbd70)
    Keyboard.Press(Down)
    Screen.Paint('State_11')
    Screen.Assert(0x1100da21cab3453)
    Keyboard.Press(Down)
    Screen.Paint('State_12')
    Screen.Assert(0x4347a05666d63b72)
    Keyboard.Press(Down)
    Screen.Paint('State_13')
    Screen.Assert(0xbf03d735c59c8355)
    Keyboard.Press(Down)
    Screen.Paint('State_14')
    Screen.Assert(0x12b8b4485c2c2b14)
    Keyboard.Press(Down)
    Screen.Paint('State_15')
    Screen.Assert(0xbcb94524b640ed7c)
    Keyboard.Press(Down)
    Screen.Paint('State_16')
    Screen.Assert(0x538fcda7ee7c777d)
    Keyboard.Press(Down)
    Screen.Paint('State_17')
    Screen.Assert(0x3ada7835304564fe)
    Keyboard.Press(Down)
    Screen.Paint('State_18')
    Screen.Assert(0xd8ecec627c94ba6f)
    Keyboard.Press(Down)
    Screen.Paint('State_19')
    Screen.Assert(0x531515056b92a9d0)
    Keyboard.Press(Down)
    Screen.Paint('State_20')
    Screen.Assert(0x8e4e7909f2d93ea1)
    Keyboard.Press(Down)
    Screen.Paint('State_21')
    Screen.Assert(0xf782130a12dc2852)
    Keyboard.Press(Down)
    Screen.Paint('State_22')
    Screen.Assert(0x50dac46c5a940e33)
    Keyboard.Press(Down)
    Screen.Paint('State_23')
    Screen.Assert(0xde1dce9ebbd7b7f4)
    Keyboard.Press(Down)
    Screen.Paint('State_24')
    Screen.Assert(0x8696d26566118c7b)
    Keyboard.Press(Down)
    Screen.Paint('State_25')
    Screen.Assert(0x2eedc14c470e6fda)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_26')
    Screen.Assert(0xaa0ad7959204eaa6)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_27')
    Screen.Assert(0x11c517fa6a448dd8)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_28')
    Screen.Assert(0xe934ddad3ca5c220)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_29')
    Screen.Assert(0x40864e27d22926f5)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_30')
    Screen.Assert(0xf2481b5d169da1b3)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_31')
    Screen.Assert(0x6042a9fb842361b0)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_32')
    Screen.Assert(0xf70bbe5f8c6b8841)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_33')
    Screen.Assert(0x69f9108008ba328b)
    Keyboard.Press(Shift+Up)
    Screen.Paint('State_34')
    Screen.Assert(0xe6ebf4bac681c62e)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_35')
    Screen.Assert(0x5915415d04f28f5f)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_36')
    Screen.Assert(0x71d917de2e5e8958)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_37')
    Screen.Assert(0xb0191cb7115bace9)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_38')
    Screen.Assert(0x35b5bfc5e7e09e1a)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_39')
    Screen.Assert(0x808d23ec345beb7b)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_40')
    Screen.Assert(0x37e5a2ac791da22d)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_41')
    Screen.Assert(0xe76afb8a808c240c)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_42')
    Screen.Assert(0x38f2a1df2ad483e3)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_43')
    Screen.Assert(0xb8f5d4e51a377ac2)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_44')
    Screen.Assert(0x877a0e7421f19111)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_45')
    Screen.Assert(0xfe56df4e7c77e940)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_46')
    Screen.Assert(0x41420ea1cca5aaa7)
    Keyboard.Press(Ctrl+Down)
    Screen.Paint('State_47')
    Screen.Assert(0x5125510978aba116)
    Keyboard.Press(Ctrl+Shift+Up)
    Screen.Paint('State_48')
    Screen.Assert(0xb0191cb7115bace9)
    Keyboard.Press(Ctrl+Shift+Up)
    Screen.Paint('State_49')
    Screen.Assert(0x86a25844622cbb78)
    Keyboard.Press(Ctrl+Shift+Up)
    Screen.Paint('State_50')
    Screen.Assert(0x7957e45928a353bb)
    Keyboard.Press(Ctrl+Shift+Down)
    Screen.Paint('State_51')
    Screen.Assert(0x86a25844622cbb78)
    Keyboard.Press(Ctrl+Shift+Down)
    Screen.Paint('State_52')
    Screen.Assert(0xb0191cb7115bace9)
    Keyboard.Press(Ctrl+Shift+Down)
    Screen.Paint('State_53')
    Screen.Assert(0x5125510978aba116)
    Keyboard.Press(A)
    Screen.Paint('State_54')
    Screen.Assert(0x1904255a88485720)
    Keyboard.Press(A)
    Screen.Paint('State_55')
    Screen.Assert(0x670e7bb8ed141550)
    Keyboard.Press(M)
    Screen.Paint('State_56')
    Screen.Assert(0x67e98dfc1c62e335)
    Keyboard.Press(M)
    Screen.Paint('State_57')
    Screen.Assert(0xee51e96bc5d0ad3a)
    Keyboard.Press(Shift+M)
    Screen.Paint('State_58')
    Screen.Assert(0x67e98dfc1c62e335)
    Keyboard.Press(J)
    Screen.Paint('State_59')
    Screen.Assert(0x8cc4515a78949ce6)
    Keyboard.Press(Shift+J)
    Screen.Paint('State_60')
    Screen.Assert(0x7f77f66cca8704ea)
    Keyboard.Press(J)
    Screen.Paint('State_61')
    Screen.Assert(0x8cc4515a78949ce6)
    Keyboard.Press(J)
    Screen.Paint('State_62')
    Screen.Assert(0xdfbb09efae7d458)
    Keyboard.Press(Shift+J)
    Screen.Paint('State_63')
    Screen.Assert(0x8cc4515a78949ce6)
    Keyboard.Press(D)
    Screen.Paint('State_64')
    Screen.Assert(0x5c84e746f4680a91)
    Keyboard.Press(Escape)
    Screen.Paint('State_65')
    Screen.Assert(0x4252fa8abad3e54d)
    ";
    
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:25,h:6");
        w.add(DatePicker::new("2024-06-13", layout!("a:c,w:19,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_expanded_keys(){
    let script = "
    { screen.visible = false }
    Terminal.Resize(60,25)
    Mouse.Move(29,9)
    Mouse.Drag(29,9,29,3)
    Screen.Paint('State_1')
    Screen.Assert(0x13d32a8761cd7033)
    Screen.Paint('State_3')
    Screen.Assert(0x13d32a8761cd7033)
    Keyboard.Press(Enter)
    Screen.Paint('State_4')
    Screen.Assert(0x7ba9684aa85df685)
    Keyboard.Press(Left)
    Screen.Paint('State_5')
    Screen.Assert(0xc18b536cf84fd265)
    Keyboard.Press(Up)
    Screen.Paint('State_6')
    Screen.Assert(0x3b41b5df2fd8c685)
    Keyboard.Press(Left)
    Screen.Paint('State_7')
    Screen.Assert(0xa5360475a47b7c85)
    Keyboard.Press(Down)
    Screen.Paint('State_8')
    Screen.Assert(0xa6b9c781b751ec65)
    Keyboard.Press(Down)
    Screen.Paint('State_9')
    Screen.Assert(0xe276cb54653b57e5)
    Keyboard.Press(Down)
    Screen.Paint('State_10')
    Screen.Assert(0x1080db736de5fd95)
    Keyboard.Press(Down)
    Screen.Paint('State_11')
    Screen.Assert(0xd005460bb14d52ad)
    Keyboard.Press(Down)
    Screen.Paint('State_12')
    Screen.Assert(0x710e9e2caa655a6d)
    Keyboard.Press(Shift+Left)
    Screen.Paint('State_13')
    Screen.Assert(0xe5d1a9a47eda0b05)
    Keyboard.Press(Shift+Left)
    Screen.Paint('State_14')
    Screen.Assert(0x3ef79649247970ef)
    Keyboard.Press(Shift+Left)
    Screen.Paint('State_15')
    Screen.Assert(0x510bde8ffa1c9d47)
    Keyboard.Press(Ctrl+Left)
    Screen.Paint('State_16')
    Screen.Assert(0xc661e7ef58d8b860)
    Keyboard.Press(Ctrl+Left)
    Screen.Paint('State_17')
    Screen.Assert(0xfa32e9cacb6a5855)
    Keyboard.Press(Ctrl+Left)
    Screen.Paint('State_18')
    Screen.Assert(0x280f5e913d0ee956)
    Keyboard.Press(Ctrl+Shift+Left)
    Screen.Paint('State_19')
    Screen.Assert(0xc2989d78a7d882f1)
    Keyboard.Press(Ctrl+Shift+Left)
    Screen.Paint('State_20')
    Screen.Assert(0x739b2ff47f6245ac)
    Keyboard.Press(Ctrl+Shift+Right)
    Screen.Paint('State_21')
    Screen.Assert(0xc2989d78a7d882f1)
    Keyboard.Press(Ctrl+Shift+Right)
    Screen.Paint('State_22')
    Screen.Assert(0x280f5e913d0ee956)
    Keyboard.Press(D)
    Screen.Paint('State_23')
    Screen.Assert(0x2de63365f2bc06e9)
    Keyboard.Press(J)
    Screen.Paint('State_24')
    Screen.Assert(0x1795412288e42c86)
    Keyboard.Press(Shift+J)
    Screen.Paint('State_25')
    Screen.Assert(0xfea66a172c72aa3c)
    Keyboard.Press(Shift+J)
    Screen.Paint('State_26')
    Screen.Assert(0x8ad1f1b3f7b6c9e8)
    Keyboard.Press(Enter)
    Screen.Paint('State_27')
    Screen.Assert(0x58521978a17913b9)
    Keyboard.Press(Escape)
    Screen.Paint('State_28')
    Screen.Assert(0x4252fa8abad3e54d)
    ";
    
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Dates,a:c,w:25,h:6");
        w.add(DatePicker::new("2024-06-13", layout!("a:c,w:19,h:100%")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('2024, Jun, 13')
        Screen.Assert(0xA55E04B77573D30)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('2024, Jun, 14')
        Screen.Assert(0x81E64515AD11CAB3)
        Mouse.Scroll(8,2,up,3)
        Screen.Paint('2024, Jun, 17')
        Screen.Assert(0x8EE85D5A5EA45594)
        Mouse.Scroll(8,2,down,1)
        Screen.Paint('2024, Jun, 16')
        Screen.Assert(0xBD4EED9C164D79E5)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_month_boundary() {
    let script = "
        { screen.visible = false }
        Screen.Paint('2024, Jan, 31')
        Screen.Assert(0xD9CAB347EFBD4EB8)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('2024, Feb, 01')
        Screen.Assert(0x5170C3A0635C211F)
        Mouse.Scroll(8,2,down,1)
        Screen.Paint('2024, Jan, 31')
        Screen.Assert(0xD9CAB347EFBD4EB8)
        Mouse.Scroll(8,2,up,29)
        Screen.Paint('2024, Feb, 29 (leap year)')
        Screen.Assert(0x765D51CE0BC9F09D)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('2024, Mar, 01')
        Screen.Assert(0x7E8D87A8614C2A44)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-01-31", layout!("x:1,y:1,w:19")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_year_boundary() {
    let script = "
        { screen.visible = false }
        Screen.Paint('2024, Dec, 31')
        Screen.Assert(0xE02700A9ADAB087B)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('2025, Jan, 01')
        Screen.Assert(0xDF9C6D268FEE9192)
        Mouse.Scroll(8,2,down,1)
        Screen.Paint('2024, Dec, 31')
        Screen.Assert(0xE02700A9ADAB087B)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-12-31", layout!("x:1,y:1,w:19")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_expanded() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Enter)
        Screen.Paint('expanded, Jun 13 highlighted')
        Screen.Assert(0x6547B143C6B4D1E)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('Jun 6 highlighted, Jun 13 still selected')
        Screen.Assert(0x593C8F38A058B75E)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('May 30 highlighted (May is shown)')
        Screen.Assert(0xFF7A60BE03691FD0)
        Mouse.Scroll(8,2,down,1)
        Screen.Paint('Jun 6 highlighted')
        Screen.Assert(0x593C8F38A058B75E)
        Mouse.Scroll(8,2,down,3)
        Screen.Paint('Jun 27 highlighted')
        Screen.Assert(0xB37DEAD7111BFB4E)
        Keyboard.Press(Enter)
        Screen.Paint('collapsed, 2024, Jun, 27')
        Screen.Assert(0xB336591914C207AF)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_horizontal_ignored() {
    let script = "
        { screen.visible = false }
        Mouse.Move(8,2)
        Screen.Paint('collapsed, 2024, Jun, 13')
        Screen.Assert(0xA55E04B77573D30)
        Mouse.Scroll(8,2,left,1)
        Mouse.Scroll(8,2,right,1)
        Screen.Paint('nothing changes')
        Screen.Assert(0xA55E04B77573D30)
        Keyboard.Press(Enter)
        Screen.Paint('expanded, Jun 13 highlighted')
        Screen.Assert(0x6547B143C6B4D1E)
        Mouse.Scroll(8,2,left,1)
        Mouse.Scroll(8,2,right,1)
        Screen.Paint('nothing changes')
        Screen.Assert(0x6547B143C6B4D1E)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_events() {
    #[Window(events = DatePickerEvents, internal = true)]
    struct MyWindow {
        events: u32,
    }
    impl MyWindow {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,x:0,y:0,w:40,h:5"),
                events: 0,
            };
            w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:19")));
            w
        }
    }
    impl DatePickerEvents for MyWindow {
        fn on_date_changed(&mut self, _handle: Handle<DatePicker>, date: chrono::prelude::NaiveDate) -> EventProcessStatus {
            self.events += 1;
            let title = format!("{date}, events: {}", self.events);
            self.set_title(&title);
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state (title: Title)')
        Screen.Assert(0xA55E04B77573D30)
        Mouse.Scroll(8,2,up,1)
        Screen.Paint('title: 2024-06-14, events: 1')
        Screen.Assert(0x6C9D35E1C370057C)
        Mouse.Scroll(8,2,up,3)
        Screen.Paint('title: 2024-06-17, events: 4')
        Screen.Assert(0xCF984504C081FEFD)
        Mouse.Scroll(8,2,down,1)
        Screen.Paint('title: 2024-06-16, events: 5')
        Screen.Assert(0x5D6B3160AECFC200)
        Keyboard.Press(Enter)
        Mouse.Scroll(8,2,down,2)
        Screen.Paint('expanded, Jun 30 highlighted, title: 2024-06-16, events: 5')
        Screen.Assert(0x99D2967256220D96)
        Keyboard.Press(Enter)
        Screen.Paint('title: 2024-06-30, events: 6')
        Screen.Assert(0xA71D67EF9A28682B)
    ";
    App::new().size(Size::new(40, 16)).debug_script(script).window(MyWindow::new).run().unwrap();
}

#[test]
fn check_mouse_wheel_tooltip() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Up)
        Mouse.Move(5,2)
        Screen.Paint('14.06.24, tooltip: 2024, Jun, 14')
        Screen.Assert(0x2D3D15F676E40884)
        Mouse.Scroll(5,2,up,2)
        Screen.Paint('16.06.24, tooltip: 2024, Jun, 16')
        Screen.Assert(0xC527C87B83268CC4)
        Mouse.Scroll(5,2,down,1)
        Screen.Paint('15.06.24, tooltip: 2024, Jun, 15')
        Screen.Assert(0x80615739A5A1F8AC)
    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("Title,x:0,y:0,w:40,h:5");
        w.add(DatePicker::new("2024-06-13", layout!("x:1,y:1,w:14")));
        w
    }).run().unwrap();
}
