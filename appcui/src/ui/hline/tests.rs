use hline::Flags;

use crate::prelude::*;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xC5491A50D5507086)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(HLine::new("", layout!("x:1,y:1,w:10"), Flags::None));
        w.add(HLine::new("TestLine", layout!("x:1,y:3,w:30"), Flags::DoubleLine | Flags::HasTitle));
        w
    }).run().unwrap();
}

#[test]
fn check_title_too_large() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x50E2B35DE67D69AB)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(HLine::new("ThisIsAVeryLargeTitle", layout!("x:1,y:3,w:20"), Flags::DoubleLine | Flags::HasTitle));
        w
    }).run().unwrap();
}


#[test]
fn check_title_with_line_too_small() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x9E92EA6BBE2344EA)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(HLine::new("ThisIsAVeryLargeTitle", layout!("x:1,y:3,w:4"), Flags::DoubleLine | Flags::HasTitle));
        w
    }).run().unwrap();
}

#[test]
fn check_create_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xC5491A50D5507086)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(hline!("x:1,y:1,w:10"));
        w.add(hline!("TestLine,x:1,y:3,w:30,flags:DoubleLine+HasTitle"));
        w
    }).run().unwrap();
}

#[test]
fn check_apis() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0xC5491A50D5507086)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(hline!("x:1,y:1,w:10"));
        let mut l = hline!("TT,x:1,y:3,w:30,flags:DoubleLine+HasTitle");
        assert_eq!(l.title(),"TT");
        l.set_title("TestLine");
        w.add(l);
        w
    }).run().unwrap();
}

#[test]
fn check_merge_borders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')
        Screen.Assert(0x5E3EBF28EA9681D8)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:8,flags:Sizeable");

        w.add(HLine::new("", layout!("x:0,y:1,w:100%"), Flags::MergeBorders));
        w.add(HLine::new("TestLine", layout!("x:0,y:3,w:100%"), Flags::DoubleLine | Flags::HasTitle | Flags::MergeBorders));
        w
    }).run().unwrap();
}