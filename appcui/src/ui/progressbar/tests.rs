use crate::prelude::*;

#[test]
fn check_view_zero() {
    let script = "
        { screen.visible = false }
        Screen.Paint('0%')   
        Screen.Assert(0x1CB2372527F63465)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let p = ProgressBar::new(100,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_view_50() {
    let script = "
        { screen.visible = false }
        Screen.Paint('50%')   
        Screen.Assert(0xB55672AEE746FC88)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(500,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        p.update_progress(250);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_view_85_and_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Running...  85%')   
        Screen.Assert(0xC5FB66591549844C)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(500,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        p.update_progress(425);
        p.update_text("Running...");
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_view_100_and_text() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Completed  100%')   
        Screen.Assert(0x6684876DD9D4CEAD)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(500,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        p.update_progress(600);
        p.update_text("Completed");
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_view_0_items() {
    let script = "
        { screen.visible = false }
        Screen.Paint('---%')   
        Screen.Assert(0x638F828C63689B2C)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let p = ProgressBar::new(0,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        w.add(p);
        w
    }).run().unwrap();
}


#[test]
fn check_methods() {
    let script = "
        { screen.visible = false }
        Screen.Paint('2%')   
        Screen.Assert(0xED37B7847F40AB5B)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(0,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        p.reset(100);
        p.update_progress(2);
        assert_eq!(p.processed(),2);
        assert_eq!(p.count(),100);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_large_number_of_items() {
    let script = "
        { screen.visible = false }
        Screen.Paint('99%')   
        Screen.Assert(0x5ACEE3CF7DDDB08C)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(u64::MAX,layout!("x:1,y:1,w:20"), progressbar::Flags::None);
        p.update_progress(0xFFFF_FFFF_FFFF_FFF0);
        assert_eq!(p.processed(),0xFFFF_FFFF_FFFF_FFF0);
        assert_eq!(p.count(),0xFFFF_FFFF_FFFF_FFFF);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_show_eta_for_no_items() {
    let script = "
        { screen.visible = false }
        Screen.Paint('0% + eta')   
        Screen.Assert(0x47E85613777BE97)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(u64::MAX,layout!("x:1,y:1,w:36,h:2"), progressbar::Flags::None);
        p.update_progress(0);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_show_eta() {
    let script = "
        { screen.visible = false }
        Screen.Paint('20% + 00:02:40')   
        Screen.Assert(0xE6AB2456FCAA33CE)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(10,layout!("x:1,y:1,w:36,h:2"), progressbar::Flags::None);
        p.update_progress(2);
        p.update_eta_with_elapsed_time(40);
        // 40 seconds for 2 items -> remaining is 160 seconds for the rest of the 8 items
        // should print 2 min and 40 sec
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_show_eta_more_than_one_week() {
    let script = "
        { screen.visible = false }
        Screen.Paint('10% + >1 week')   
        Screen.Assert(0xE238233C43771F70)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(10,layout!("x:1,y:1,w:36,h:2"), progressbar::Flags::None);
        p.update_progress(1);
        p.update_eta_with_elapsed_time(300000);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_show_eta_one_day() {
    let script = "
        { screen.visible = false }
        Screen.Paint('50% + >1 day')   
        Screen.Assert(0xC976C1D0A758949)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(10,layout!("x:1,y:1,w:36,h:2"), progressbar::Flags::None);
        p.update_progress(5);
        p.update_eta_with_elapsed_time(87400);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_show_eta_four_day() {
    let script = "
        { screen.visible = false }
        Screen.Paint('20% + >4 days')   
        Screen.Assert(0x699487060EFC4429)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = Window::new("Title", layout!("a:c,w:40,h:9"), window::Flags::None);
        let mut p = ProgressBar::new(10,layout!("x:1,y:1,w:36,h:2"), progressbar::Flags::None);
        p.update_progress(2);
        p.update_eta_with_elapsed_time(87400);
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xF35890A91AA2DA45)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        let mut c = progressbar!("value: 2, x:1,y:1,w:36,h:2, total: 10, text: 'Running...'");
        c.update_eta_with_elapsed_time(1);
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_hide_percentage() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Just running... (20% is not printed), eta is 4 seconds')   
        Screen.Assert(0xA5C51B4854FAD972)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        let mut c = progressbar!("value: 2, x:1,y:1,w:36,h:2, total: 10, text: 'Running...', flags: HidePercentage");
        c.update_eta_with_elapsed_time(1);
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_paused() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Just running... (20% is not printed), and paused')   
        Screen.Assert(0x6316D1E95B82EFCB)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        let c = progressbar!("value: 2, x:1,y:1,w:36,h:2, total: 10, text: 'Running...', paused: true");
        assert!(c.is_paused());
        w.add(c);
        w
    }).run().unwrap();
}

#[test]
fn check_resume() {
    let script = "
        { screen.visible = false }
        Screen.Paint('50%, Running... text and 10 sec ETA')    
        Screen.Assert(0x560946B21ADA059E)   
    ";
    App::new().size(Size::new(60, 11)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:9");
        let mut c = progressbar!("value: 2, x:1,y:1,w:36,h:2, total: 10, text: 'Running...', paused: true");
        c.update_progress(5); // should call resume
        c.update_eta_with_elapsed_time(10);
        assert!(!c.is_paused());
        w.add(c);
        w
    }).run().unwrap();
}