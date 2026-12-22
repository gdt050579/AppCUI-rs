use crate::{prelude::*, ui::numericselector::Format};
use crate::ui::numericselector::NumericSelector;


#[test]
fn check_creation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x9C2D78D1EAF6A3C)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:68,h:9");
        w.add(NumericSelector::<i32>::new(
            5,
            1,
            8,
            1,
            layout!("x:1,y:1,w:10"),
            numericselector::Flags::None,
        ));
        w.add(NumericSelector::<u32>::new(
            5,
            1,
            8,
            1,
            layout!("x:1,y:3,w:15"),
            numericselector::Flags::HideButtons,
        ));
        w.add(NumericSelector::<f32>::new(
            5.5,
            1.0,
            8.0,
            0.5,
            layout!("x:1,y:5,w:16"),
            numericselector::Flags::None,
        ));

        w.add(NumericSelector::<i32>::with_format(
            1000,
            1000,
            8000,
            100,
            layout!("x:22,y:1,w:20"),
            numericselector::Flags::None,
            numericselector::Format::DigitGrouping,
        ));
        w.add(NumericSelector::<u8>::with_format(
            50,
            0,
            100,
            1,
            layout!("x:22,y:3,w:20"),
            numericselector::Flags::None,
            numericselector::Format::Percentage,
        ));
        w.add(NumericSelector::<i8>::with_format(
            -50,
            -100,
            100,
            1,
            layout!("x:22,y:5,w:20"),
            numericselector::Flags::ReadOnly,
            numericselector::Format::Decimal,
        ));

        w.add(NumericSelector::<u128>::with_format(
            1_000_000,
            1000,
            80_000_000,
            1024,
            layout!("x:43,y:1,w:20"),
            numericselector::Flags::None,
            numericselector::Format::Size,
        ));
        w.add(NumericSelector::<u32>::with_format(
            0xFFEE,
            0,
            100000,
            1,
            layout!("x:43,y:3,w:20"),
            numericselector::Flags::None,
            numericselector::Format::Hex,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_create_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x9C2D78D1EAF6A3C)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:68,h:9");

        w.add(numericselector!("i32,5,1,8,1,x:1,y:1,w:10"));
        w.add(numericselector!("u32,5,1,8,1,x:1,y:3,w:15,flags:HideButtons"));
        w.add(numericselector!("f32,5.5,1.0,8.0,0.5,x:1,y:5,w:16"));

        w.add(numericselector!("i32,1000,1000,8000,100,x:22,y:1,w:20,format:DigitGrouping"));
        w.add(numericselector!("u8,50,0,100,1,x:22,y:3,w:20,format:Percentage"));
        w.add(numericselector!("i8,-50,-100,100,1,x:22,y:5,w:20,flags:ReadOnly,format:Decimal"));

        w.add(numericselector!("u128,1000000,1000,80000000,1024,x:43,y:1,w:20,format:Size"));
        w.add(numericselector!("u32,0xFFEE,0,100000,1,x:43,y:3,w:20,format:Hex"));
        w
    }).run().unwrap();
}

#[test]
fn check_create_procmacro_defaults() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x9C2D78D1EAF6A3C)
    ";
    App::new().size(Size::new(70, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:68,h:9");

        w.add(numericselector!("i32,5,x:1,y:1,w:10"));
        w.add(numericselector!("u32,5,x:1,y:3,w:15,flags:HideButtons"));
        w.add(numericselector!("f32,5.5,x:1,y:5,w:16"));

        w.add(numericselector!("i32,1000,x:22,y:1,w:20,format:DigitGrouping,min:1000"));
        w.add(numericselector!("u8,50,x:22,y:3,w:20,format:Percentage"));
        w.add(numericselector!("i8,-50,x:22,y:5,w:20,flags:ReadOnly,format:Decimal"));

        w.add(numericselector!("u128,1000000,1024,x:43,y:1,w:20,format:Size"));
        w.add(numericselector!("u32,0xFFEE,x:43,y:3,w:20,format:Hex"));
        w
    }).run().unwrap();
}

#[test]
fn check_min_max_by_mouse() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Mouse.Click(4,3,left)
        Screen.Paint('value: 4 (hover on minus)')   
        Screen.Assert(0xE4A9807564EFFBF8)
        Mouse.Click(4,3,left)
        Screen.Paint('value: 3, minus button disabled')   
        Screen.Assert(0xAB2ADD34B5706401)
        Mouse.Click(4,3,left)
        Screen.Paint('value: 3, nothing changes')   
        Screen.Assert(0xAB2ADD34B5706401)
        Mouse.Click(20,3,left)
        Screen.Paint('value: 4 (hover on plus)')   
        Screen.Assert(0x17E44C83F40145FC)
        Mouse.Click(20,3,left)
        Mouse.Click(20,3,left)
        Mouse.Click(20,3,left)
        Screen.Paint('value: 7, hover on plus')   
        Screen.Assert(0x7C58ADC98EA500A3)
        Mouse.Click(20,3,left)
        Screen.Paint('value: 8, right button disabled')   
        Screen.Assert(0x3F03BA5FA9F80BAA)
        Mouse.Click(20,3,left)
        Screen.Paint('value: 8, nothing changes')   
        Screen.Assert(0x3F03BA5FA9F80BAA)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_min_max_by_keyboard() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Keyboard.Press(Left)
        Screen.Paint('value: 4')   
        Screen.Assert(0x8C7E9FBD384B89EE)
        Keyboard.Press(Down)
        Screen.Paint('value: 3 (minus button disabled)')   
        Screen.Assert(0xAB2ADD34B5706401)
        Keyboard.Press(Left)
        Screen.Paint('value: 3, nothing changes')   
        Screen.Assert(0xAB2ADD34B5706401)
        Keyboard.Press(Right)
        Screen.Paint('value: 4')   
        Screen.Assert(0x8C7E9FBD384B89EE)
        Keyboard.Press(Up)
        Keyboard.Press(Right)
        Keyboard.Press(Up)
        Screen.Paint('value: 7')   
        Screen.Assert(0x1EF0AF28867D456D)
        Keyboard.Press(Right)
        Screen.Paint('value: 8, right button disabled')   
        Screen.Assert(0x3F03BA5FA9F80BAA)
        Keyboard.Press(Up)
        Screen.Paint('value: 8, nothing changes')   
        Screen.Assert(0x3F03BA5FA9F80BAA)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_min_max_by_home_end() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Keyboard.Press(Home)
        Screen.Paint('value: 3 (minus button disabled)')   
        Screen.Assert(0xAB2ADD34B5706401)
        Keyboard.Press(End)
        Screen.Paint('value: 8, right button disabled')   
        Screen.Assert(0x3F03BA5FA9F80BAA)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_readonly() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0xBE164F0A76471873)
        Keyboard.Press(Home)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
        Keyboard.Press(Right)
        Keyboard.Press(Up)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
        Keyboard.Press(End)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
        Keyboard.Press(Left)
        Keyboard.Press(Down)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
        Mouse.Click(4,3,left)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
        Mouse.Click(20,3,left)
        Screen.Paint('nothng changes')   
        Screen.Assert(0xBE164F0A76471873)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20,flags:ReadOnly"));
        w
    }).run().unwrap();
}

#[test]
fn check_edit_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Keyboard.Press(Enter)
        Screen.Paint('Enter edit mode')   
        Screen.Assert(0xE9BCB46477286639)
        Cursor.Assert(5,3)
        Keyboard.Press(Backspace)
        Screen.Paint('no value')   
        Screen.Assert(0x8E1A6A4BBEB2260C)
        Cursor.Assert(4,3)
        Keyboard.TypeText('56')
        Screen.Paint('edit mode -> 56')   
        Screen.Assert(0xA91E775973377A37)
        Cursor.Assert(6,3)
        Keyboard.Press(Enter)
        Screen.Paint('exit edit mode -> 56')   
        Screen.Assert(0x534C873C7A674B61)
        Cursor.Assert(hidden)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:80,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_exit_edit_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Keyboard.Press(Enter)
        Screen.Paint('Enter edit mode')   
        Screen.Assert(0xE9BCB46477286639)
        Cursor.Assert(5,3)
        Keyboard.Press(Escape)
        Screen.Paint('exit edit mode')   
        Screen.Assert(0x21E8E7F45798DD63)
        Cursor.Assert(hidden)
        Keyboard.Press(Escape)
        Screen.Paint('window closed')
        Screen.Assert(0xAB06844D69595285)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:80,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_events() {
    #[Window(events: NumericSelectorEvents<i32>, internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,w:38,h:5,x:1,y:1,"),
            };
            w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
            w
        }
    }
    impl NumericSelectorEvents<i32> for MyWin {
        fn on_value_changed(&mut self, _handle: Handle<NumericSelector<i32>>, value: i32) -> EventProcessStatus {
            let s = format!("val = {value}");
            self.base.set_title(&s);
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')   
        Screen.Assert(0x21E8E7F45798DD63)
        Mouse.Click(4,3,left)
        Screen.Paint('New-value: 4')   
        Screen.Assert(0x50AB32FB27060802)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn test_number_signed_integers_write_to_string() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test i8
    let i8_value: i8 = 42;
    i8_value.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "42");
    
    i8_value.write_to_string(&mut output, Format::Percentage);
    assert_eq!(output, "42%");
    
    i8_value.write_to_string(&mut output, Format::Hex);
    assert_eq!(output, "0x2A");
    
    // Test i16
    let i16_value: i16 = -1000;
    i16_value.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "-1000");
    
    i16_value.write_to_string(&mut output, Format::DigitGrouping);
    assert_eq!(output, "-1,000");
    
    // Test i32
    let i32_value: i32 = 1_000_000;
    i32_value.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "976 KB");
    
    // Test negative values
    let negative: i32 = -42;
    negative.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "-42");
    
    negative.write_to_string(&mut output, Format::Hex);
    assert_eq!(output, "-0x2A");

    // Test i64
    let i64_value: i64 = 1_000_000;
    i64_value.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "976 KB");    

    // Test isize
    let isize_value: isize = 1_000_000;
    isize_value.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "976 KB");     
}

#[test]
fn test_number_unsigned_integers_write_to_string() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test u8
    let u8_value: u8 = 255;
    u8_value.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "255");
    
    u8_value.write_to_string(&mut output, Format::Hex);
    assert_eq!(output, "0xFF");
    
    // Test u32
    let u32_value: u32 = 1_000_000;
    u32_value.write_to_string(&mut output, Format::DigitGrouping);
    assert_eq!(output, "1,000,000");
    
    // Test u64
    let u64_value: u64 = 0xDEADBEEF;
    u64_value.write_to_string(&mut output, Format::Hex);
    assert_eq!(output, "0xDEADBEEF");
    
    // Test usize
    let usize_value: usize = 50;
    usize_value.write_to_string(&mut output, Format::Percentage);
    assert_eq!(output, "50%");
}

#[test]
fn test_number_floating_point_write_to_string() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test f32
    let f32_value: f32 = 3.625;
    f32_value.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "3.62");
    
    // Test f64
    let f64_value: f64 = 2.5;
    f64_value.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "2.50");
    
    
    // Test negative float
    let negative_float: f64 = -1.5;
    negative_float.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "-1.50");

    // Test percentage
    let value: f64 = 0.75;
    value.write_to_string(&mut output, Format::Percentage);
    assert_eq!(output, "75.00");

    // Test percentage
    let value: f64 = 1.25;
    value.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "1 B");    

    // Test Hex
    let value: f64 = 0xFFEE as f64;
    value.write_to_string(&mut output, Format::Hex);
    assert_eq!(output, "0xFFEE");       
}

#[test]
fn test_number_size_format() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test bytes
    let bytes: u32 = 900;
    bytes.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 B");
    
    // Test kilobytes
    let kilobytes: u32 = 2 * 1024;
    kilobytes.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "2 KB");
    
    // Test megabytes
    let megabytes: u32 = 3 * 1024 * 1024;
    megabytes.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "3 MB");
    
    // Test gigabytes (using u64 to handle larger values)
    let gigabytes: u64 = 4u64 * 1024 * 1024 * 1024;
    gigabytes.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "4 GB");
    
    // Test terabytes (using u64 to handle larger values)
    let terabytes: u64 = 5u64 * 1024 * 1024 * 1024 * 1024;
    terabytes.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "5 TB");
}

#[test]
fn test_number_large_numbers() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test large i128
    let large_i128: i128 = i128::MAX / 2;
    large_i128.write_to_string(&mut output, Format::DigitGrouping);
    assert!(output.contains(","));
    
    // Test large u128
    let large_u128: u128 = u128::MAX / 2;
    large_u128.write_to_string(&mut output, Format::Decimal);
    assert!(output.len() > 30);
}

#[test]
fn test_number_boundary_values() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);
    
    // Test minimum values
    let min_i8: i8 = i8::MIN;
    min_i8.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "-128");
    
    let min_i32: i32 = i32::MIN;
    min_i32.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "-2147483648");
    
    // Test maximum values
    let max_u8: u8 = u8::MAX;
    max_u8.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "255");
    
    let max_u16: u16 = u16::MAX;
    max_u16.write_to_string(&mut output, Format::Decimal);
    assert_eq!(output, "65535");
}

#[test]
fn test_unsigned_size_to_string() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);

    // Bytes
    let sz: u64 = 900;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 B");     

    // KB
    let sz: u64 = 900 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 KB");   

    // MB
    let sz: u64 = 900 * 1024*1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 MB");  

    // GB
    let sz: u64 = 900 * 1024 * 1024 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 GB");      

    // TB
    let sz: u64 = 900 * 1024 * 1024 * 1024 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 TB");      
}

#[test]
fn test_signed_size_to_string() {
    // Create a string to hold the formatted output
    let mut output = String::with_capacity(128);

    // Bytes
    let sz: i64 = 900;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 B");     

    // KB
    let sz: i64 = 900 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 KB");   

    // MB
    let sz: i64 = 900 * 1024*1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 MB");  

    // GB
    let sz: i64 = 900 * 1024 * 1024 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 GB");      

    // TB
    let sz: i64 = 900 * 1024 * 1024 * 1024 * 1024;
    sz.write_to_string(&mut output, Format::Size);
    assert_eq!(output, "900 TB");      
}


#[test]
fn check_mouse_wheel() {
    // value starts at 5 in the range 3..8, with a step of 1
    let script = "
        { screen.visible = false }
        Mouse.Scroll(10,3,up,1)
        Screen.Paint('value: 6')
        Screen.Assert(0xB35C2AE1139641A8)
        Mouse.Scroll(10,3,up,10)
        Screen.Paint('value: 8, the wheel stops at max')
        Screen.Assert(0x3F03BA5FA9F80BAA)
        Mouse.Scroll(10,3,up,1)
        Screen.Paint('value: 8, nothing changes')
        Screen.Assert(0x3F03BA5FA9F80BAA)
        Mouse.Scroll(10,3,down,1)
        Screen.Paint('value: 7')
        Screen.Assert(0x1EF0AF28867D456D)
        Mouse.Scroll(10,3,down,20)
        Screen.Paint('value: 3, the wheel stops at min')
        Screen.Assert(0xAB2ADD34B5706401)
        Mouse.Scroll(10,3,down,1)
        Screen.Paint('value: 3, nothing changes')
        Screen.Assert(0xAB2ADD34B5706401)
        Mouse.Scroll(10,3,left,1)
        Mouse.Scroll(10,3,right,1)
        Screen.Paint('value: 3, left and right are ignored')
        Screen.Assert(0xAB2ADD34B5706401)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_hide_buttons() {
    let script = "
        { screen.visible = false }
        Mouse.Scroll(10,3,up,2)
        Screen.Paint('value: 7')
        Screen.Assert(0xD5C0D08B387BED03)
        Mouse.Scroll(10,3,up,10)
        Screen.Paint('value: 8, the wheel stops at max')
        Screen.Assert(0x66E7691EEC02EFF4)
        Mouse.Scroll(10,3,down,20)
        Screen.Paint('value: 3, the wheel stops at min')
        Screen.Assert(0x9782B89FB51A2A27)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20,flags:HideButtons"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_readonly() {
    let script = "
        { screen.visible = false }
        Screen.Paint('initial state')
        Screen.Assert(0xBE164F0A76471873)
        Mouse.Scroll(10,3,up,2)
        Screen.Paint('nothing changes')
        Screen.Assert(0xBE164F0A76471873)
        Mouse.Scroll(10,3,down,2)
        Screen.Paint('nothing changes')
        Screen.Assert(0xBE164F0A76471873)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20,flags:ReadOnly"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_while_typing() {
    let script = "
        { screen.visible = false }
        Keyboard.TypeText('7')
        Screen.Paint('typing 7')
        Screen.Assert(0xC161B6FF4A070066)
        Mouse.Scroll(10,3,up,2)
        Screen.Paint('typing 7, the wheel is ignored')
        Screen.Assert(0xC161B6FF4A070066)
        Mouse.Scroll(10,3,down,2)
        Screen.Paint('typing 7, the wheel is ignored')
        Screen.Assert(0xC161B6FF4A070066)
        Keyboard.Press(Enter)
        Screen.Paint('value: 7')
        Screen.Assert(0x3F03BA5FA9F80BAA)
        Mouse.Scroll(10,3,down,1)
        Screen.Paint('value: 6, the wheel works again')
        Screen.Assert(0x1EF0AF28867D456D)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,w:38,h:5,x:1,y:1,");
        w.add(numericselector!("i32,5,min:3,max:8,step:1,x:1,y:1,w:20"));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel_raises_event_only_on_change() {
    #[Window(events = NumericSelectorEvents<i32>, internal = true)]
    struct MyWin {
        h: Handle<NumericSelector<i32>>,
        l: Handle<Label>,
        count: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,w:38,h:6,x:1,y:1"),
                h: Handle::None,
                l: Handle::None,
                count: 0,
            };
            w.h = w.add(numericselector!("i32,7,min:3,max:8,step:1,x:1,y:1,w:20"));
            w.l = w.add(label!("'0',x:1,y:3,w:20"));
            w
        }
    }
    impl NumericSelectorEvents<i32> for MyWin {
        fn on_value_changed(&mut self, _handle: Handle<NumericSelector<i32>>, _value: i32) -> EventProcessStatus {
            self.count += 1;
            let c = self.count;
            let h = self.l;
            if let Some(l) = self.control_mut(h) {
                l.set_caption(&format!("{c}"));
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Mouse.Scroll(10,3,up,1)
        Screen.Paint('value: 8, event raised once')
        Screen.Assert(0x6FE464618239CDE0)
        Mouse.Scroll(10,3,up,5)
        Screen.Paint('value: 8, no further event')
        Screen.Assert(0x6FE464618239CDE0)
        Mouse.Scroll(10,3,down,1)
        Screen.Paint('value: 7, event raised twice')
        Screen.Assert(0xDB170524ADB9B4A4)
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(MyWin::new).run().unwrap();
}
