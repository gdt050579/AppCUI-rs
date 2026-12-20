use crate::system::{timer::TimerManager, Handle, Timer};

use super::Command;

#[test]
fn check_command_interval() {
    assert_eq!(Command::None.iterval(),None);
    assert_eq!(Command::Start(100).iterval(),Some(100));
    assert_eq!(Command::SetInterval(200).iterval(),Some(200));
    assert_eq!(Command::Stop.iterval(),None);
    assert_eq!(Command::Pause.iterval(),None);
    assert_eq!(Command::Resume.iterval(),None);    
}

#[test]
fn check_timer_manager_allocate_for() {
    let mut timer_manager = TimerManager::new(4);
    let h = timer_manager.allocate_for(Handle::new(100));
    assert_eq!(h.index(), 0);
    let h = timer_manager.allocate_for(Handle::new(100));
    assert_eq!(h.index(), 1);
    let h = timer_manager.allocate_for(Handle::new(100));
    assert_eq!(h.index(), 2);
    let h = timer_manager.allocate_for(Handle::new(100));
    assert_eq!(h.index(), 3);
    let h = timer_manager.allocate_for(Handle::new(100));
    assert!(h.is_none());
    // timer_manager.terminate_thread(2);
    // let h = timer_manager.allocate_for(Handle::new(100));
    // assert_eq!(h.index(), 2);
}

#[test]
fn check_timer_manager_control_handle() {
    let mut timer_manager = TimerManager::new(4);
    let ch = Handle::<()>::new(100);
    let _ = timer_manager.allocate_for(ch);
    assert_eq!(timer_manager.control_handle(0), ch);
    assert!(timer_manager.control_handle(1).is_none());
    assert!(timer_manager.control_handle(100).is_none());
}


#[test]
fn check_timer_manager_index_mut() {
    let mut timer_manager = TimerManager::new(4);
    let ch = Handle::<()>::new(100);
    let _ = timer_manager.allocate_for(ch);
    assert!(timer_manager.index_mut(0).is_some());
    assert!(timer_manager.index_mut(1).is_none());
    assert!(timer_manager.index_mut(100).is_none());
}

#[test]
fn check_timer_manager_get_mut() {
    let mut timer_manager = TimerManager::new(4);
    let ch = Handle::<()>::new(100);
    let h_timer = timer_manager.allocate_for(ch);
    assert!(timer_manager.get_mut(h_timer).is_some());
    assert!(timer_manager.get_mut(Handle::<Timer>::new(200)).is_none());
}

#[test]
fn check_update_control_handle() {
    let mut timer_manager = TimerManager::new(4);
    let ch = Handle::<()>::new(100);
    let new_ch = Handle::<()>::new(200);
    let h_timer = timer_manager.allocate_for(ch);
    // valid request (but will change nothing)
    timer_manager.update_control_handle(h_timer, new_ch);
    // invalid request
    timer_manager.update_control_handle(Handle::<Timer>::new(200), new_ch);

    let t = timer_manager.get_mut(h_timer).unwrap();
    assert_eq!(t.handle(), h_timer);
    // the control handle was not changed because it was already set up when the control was created
    assert_eq!(t.control_handle(), ch);
    // the timer is ready (because it has a control handle)
    assert!(t.is_ready());
}

#[test]
fn check_update_control_handle_init_with_none() {
    let mut timer_manager = TimerManager::new(4);
    let new_ch = Handle::<()>::new(200);
    let h_timer = timer_manager.allocate_for(Handle::None);
    let t = timer_manager.get_mut(h_timer).unwrap();
    // timer is not ready because it DOES not have a control handle
    assert!(!t.is_ready());
    // valid request (this will change the control handle)
    timer_manager.update_control_handle(h_timer, new_ch);
    // invalid request
    timer_manager.update_control_handle(Handle::<Timer>::new(200), new_ch);

    let t = timer_manager.get_mut(h_timer).unwrap();
    assert_eq!(t.handle(), h_timer);
    // the control handle was changed to new_ch
    assert_eq!(t.control_handle(), new_ch);
    // now the timer is ready (because it has a control handle)
    assert!(t.is_ready());
}
#[test]
fn check_simulated_timer_events() {
    use crate::prelude::*;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    // P = pause, R = resume, S = start again (the tick counter restarts from 0), X = stop
    #[CustomControl(overwrite = OnPaint+OnKeyPressed, events = TimerEvents, internal = true)]
    struct Ticker {
        last: u64,
        log: Arc<Mutex<Vec<String>>>,
    }
    impl Ticker {
        fn new(log: Arc<Mutex<Vec<String>>>) -> Self {
            let mut t = Self {
                base: ControlBase::new(layout!("x:0,y:0,w:100%,h:100%"), true),
                last: 0,
                log,
            };
            if let Some(timer) = t.timer() {
                timer.start(Duration::from_millis(100));
            }
            t
        }
        fn record(&self, text: String) -> EventProcessStatus {
            self.log.lock().unwrap().push(text);
            EventProcessStatus::Processed
        }
    }
    impl OnPaint for Ticker {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(char!("' ',white,black"));
            surface.write_string(0, 0, &format!("Ticks: {}", self.last), charattr!("white,black"), false);
        }
    }
    impl OnKeyPressed for Ticker {
        fn on_key_pressed(&mut self, key: Key, _character: char) -> EventProcessStatus {
            if let Some(timer) = self.timer() {
                match key.value() {
                    key!("P") => timer.pause(),
                    key!("R") => timer.resume(),
                    key!("S") => timer.start(Duration::from_millis(100)),
                    key!("X") => timer.stop(),
                    _ => return EventProcessStatus::Ignored,
                }
                return EventProcessStatus::Processed;
            }
            EventProcessStatus::Ignored
        }
    }
    impl TimerEvents for Ticker {
        fn on_start(&mut self) -> EventProcessStatus {
            self.last = 0;
            self.record("start".to_string())
        }
        fn on_resume(&mut self, ticks: u64) -> EventProcessStatus {
            self.record(format!("resume {ticks}"))
        }
        fn on_pause(&mut self, ticks: u64) -> EventProcessStatus {
            self.record(format!("pause {ticks}"))
        }
        fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
            self.last = ticks;
            self.record(format!("update {ticks}"))
        }
    }

    let script = "
        { screen.visible = false }
        Screen.Paint('1. Started: Ticks: 0')
        Screen.Assert(0x818367350789458F)
        Timer.Assert(running, 0)
        Timer.Assert(running, all)
        Timer.Assert(stopped, 1)
        Timer.Tick(3)
        Screen.Paint('2. Ticks: 3')
        Screen.Assert(0xF3113A67471411AC)
        Keyboard.Press(P)
        Timer.Assert(paused, 0)
        Timer.Assert(paused, all)
        Timer.Tick(5)
        Screen.Paint('3. Paused: still Ticks: 3')
        Screen.Assert(0xF3113A67471411AC)
        Keyboard.Press(R)
        Timer.Assert(running, 0)
        Timer.Tick(2)
        Screen.Paint('4. Resumed: Ticks: 5')
        Screen.Assert(0xD67B04D3AABC048E)
        Keyboard.Press(S)
        Timer.Tick(1)
        Screen.Paint('5. Started again: Ticks: 1')
        Screen.Assert(0x5690B6D90A2CF122)
        Keyboard.Press(X)
        Timer.Assert(stopped, 0)
        Timer.Assert(stopped, all)
        Timer.Tick(4)
    ";
    let log = Arc::new(Mutex::new(Vec::new()));
    let ticker_log = log.clone();
    App::new()
        .size(Size::new(30, 10))
        .debug_script(script)
        .window(move || {
            let mut w = window!("Timer,a:c,w:20,h:3");
            w.add(Ticker::new(ticker_log.clone()));
            w
        })
        .run()
        .unwrap();
    assert_eq!(
        log.lock().unwrap().as_slice(),
        [
            "start", "update 1", "update 2", "update 3", "pause 3", "resume 3", "update 4", "update 5", "start", "update 1"
        ]
    );
}

#[test]
fn check_simulated_timer_paused_by_another_timer() {
    use crate::prelude::*;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    // the window's timer (allocated first, slot 0) pauses the child's timer (slot 1) on its second tick;
    // within that same Timer.Tick round the child must not receive a tick any more
    #[CustomControl(overwrite = OnPaint, events = TimerEvents, internal = true)]
    struct Child {
        log: Arc<Mutex<Vec<String>>>,
    }
    impl Child {
        fn new(log: Arc<Mutex<Vec<String>>>) -> Self {
            let mut c = Self {
                base: ControlBase::new(layout!("x:0,y:0,w:100%,h:100%"), true),
                log,
            };
            if let Some(timer) = c.timer() {
                timer.start(Duration::from_millis(100));
            }
            c
        }
    }
    impl OnPaint for Child {
        fn on_paint(&self, surface: &mut Surface, _theme: &Theme) {
            surface.clear(char!("' ',white,black"));
        }
    }
    impl TimerEvents for Child {
        fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
            self.log.lock().unwrap().push(format!("child update {ticks}"));
            EventProcessStatus::Processed
        }
        fn on_pause(&mut self, ticks: u64) -> EventProcessStatus {
            self.log.lock().unwrap().push(format!("child pause {ticks}"));
            EventProcessStatus::Processed
        }
    }

    #[Window(events = TimerEvents, internal = true)]
    struct Controller {
        child: Handle<Child>,
        log: Arc<Mutex<Vec<String>>>,
    }
    impl Controller {
        fn new(log: Arc<Mutex<Vec<String>>>) -> Self {
            let mut w = Self {
                base: Window::new("Timers", layout!("a:c,w:20,h:5"), window::Flags::None),
                child: Handle::None,
                log: log.clone(),
            };
            if let Some(timer) = w.timer() {
                timer.start(Duration::from_millis(100));
            }
            w.child = w.add(Child::new(log));
            w
        }
    }
    impl TimerEvents for Controller {
        fn on_update(&mut self, ticks: u64) -> EventProcessStatus {
            self.log.lock().unwrap().push(format!("window update {ticks}"));
            if ticks == 2 {
                let h = self.child;
                if let Some(timer) = self.control_mut(h).and_then(|c| c.timer()) {
                    timer.pause();
                }
            }
            EventProcessStatus::Processed
        }
    }

    let script = "
        { screen.visible = false }
        Timer.Tick(3)
    ";
    let log = Arc::new(Mutex::new(Vec::new()));
    let window_log = log.clone();
    App::new()
        .size(Size::new(30, 10))
        .debug_script(script)
        .window(move || Controller::new(window_log.clone()))
        .run()
        .unwrap();
    assert_eq!(
        log.lock().unwrap().as_slice(),
        ["window update 1", "child update 1", "window update 2", "child pause 1", "window update 3"]
    );
}
