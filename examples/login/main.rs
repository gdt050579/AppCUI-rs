use appcui::prelude::*;

struct LoginResponse{
    username: String,
    password: String,
    remember_me: bool
}

#[ModalWindow(events = ButtonEvents+PasswordEvents+WindowEvents, response=LoginResponse)]
struct MyWin {
    u: Handle<TextField>,
    p: Handle<Password>,
    b_ok: Handle<Button>,
    b_cancel: Handle<Button>,
    remember_me: Handle<CheckBox>
}

impl MyWin {
    fn new() -> Self {
        let mut win = MyWin {
            base: ModalWindow::new("Login", layout!("a:c, w:40, h:12"), window::Flags::None),
            u: Handle::None,
            p: Handle::None,
            b_ok: Handle::None,
            b_cancel: Handle::None,
            remember_me: Handle::None
        };

        win.add(label!("'Username', x:1,y:1,w:36,h:1"));
        win.u = win.add(textfield!("x:1,y:2,w:36,h:1"));

        win.add(label!("'Password:',x:1,y:3,w:36,h:1"));
        win.p = win.add(password!("x:1,y:4,w:36"));

        win.remember_me = win.add(checkbox!("'Remember me',x:1,y:6,w:20"));

        win.b_ok = win.add(button!("&Login,x:5,y:8,w:11"));
        win.b_cancel = win.add(button!("&Cancel,x:22,y:8,w:11"));


        win
    }

    fn check_credentials(&mut self) {
        if let (Some(username), Some(password), Some(remember)) = (self.control(self.u), self.control(self.p), self.control(self.remember_me))
        {
            let username = username.text().to_string();
            let password = password.password().to_string();
            let remember_me = remember.is_checked();

            if username.is_empty() {
                dialogs::error("Login", "Name is empty!");
            } else {
                self.exit_with(LoginResponse {
                    username,
                    password,
                    remember_me
                });
            }
        }
    }
}

impl ButtonEvents for MyWin {
    fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
        match () {
            _ if _handle == self.b_ok => {
                self.check_credentials();
                EventProcessStatus::Processed
            }
            _ if _handle == self.b_cancel => {
                self.close();
                EventProcessStatus::Processed
            }
            _ => {EventProcessStatus::Ignored}
        }
    }
}

impl PasswordEvents for MyWin {
    fn on_accept(&mut self, _handle: Handle<Password>) -> EventProcessStatus {
        self.check_credentials();
        EventProcessStatus::Processed
    }

    fn on_cancel(&mut self, _handle: Handle<Password>) -> EventProcessStatus {
        self.close();
        EventProcessStatus::Processed
    }
}

impl WindowEvents for MyWin {
    fn on_accept(&mut self) {

    }
}

#[Window(events = ButtonEvents)]
struct MainWindow {
    b: Handle<Button>,
    lb: Handle<Label>,
}

impl MainWindow {
    fn new() -> Self {
        let mut win = Self {
            base: window!("'Login',a:c,w:40,h:8"),
            b: Handle::None,
            lb: Handle::None
        };

        win.b = win.add(button!("&Login,x:50%,y:50%,w:11,p:c"));
        win.lb = win.add(Label::new("", layout!("x:0,y:0,w:100%")));

        win
    }
}
impl ButtonEvents for MainWindow {
    fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
        match() {
            _ if _handle == self.b => {
                match MyWin::new().show() {
                    Some(LoginResponse { username: u, password: _p, remember_me: _r}) => {
                        let handle = self.lb;
                        if let Some(lb) = self.control_mut(handle) {
                            lb.set_caption(format!("Welcome, {}", u).as_str());
                        }
                    }
                    None => {
                        let handle = self.lb;
                        if let Some(lb) = self.control_mut(handle) {
                            lb.set_caption("Cancelled");
                        }
                    }
                };
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored
        }
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MainWindow::new).run()
}
