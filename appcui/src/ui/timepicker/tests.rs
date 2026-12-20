use crate::prelude::*;
use chrono::NaiveTime;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0xFFD1CBFB9AAB7083)
        Cursor.Assert(22,6)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 30, 20).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(00, 00, 00).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::Seconds,
        ));

        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 30, 20).unwrap(),
            layout!("x:20,y:1,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(00, 00, 00).unwrap(),
            layout!("x:20,y:3,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
            layout!("x:20,y:5,w:10"),
            timepicker::Flags::None,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_create_proc_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0xFFD1CBFB9AAB7083)
        Cursor.Assert(22,6)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(timepicker!("'12:30:20',x:1,y:1,w:10, flags:Seconds"));
        w.add(timepicker!("'00:00:00',x:1,y:3,w:10, flags:Seconds"));
        w.add(timepicker!("time = '23:59:59',x:1,y:5,w:10, flags:Seconds"));

        w.add(timepicker!("'12:30:20',x:20,y:1,w:10"));
        w.add(timepicker!("time:'00:00:00',x:20,y:3,w:10"));
        w.add(timepicker!("'23:59:59',x:20,y:5,w:10"));
        w
    }).run().unwrap();
}

#[test]
fn check_create_ampm() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0xCB62EDEF1A6707EB)
        Cursor.Assert(22,6)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 30, 20).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(00, 00, 00).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));

        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 30, 20).unwrap(),
            layout!("x:20,y:1,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(00, 00, 00).unwrap(),
            layout!("x:20,y:3,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
            layout!("x:20,y:5,w:10"),
            timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_create_ampm_proc_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0xCB62EDEF1A6707EB)
        Cursor.Assert(22,6)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(timepicker!("'12:30:20',x:1,y:1,w:10, flags:[Seconds , AMPM]"));
        w.add(timepicker!("'00:00:00',x:1,y:3,w:10, flags:[Seconds , AMPM]"));
        w.add(timepicker!("'23:59:59',x:1,y:5,w:10, flags:[Seconds , AMPM]"));

        w.add(timepicker!("'12:30:20',x:20,y:1,w:10, flags:AMPM"));
        w.add(timepicker!("'00:00:00',x:20,y:3,w:10, flags:AMPM"));
        w.add(timepicker!("'23:59:59',x:20,y:5,w:10, flags:AMPM"));
        w
    }).run().unwrap();
}

#[test]
fn check_ampm_increase_decrease() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State (12:00 AM)')
        Screen.Assert(0x19DF675B90685F2)
        Keyboard.Press(Up)
        Screen.Paint('2. 01:00 AM')
        Screen.Assert(0x6C914F11E31D4DC)
        Keyboard.Press(Up,10)
        Screen.Paint('3. 11:00 AM')
        Screen.Assert(0x96524CCB86D71521)
        Keyboard.Press(Up)
        Screen.Paint('4. 12:00 PM')
        Screen.Assert(0x9D854A9EB065FAF)
        Keyboard.Press(Up)
        Screen.Paint('5. 01:00 PM')
        Screen.Assert(0xEBD5BF5BE7BF4821)
        Keyboard.Press(Up,10)
        Screen.Paint('6. 11:00 PM')
        Screen.Assert(0xB145A260BD49A1DC)
        Keyboard.Press(Up)
        Screen.Paint('7. 12:00 AM')
        Screen.Assert(0x19DF675B90685F2)
        Keyboard.Press(Down)
        Screen.Paint('8. 11:00 PM')
        Screen.Assert(0xB145A260BD49A1DC)
        Keyboard.Press(Down,10)
        Screen.Paint('9. 01:00 PM')
        Screen.Assert(0xEBD5BF5BE7BF4821)
        Keyboard.Press(Down)
        Screen.Paint('10. 12:00 PM')
        Screen.Assert(0x9D854A9EB065FAF)
        Keyboard.Press(Down)
        Screen.Paint('11. 11:00 AM')
        Screen.Assert(0x96524CCB86D71521)
        Keyboard.Press(Down,10)
        Screen.Paint('12. 01:00 AM')
        Screen.Assert(0x6C914F11E31D4DC)
        Keyboard.Press(Down)
        Screen.Paint('13. Back Initial State (12:00 AM)')
        Screen.Assert(0x19DF675B90685F2)

    ";
    App::new().size(Size::new(40, 8)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(00, 00, 00).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_hover() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0x83A02CBD3FA27F3C)
        Mouse.Move(3,2)
        Screen.Paint('2. Hover over hour')
        Screen.Assert(0x9165FB4ACE07083C)
        Mouse.Move(7,2)
        Screen.Paint('3. Hover over minute')
        Screen.Assert(0xD036C671CD4183C)
        Mouse.Move(10,4)
        Screen.Paint('4. Hover over second')
        Screen.Assert(0x131028AABF358BC)
        Mouse.Move(10,6)
        Screen.Paint('5. Hover over AM/PM')
        Screen.Assert(0x74ECDDBEE33D26BC)
        Mouse.Move(9,8)
        Screen.Paint('6. Hover over Seconds')
        Screen.Assert(0xD67CD5859044473C)
        Mouse.Move(12,8)
        Screen.Paint('7. Hover over AM/PM')
        Screen.Assert(0x688DCBBB5ADCA03C)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:7,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_hover_disabled() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(3,2)
        Screen.Paint('2. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(4,2)
        Screen.Paint('3. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(5,2)
        Screen.Paint('4. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(6,2)
        Screen.Paint('5. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(7,2)
        Screen.Paint('6. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(8,2)
        Screen.Paint('7. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(9,2)
        Screen.Paint('8. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(10,2)
        Screen.Paint('9. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(11,2)
        Screen.Paint('10. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(12,2)
        Screen.Paint('11. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(13,2)
        Screen.Paint('12. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(14,2)
        Screen.Paint('13. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Move(15,2)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let mut tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        );
        tp.set_enabled(false);
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_click_disabled() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(3,2,left)
        Screen.Paint('2. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(4,2,left)
        Screen.Paint('3. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(5,2,left)
        Screen.Paint('4. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(6,2,left)
        Screen.Paint('5. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(7,2,left)
        Screen.Paint('6. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(8,2,left)
        Screen.Paint('7. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(9,2,left)
        Screen.Paint('8. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(10,2,left)
        Screen.Paint('9. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(11,2,left)
        Screen.Paint('10. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(12,2,left)
        Screen.Paint('11. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(13,2,left)
        Screen.Paint('12. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(14,2,left)
        Screen.Paint('13. Hover (nothing happens)')
        Screen.Assert(0x75B2BA9BB5E7F1FE)
        Mouse.Click(15,2,left)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let mut tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        );
        tp.set_enabled(false);
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_click() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0x83A02CBD3FA27F3C)
        Mouse.Click(3,2,left)
        Screen.Paint('2. Click over hour')
        Screen.Assert(0x7789D00B3A71A68C)
        Mouse.Click(7,2,left)
        Screen.Paint('3. Click over minute')
        Screen.Assert(0x4B567FD49ED4D168)
        Mouse.Click(10,4,left)
        Screen.Paint('4. Click over second')
        Screen.Assert(0x611B56AAD489AD24)
        Mouse.Click(10,6,left)
        Screen.Paint('5. Click over AM/PM')
        Screen.Assert(0x65AB7C7FA7DE5904)
        Mouse.Click(9,8,left)
        Screen.Paint('6. Click over Seconds')
        Screen.Assert(0x459556EC8605D30C)
        Mouse.Click(12,8,left)
        Screen.Paint('7. Click over AM/PM')
        Screen.Assert(0x67B7DC6BBB8594A4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:7,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')
        Screen.Assert(0x2145A7390DE6C876)
        Mouse.Click(3,4,left)
        Screen.Paint('2. Click over hour')
        Screen.Assert(0x2145A7390DE6C876)
        Mouse.Scroll(3,4,down,1)
        Screen.Paint('3. [11]:34:56 AM')
        Screen.Assert(0xF94B1178150B8024)
        Mouse.Scroll(3,4,right,1)
        Screen.Paint('4. 11:[34]:56 AM')
        Screen.Assert(0x92D241E3DDF9B660)
        Mouse.Scroll(3,4,up,1)
        Screen.Paint('5. 11:[35]:56 AM')
        Screen.Assert(0x82DB3D673044AA15)
        Mouse.Scroll(3,4,right,2)
        Screen.Paint('6. 11:35:56 [AM]')
        Screen.Assert(0xC1D49D6F828BFAED)
        Mouse.Scroll(3,4,down,1)
        Screen.Paint('7. 11:35:56 [PM]')
        Screen.Assert(0x530048738DB2B7AC)
        Mouse.Scroll(3,4,left,1)
        Screen.Paint('8. 11:35:[56] PM')
        Screen.Assert(0x8F45804C5D0EFEF4)
        Mouse.Scroll(3,4,down,20)
        Screen.Paint('9. 11:35:[36] PM')
        Screen.Assert(0xF2C083E20A6F25F2)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State (12:35:57 PM)')
        Screen.Assert(0x680415F8F44A3404)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let mut tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        );
        let time = tp.time();
        assert_eq!(time, NaiveTime::from_hms_opt(12, 34, 56).unwrap());
        tp.set_time(NaiveTime::from_hms_opt(13, 35, 57).unwrap());
        let time = tp.time();
        assert_eq!(time, NaiveTime::from_hms_opt(13, 35, 57).unwrap());
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_navigate() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. [12]:34:56 PM')
        Screen.Assert(0x83A02CBD3FA27F3C)
        Keyboard.Press(Right)
        Screen.Paint('2. 12:[34]:56 PM')
        Screen.Assert(0x7CD91537680532B8)
        Keyboard.Press(Right)
        Screen.Paint('3. 12:34:[56] PM')
        Screen.Assert(0x459556EC8605D30C)
        Keyboard.Press(Right)
        Screen.Paint('4. 12:34:56 [PM]')
        Screen.Assert(0x67B7DC6BBB8594A4)
        Keyboard.Press(Left)
        Screen.Paint('5. 12:34:[56] PM')
        Screen.Assert(0x459556EC8605D30C)
        Keyboard.Press(Left)
        Screen.Paint('6. 12:[34]:56 PM')
        Screen.Assert(0x7CD91537680532B8)
        Keyboard.Press(Tab)
        Screen.Paint('7. [12]:34')
        Screen.Assert(0x7789D00B3A71A68C)
        Keyboard.Press(Right)
        Screen.Paint('8. 12:[34]')
        Screen.Assert(0x4B567FD49ED4D168)
        Keyboard.Press(Right)
        Screen.Paint('9. [12]:34')
        Screen.Assert(0x7789D00B3A71A68C)
        Keyboard.Press(Tab)
        Screen.Paint('10. [12]:34:56')
        Screen.Assert(0xD78F6C87E94E4D14)
        Keyboard.Press(Left)
        Screen.Paint('11. 12:34:[56]')
        Screen.Assert(0x611B56AAD489AD24)
        Keyboard.Press(Left)
        Screen.Paint('12. 12:[34]:56')
        Screen.Assert(0x32E38D9E69C17D40)
        Keyboard.Press(Tab)
        Screen.Paint('13. [12]:34 PM')
        Screen.Assert(0x15181D772142F434)
        Keyboard.Press(Right)
        Screen.Paint('14. 12:[34] PM')
        Screen.Assert(0x2EC560ACEDCEC8B8)
        Keyboard.Press(Right)
        Screen.Paint('15. 12:34 [PM]')
        Screen.Assert(0x65AB7C7FA7DE5904)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:7,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_change_time() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. [12]:34:56 PM')
        Screen.Assert(0x83A02CBD3FA27F3C)
        Keyboard.TypeText('0')
        Screen.Paint('2. [02]:34:56 PM')
        Screen.Assert(0xD8346764C90F384C)
        Cursor.Assert(4,8)
        Keyboard.Press(Tab)
        Screen.Paint('3. [12]:34')
        Screen.Assert(0x31E27232BB1AEC7C)
        Cursor.Assert(3,2)
        Keyboard.TypeText('2312')
        Screen.Paint('4. [23]:12')
        Screen.Assert(0x8E94DDEA55D3486E)
        Cursor.Assert(3,2)
        Keyboard.Press(Tab)
        Keyboard.TypeText('111')
        Screen.Paint('5. 11:[14]:56')
        Screen.Assert(0x10B2A67452174DE7)
        Cursor.Assert(7,4)
        Keyboard.TypeText('9')
        Screen.Paint('6. 11:19:[56] (nothing happens)')
        Screen.Assert(0xF9D4D25F0B3FA7A6)
        Cursor.Assert(9,4)
        Keyboard.Press(Right)
        Screen.Paint('7. [11]:19:56')
        Screen.Assert(0xDACE1E3FB44C23F6)
        Keyboard.TypeText('3')
        Screen.Paint('8. [11]:19:56 (nothing happens)')
        Screen.Assert(0xDACE1E3FB44C23F6)
        Keyboard.TypeText('19')
        Screen.Paint('9. 19:[19]:56')
        Screen.Assert(0x346D911F8B082ABE)
        Keyboard.Press(Left)
        Screen.Paint('10. [19]:19:56')
        Screen.Assert(0x108AB93793B66EFE)
        Keyboard.TypeText('2')
        // 2 is valid for the first digit, but 2 follow by 9 is not so it will be normalized to 23
        Screen.Paint('11. [23]:19:56')
        Screen.Assert(0x197F2C35E0E53D1B)
        Cursor.Assert(4,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:1,w:10"),
            timepicker::Flags::None,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:5,w:10"),
            timepicker::Flags::AMPM,
        ));
        w.add(TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 34, 56).unwrap(),
            layout!("x:1,y:7,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        ));
        w
    }).run().unwrap();
}

#[test]
fn check_increase_decrease_all() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State ([12]:35:56 PM)')
        Screen.Assert(0xEED06B87151F60D7)
        Keyboard.Press(Right)
        Screen.Paint('2. 12:[35]:56 PM')
        Screen.Assert(0x310B64668BFC170F)
        Keyboard.Press(Up,24)
        Screen.Paint('3. 12:[59]:56 PM')
        Screen.Assert(0x8FD62572B6007DBD)
        Keyboard.Press(Up,3)
        Screen.Paint('4. 12:[02]:56 PM')
        Screen.Assert(0x129B44CE9C58A5E3)
        Keyboard.Press(Down,2)
        Screen.Paint('5. 12:[00]:56 PM')
        Screen.Assert(0x42B8BD8E52E1C56D)
        Keyboard.Press(Right)
        Screen.Paint('6. 12:00:[56] PM')
        Screen.Assert(0xD3EB6464EB926369)
        Keyboard.Press(Up,4)
        Screen.Paint('7. 12:00:[00] PM')
        Screen.Assert(0xE0A2CAE753F97FE)
        Keyboard.Press(Down,3)
        Screen.Paint('8. 12:00:[57] PM')
        Screen.Assert(0x66A9A3A0283BFAD4)
        Keyboard.Press(Right)
        Screen.Paint('9. 12:00:57 [PM]')
        Screen.Assert(0x37FE294B74AD6CC0)
        Keyboard.Press(Up)
        Screen.Paint('10. 12:00:57 [AM]')
        Screen.Assert(0xE0D9634B57728281)
        Keyboard.Press(Up)
        Screen.Paint('11. 12:00:57 [PM]')
        Screen.Assert(0x37FE294B74AD6CC0)
        Keyboard.Press(Down)
        Screen.Paint('12. 12:00:57 [AM]')
        Screen.Assert(0xE0D9634B57728281)
        Keyboard.Press(Down)
        Screen.Paint('13. 12:00:57 [PM]')
        Screen.Assert(0x37FE294B74AD6CC0)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 35, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        );
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_type_all() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State ([12]:35:56)')
        Screen.Assert(0xB2A7252480733ACE)
        Keyboard.TypeText('070811')
        Screen.Paint('2. 07:08:11')
        Screen.Assert(0xEC277E0EFAB776F7)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 35, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        );
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_delete_digit() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State ([12]:35:56)')
        Screen.Assert(0xB2A7252480733ACE)
        Keyboard.TypeText('0')
        Screen.Paint('2. [02]:35:56')
        Screen.Assert(0xC5759BE5B8776213)
        Cursor.Assert(4,4)
        Keyboard.Press(Backspace)
        Screen.Paint('3. [02]:35:56')
        Screen.Assert(0xC5759BE5B8776213)
        Cursor.Assert(3,4)
        Keyboard.TypeText('2')
        Screen.Paint('4. [22]:35:56')
        Screen.Assert(0xFECE992CDAFDEDE5)
        Cursor.Assert(4,4)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 35, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds,
        );
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_navigate_rotate() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State ([12]:35:56 PM)')
        Screen.Assert(0xEED06B87151F60D7)
        Keyboard.Press(Left)
        Screen.Paint('2. 12:35:56 [PM]')
        Screen.Assert(0xA7CA1AB0DBDD600F)
        Keyboard.Press(Right)
        Screen.Paint('3. [12]:35:56 AM')
        Screen.Assert(0xEED06B87151F60D7)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let tp = TimePicker::with_time(
            NaiveTime::from_hms_opt(12, 35, 56).unwrap(),
            layout!("x:1,y:3,w:10"),
            timepicker::Flags::Seconds | timepicker::Flags::AMPM,
        );
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_create_with_string() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State ([12]:35:56 PM)')
        Screen.Assert(0xEED06B87151F60D7)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("TimePicker,d:fill");
        let tp = TimePicker::new("12:35:56", layout!("x:1,y:3,w:10"), timepicker::Flags::Seconds | timepicker::Flags::AMPM);
        w.add(tp);
        w
    }).run().unwrap();
}

#[test]
fn check_evnts() {
    #[Window(events=TimePickerEvents, internal: true)]
    struct MyWin {
        dp: Handle<TimePicker>,
    }

    impl MyWin {
        fn new() -> Self {
            let mut win = MyWin {
                base: window!("Time,a:c,w:25,h:6"),
                dp: Handle::None,
            };
            win.dp = win.add(timepicker!("'12:34:56',x:1,y:1,w:19"));
            win
        }
    }

    impl TimePickerEvents for MyWin {
        fn on_time_changed(&mut self, _handle: Handle<TimePicker>, time: chrono::prelude::NaiveTime) -> EventProcessStatus {
            self.set_title(&format!("Time: {time}"));
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State [12]:34')
        Screen.Assert(0xE14433DB3BE2DA17)
        Keyboard.Press(Left)
        Screen.Paint('2. 12:[34]')
        Screen.Assert(0x16913030333D59A3)
        Keyboard.Press(Up)
        Screen.Paint('3. 12:[35], window title: 12:35:56')
        Screen.Assert(0x9C908069A5296212)
        Keyboard.Press(Right)
        Screen.Paint('4. [12]:35')
        Screen.Assert(0xC769305066B41072)
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(MyWin::new).run().unwrap();
}
