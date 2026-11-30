use crate::prelude::*;

#[test]
fn check_panel_with_border() {
    let script = "
        { screen.visible = false }
        // we should see something like: ┌─ Options ────┐┌─ Optio… ─┐┌─ Options ─┐┌─ Opt… ─┐┌─ O… ─┐┌─────┐┌──────┐
        //                               ┌─ Inactive panel ───────────────────────────────────────────────────────┐
        Screen.Paint('Border panel')   
        Screen.Assert(0xDE639472091C422)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(Panel::with_type("Options", layout!("x:1,y:1,w:16,h:4"), panel::Type::Border));
        w.add(Panel::with_type("Options", layout!("x:17,y:1,w:12,h:4"), panel::Type::Border));
        w.add(Panel::with_type("Options", layout!("x:29,y:1,w:13,h:4"), panel::Type::Border));
        w.add(Panel::with_type("Options", layout!("x:42,y:1,w:10,h:4"), panel::Type::Border));
        w.add(Panel::with_type("Options", layout!("x:52,y:1,w:8,h:4"), panel::Type::Border));
        w.add(Panel::with_type("Options", layout!("x:60,y:1,w:7,h:4"), panel::Type::Border));
        w.add(Panel::with_type("", layout!("x:67,y:1,w:8,h:4"), panel::Type::Border));
        let mut inactive_panel = Panel::with_type("Inactive panel",layout!("x:1,y:5,w:74,h:4"),panel::Type::Border);
        inactive_panel.set_enabled(false);
        w.add(inactive_panel);
        w
    }).run().unwrap();
}
#[test]
fn check_panel_with_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Border panel & Inactive panel')   
        Screen.Assert(0xAB475871E6A0AD8A)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(panel!("Options,x:1,y:1,w:16,h:4"));
        w.add(panel!("caption:'Inactive panel',x:1,y:5,w:74,h:4,type:Border,enabled:false"));
        w
    }).run().unwrap();
}

#[test]
fn check_panel_with_macro_no_title() {
    let script = "
        { screen.visible = false }
        Screen.Paint('No title panel')   
        Screen.Assert(0x4718D94609DBF8B4)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(panel!("l:1,r:1,t:1,b:1"));
        w
    }).run().unwrap();
}

#[test]
fn check_panel_with_page() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Page panel')   
        Screen.Assert(0xBF28919C860D0024)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(Panel::with_type("Options", layout!("x:1,y:1,w:16,h:4"), panel::Type::Page));
        w.add(Panel::with_type("Options", layout!("x:18,y:1,w:12,h:4"), panel::Type::Page));
        w.add(Panel::with_type("Options", layout!("x:31,y:1,w:13,h:4"), panel::Type::Page));
        w.add(Panel::with_type("Options", layout!("x:50,y:1,w:10,h:4"), panel::Type::Page));
        let mut inactive_panel = Panel::with_type("Inactive panel",layout!("x:1,y:5,w:74,h:4"),panel::Type::Page);
        inactive_panel.set_enabled(false);
        w.add(inactive_panel);
        w
    }).run().unwrap();
}
#[test]
fn check_panel_with_window() {
    let script = "
        { screen.visible = false }
        // we should see something like: ┌─── Options ──┐┌─ Optio… ─┐┌─ Options ─┐┌─ Opt… ─┐┌─ O… ─┐┌─────┐┌──────┐
        //                               ┌──────────────────────────── Inactive panel ────────────────────────────┐ 
        Screen.Paint('window panel')   
        Screen.Assert(0x48A952908E22B5CA)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(Panel::with_type("Options", layout!("x:1,y:1,w:16,h:4"), panel::Type::Window));
        w.add(Panel::with_type("Options", layout!("x:17,y:1,w:12,h:4"), panel::Type::Window));
        w.add(Panel::with_type("Options", layout!("x:29,y:1,w:13,h:4"), panel::Type::Window));
        w.add(Panel::with_type("Options", layout!("x:42,y:1,w:10,h:4"), panel::Type::Window));
        w.add(Panel::with_type("Options", layout!("x:52,y:1,w:8,h:4"), panel::Type::Window));
        w.add(Panel::with_type("Options", layout!("x:60,y:1,w:7,h:4"), panel::Type::Window));
        w.add(Panel::with_type("", layout!("x:67,y:1,w:8,h:4"), panel::Type::Window));
        let mut inactive_panel = Panel::with_type("Inactive panel",layout!("x:1,y:5,w:74,h:4"),panel::Type::Window);
        inactive_panel.set_enabled(false);
        w.add(inactive_panel);
        w
    }).run().unwrap();
}

#[test]
fn check_panel_with_topbar() {
    let script = "
        { screen.visible = false }
        Screen.Paint('TopBar panel')   
        Screen.Assert(0x77A2D12C49F335CE)   
    ";
    App::new().size(Size::new(90, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:88,h:11");
        w.add(Panel::with_type("Options", layout!("x:1,y:1,w:16,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("Options", layout!("x:18,y:1,w:12,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("Options", layout!("x:31,y:1,w:13,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("Options", layout!("x:45,y:1,w:10,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("Options", layout!("x:56,y:1,w:8,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("Options", layout!("x:65,y:1,w:7,h:4"), panel::Type::TopBar));
        w.add(Panel::with_type("", layout!("x:73,y:1,w:8,h:4"), panel::Type::TopBar));
        let mut inactive_panel = Panel::with_type("Inactive panel",layout!("x:1,y:5,w:84,h:4"),panel::Type::TopBar);
        inactive_panel.set_enabled(false);
        w.add(inactive_panel);
        w
    }).run().unwrap();
}

#[test]
fn check_panel_add_controls() {
    let script = "
        { screen.visible = false }
        Screen.Paint('focus on checkbox')   
        Screen.Assert(0x6B19FDCD55FD95BA)
        Keyboard.Press(Tab)
        Screen.Paint('focus on but-1')   
        Screen.Assert(0x85CDF462A05261BE)
        Keyboard.Press(Tab)
        Screen.Paint('focus on <some option> checkbox')   
        Screen.Assert(0x3A38555BCB031722)
        Keyboard.Press(Tab)
        Screen.Paint('focus on but-2')   
        Screen.Assert(0x794498E2F096BECB)
        Keyboard.Press(Tab)
        Screen.Paint('focus on checkbox (again)')   
        Screen.Assert(0x6B19FDCD55FD95BA)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards: focus on but-2')   
        Screen.Assert(0x794498E2F096BECB)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards: focus on <some option> checkbox')   
        Screen.Assert(0x3A38555BCB031722)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards: focus on but-1')   
        Screen.Assert(0x85CDF462A05261BE)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Back to start')   
        Screen.Assert(0x6B19FDCD55FD95BA)
    ";
    App::new().size(Size::new(60, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:40,h:11");
        let mut p = panel!("Controls,l:1,t:1,r:1,h:6");
        p.add(button!("but-1,x:1,y:1,w:10,type:flat"));
        p.add(checkbox!("'Some option',x:1,y:2,w:15"));
        p.add(button!("but-2,x:20,y:1,w:10"));
        w.add(p);
        w.add(checkbox!("'option outside panel',x:1,y:8,w:35,checked:true"));
        w
    }).run().unwrap();
}

#[test]
fn check_panel_navigate() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Focus: button (11) (initial state)')   
        Screen.Assert(0x250A86FF5B2DE3B5)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (12)')   
        Screen.Assert(0x6EFE19BE6FB9DAB9)
        Keyboard.Press(Tab)
        // we will skip buttons 13,14 and 15 that are inactive
        Screen.Paint('Focus: button (16)')   
        Screen.Assert(0x40081ECFB94F6B1)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (17)')   
        Screen.Assert(0x838352A7081D9CD1)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (1)')   
        Screen.Assert(0xA6EEFE23A11FAE35)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (2)')   
        Screen.Assert(0x14E5F43F047C86B1)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (3)')   
        Screen.Assert(0xB1058BEE8BCB0171)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (4)')   
        Screen.Assert(0xA7AC355CF0DF9B75)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (5)')   
        Screen.Assert(0x832C9AB6555DB9D5)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (6)')   
        Screen.Assert(0xA33577C3EBE688B1)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (7)')   
        Screen.Assert(0xAF8A6C6B0936C4B9)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (8)')   
        Screen.Assert(0x631DA185E82FF475)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (9)')   
        Screen.Assert(0xFCDDDE9C513587A5)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (10)')   
        Screen.Assert(0xBE87E6DF332D1125)
        Keyboard.Press(Tab)
        Screen.Paint('Focus: button (11) - back to start')   
        Screen.Assert(0x250A86FF5B2DE3B5)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (10)')   
        Screen.Assert(0xBE87E6DF332D1125)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (9)')   
        Screen.Assert(0xFCDDDE9C513587A5)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (8)')   
        Screen.Assert(0x631DA185E82FF475)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (7)')   
        Screen.Assert(0xAF8A6C6B0936C4B9)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (6)')   
        Screen.Assert(0xA33577C3EBE688B1)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (5)')   
        Screen.Assert(0x832C9AB6555DB9D5)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (4)')   
        Screen.Assert(0xA7AC355CF0DF9B75)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (3)')   
        Screen.Assert(0xB1058BEE8BCB0171)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (2)')   
        Screen.Assert(0x14E5F43F047C86B1)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (1)')   
        Screen.Assert(0xA6EEFE23A11FAE35)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (17)')   
        Screen.Assert(0x838352A7081D9CD1)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (16)')   
        Screen.Assert(0x40081ECFB94F6B1)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (12)')   
        Screen.Assert(0x6EFE19BE6FB9DAB9)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('Backwards -> Focus: button (11) (initial state)')   
        Screen.Assert(0x250A86FF5B2DE3B5)
    ";
    App::new().size(Size::new(80, 22)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:70,h:20");
        let mut p1 = panel!("Controls,l:1,t:1,r:1,h:8");
        let mut p2 = panel!("Layer-2,l:1,t:0,r:30,b:0");
        let mut p3 = panel!("Layer-3,l:46,t:0,r:1,b:0");
        p2.add(button!("1,x:1,y:1,w:10,type:flat"));
        p2.add(button!("2,x:1,y:3,w:10,type:flat"));
        p2.add(button!("3,x:12,y:1,w:10,type:flat"));
        p2.add(button!("4,x:12,y:3,w:10,type:flat"));
        p1.add(p2);
        p1.add(button!("5,x:35,y:1,w:10,type:flat"));
        p1.add(button!("6,x:35,y:3,w:10,type:flat"));
        p3.add(button!("7,x:1,y:1,w:10,type:flat"));
        p3.add(button!("8,x:1,y:3,w:10,type:flat"));
        p1.add(p3);
        w.add(p1);
        w.add(button!("9,x:1,y:10,w:10,type:flat"));
        w.add(button!("10,x:1,y:12,w:10,type:flat"));
        w.add(button!("11,x:1,y:14,w:10,type:flat"));
        let mut p4 = panel!("Layer-4,l:12,t:10,r:1,b:0");
        let mut p5 = panel!("Layer-5,l:1,t:0,w:14,b:0");
        p5.add(button!("12,x:1,y:1,w:10,type:flat"));
        p5.add(button!("13,x:1,y:3,w:10,type:flat,enabled:false"));   
        p4.add(p5);
        let mut p6 = panel!("Inactives,l:15,t:0,w:14,b:0");
        p6.add(button!("14,x:1,y:1,w:10,type:flat,enabled:false"));
        p6.add(button!("15,x:1,y:3,w:10,type:flat,enabled:false"));   
        p4.add(p6);
        p4.add(button!("16,x:32,y:1,w:10,type:flat"));
        p4.add(button!("17,x:32,y:3,w:10,type:flat"));   
        w.add(p4);
        w
    }).run().unwrap();    
}

#[test]
fn check_panel_navigate_keys() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Focus: button (11) (initial state)')   
        Screen.Assert(0x250A86FF5B2DE3B5)
        Keyboard.Press(Up)
        Screen.Paint('Focus: button (10)')   
        Screen.Assert(0xBE87E6DF332D1125)
        Keyboard.Press(Ctrl+Up)
        Screen.Paint('Focus: button (9)')   
        Screen.Assert(0xFCDDDE9C513587A5)
        Keyboard.Press(Alt+Up)
        Screen.Paint('Focus: button (2)')   
        Screen.Assert(0x14E5F43F047C86B1)
        Keyboard.Press(Right)
        Screen.Paint('Focus: button (4)')   
        Screen.Assert(0xA7AC355CF0DF9B75)
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('Focus: button (6)')   
        Screen.Assert(0xA33577C3EBE688B1)
        Keyboard.Press(Alt+Right)
        Screen.Paint('Focus: button (7)')   
        Screen.Assert(0xAF8A6C6B0936C4B9)
        Keyboard.Press(Down)
        Screen.Paint('Focus: button (8)')   
        Screen.Assert(0x631DA185E82FF475)
        Keyboard.Press(Ctrl+Down)
        Screen.Paint('Focus: button (16)')   
        Screen.Assert(0x40081ECFB94F6B1)
        Keyboard.Press(Alt+Down)
        Screen.Paint('Focus: button (17)')   
        Screen.Assert(0x838352A7081D9CD1)
        Keyboard.Press(Left)
        Screen.Paint('Focus: button (12)')   
        Screen.Assert(0x6EFE19BE6FB9DAB9)
        Keyboard.Press(Left)
        Screen.Paint('Focus: button (10)')   
        Screen.Assert(0xBE87E6DF332D1125)
    ";
    App::new().size(Size::new(80, 22)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:70,h:20");
        let mut p1 = panel!("Controls,l:1,t:1,r:1,h:8");
        let mut p2 = panel!("Layer-2,l:1,t:0,r:30,b:0");
        let mut p3 = panel!("Layer-3,l:46,t:0,r:1,b:0");
        p2.add(button!("1,x:1,y:1,w:10,type:flat"));
        p2.add(button!("2,x:1,y:3,w:10,type:flat"));
        p2.add(button!("3,x:12,y:1,w:10,type:flat"));
        p2.add(button!("4,x:12,y:3,w:10,type:flat"));
        p1.add(p2);
        p1.add(button!("5,x:35,y:1,w:10,type:flat"));
        p1.add(button!("6,x:35,y:3,w:10,type:flat"));
        p3.add(button!("7,x:1,y:1,w:10,type:flat"));
        p3.add(button!("8,x:1,y:3,w:10,type:flat"));
        p1.add(p3);
        w.add(p1);
        w.add(button!("9,x:1,y:10,w:10,type:flat"));
        w.add(button!("10,x:1,y:12,w:10,type:flat"));
        w.add(button!("11,x:1,y:14,w:10,type:flat"));
        let mut p4 = panel!("Layer-4,l:12,t:10,r:1,b:0");
        let mut p5 = panel!("Layer-5,l:1,t:0,w:14,b:0");
        p5.add(button!("12,x:1,y:1,w:10,type:flat"));
        p5.add(button!("13,x:1,y:3,w:10,type:flat,enabled:false"));   
        p4.add(p5);
        let mut p6 = panel!("Inactives,l:15,t:0,w:14,b:0");
        p6.add(button!("14,x:1,y:1,w:10,type:flat,enabled:false"));
        p6.add(button!("15,x:1,y:3,w:10,type:flat,enabled:false"));   
        p4.add(p6);
        p4.add(button!("16,x:32,y:1,w:10,type:flat"));
        p4.add(button!("17,x:32,y:3,w:10,type:flat"));   
        w.add(p4);
        w
    }).run().unwrap();    
}

#[test]
fn check_panel_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Border panel -> New title')   
        Screen.Assert(0x226838AC6C4DC67)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        let mut p = panel!("Options,x:1,y:1,w:16,h:4");
        assert_eq!(p.panel_type(), panel::Type::Border);
        assert_eq!(p.title(), "Options");
        p.set_title("New title");
        assert_eq!(p.title(), "New title");    
        w.add(p);
        w
    }).run().unwrap();
}

#[test]
fn check_panel_raised() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Raised panel with title')   
        Screen.Assert(0xB83F9EDE2216F153)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(panel!("Options,x:1,y:1,w:16,h:4,type: raised"));
        w
    }).run().unwrap();
}

#[test]
fn check_panel_sunken() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Raised panel with title')   
        Screen.Assert(0xCFA5AD06480D095C)   
    ";
    App::new().size(Size::new(80, 13)).debug_script(script).window(|| {
        let mut w = window!("Title,a:c,w:78,h:11");
        w.add(panel!("Options,x:1,y:1,w:16,h:4,type: sunken"));
        w
    }).run().unwrap();
}