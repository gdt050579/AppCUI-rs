use std::path::PathBuf;

use crate::dialogs;
use crate::prelude::*;

use super::FileMask;
use super::OpenFileDialogFlags;
use super::SaveFileDialogFlags;
use super::SelectFolderDialogFlags;

#[Window(events=ButtonEvents, internal: true)]
struct CallbackWin {
    f: fn(),
}
impl CallbackWin {
    fn new(f: fn()) -> Self {
        let mut w = Self {
            base: window!("Test,a:c,w:20,h:6"),
            f,
        };
        w.add(button!("'Press Me',a:c,w:15,h:100%"));
        w
    }
}
impl ButtonEvents for CallbackWin {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        (self.f)();
        EventProcessStatus::Processed
    }
}

static VFS: &str = "
    r,C:\\,1000000,100000,SYSTEM,fixed   
    r,D:\\,123456,123,USB Drive,removable
    d,C:\\Program Files,0,2024-01-10 12:00:00,
    f,C:\\Program Files\\runme.exe,123,2024-01-10 12:31:55,
    f,C:\\Program Files\\readme.txt,123456,2023-02-05 09:12:25,
    d,C:\\Program Files\\Windows,0,2024-01-10 12:31:55,
    f,C:\\Program Files\\Windows\\picture.png,123456,2020-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\melody.mp3,0,2019-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\script.bat,10000,2023-08-11 11:11:11,
    d,C:\\Program Files\\Windows\\System32,0,2020-03-12 12:31:55,
    f,C:\\Program Files\\Windows\\System32\\cmd.exe,123456,2020-03-12 22:15:45,
    f,C:\\Program Files\\Windows\\System32\\notepad.exe,123456,2020-05-14 12:18:55,
    f,C:\\Program Files\\Windows\\System32\\calc.exe,123456,2022-05-14 12:19:35,
    d,C:\\Program Files\\Windows\\System32\\drivers,0,2022-05-14 12:19:35,
    f,C:\\Program Files\\Windows\\System32\\drivers\\file.sys,13579,2022-05-14 12:19:35,
    f,C:\\Program Files\\Windows\\System32\\drivers\\graphics.sys,12345,2021-08-14 12:19:35,
    f,C:\\Program Files\\Windows\\System32\\drivers\\network.sys,54321,2020-10-14 12:19:35,
    f,D:\\runme.exe,123,2024-01-10 12:31:55,
    f,D:\\readme.txt,123456,2023-02-05 09:12:25,
    d,D:\\Windows,0,2024-01-10 12:31:55,
    f,D:\\Windows\\picture.png,123456,2020-03-12 12:31:55,
    f,D:\\Windows\\melody.mp3,0,2019-03-12 12:31:55,
";

static FILE_MASK: &str = "Images = [jpg,png,bmp], 
                          Documents = [txt,docx], 
                          Executable and scripts = [exe,dll,js,py,ps1,sh,bat,cmd], 
                          Presentation = [ppt]";

enum OpenSaveTestWindowFlags {
    Save(dialogs::SaveFileDialogFlags),
    Open(dialogs::OpenFileDialogFlags),
}
#[Window(events = ButtonEvents, internal: true)]
struct OpenSaveTestWindow<'a> {
    title: String,
    location: dialogs::Location<'a>,
    file_name: String,
    flags: OpenSaveTestWindowFlags,
    info: Handle<Label>,
    mask: Option<&'static str>,
}

impl<'a> OpenSaveTestWindow<'a> {
    fn save(title: &str, file_name: &str, location: dialogs::Location<'a>, save_flags: dialogs::SaveFileDialogFlags) -> Self {
        let mut w = Self {
            base: window!("Test, d:f"),
            title: title.to_string(),
            location,
            file_name: file_name.to_string(),
            flags: OpenSaveTestWindowFlags::Save(save_flags),
            info: Handle::None,
            mask: Some(FILE_MASK),
        };
        w.add(button!("'Press Me',a:c,w:14,h:100%"));
        w.info = w.add(label!("'',x:0,y:0,w:100%,h:2"));
        w
    }
    fn open(title: &str, file_name: &str, location: dialogs::Location<'a>, open_flags: dialogs::OpenFileDialogFlags) -> Self {
        let mut w = Self {
            base: window!("Test, d:f"),
            title: title.to_string(),
            location,
            file_name: file_name.to_string(),
            flags: OpenSaveTestWindowFlags::Open(open_flags),
            info: Handle::None,
            mask: Some(FILE_MASK),
        };
        w.add(button!("'Press Me',a:c,w:14,h:100%"));
        w.info = w.add(label!("'',x:0,y:0,w:100%,h:2"));
        w
    }
    fn open_all(title: &str, file_name: &str, location: dialogs::Location<'a>, open_flags: dialogs::OpenFileDialogFlags) -> Self {
        let mut w = Self {
            base: window!("Test, d:f"),
            title: title.to_string(),
            location,
            file_name: file_name.to_string(),
            flags: OpenSaveTestWindowFlags::Open(open_flags),
            info: Handle::None,
            mask: None,
        };
        w.add(button!("'Press Me',a:c,w:14,h:100%"));
        w.info = w.add(label!("'',x:0,y:0,w:100%,h:2"));
        w
    }
}

impl ButtonEvents for OpenSaveTestWindow<'_> {
    fn on_pressed(&mut self, _handle: Handle<Button>) -> EventProcessStatus {
        let nav = crate::utils::fs::NavSimulator::with_csv(VFS, true, "C:\\Program Files\\");
        let result = match self.flags {
            OpenSaveTestWindowFlags::Save(flags) => {
                dialogs::inner_save(self.title.as_str(), self.file_name.as_str(), self.location.clone(), self.mask, flags, nav)
            }
            OpenSaveTestWindowFlags::Open(flags) => {
                dialogs::inner_open(self.title.as_str(), self.file_name.as_str(), self.location.clone(), self.mask, flags, nav)
            }
        };
        let txt = format!("{result:?}");
        let h = self.info;
        if let Some(info) = self.control_mut(h) {
            info.set_caption(&txt);
        }
        EventProcessStatus::Processed
    }
}

#[Window(events = ButtonEvents, internal: true)]
struct FolderSelectDialog {
    loc: String,
    flags: SelectFolderDialogFlags,
}
impl FolderSelectDialog {
    fn new(loc: &str, flags: SelectFolderDialogFlags) -> Self {
        let mut w = Self {
            base: window!("Test,d:f"),
            loc: loc.to_string(),
            flags,
        };
        w.add(button!("Press,a:c,w:14,h:100%"));
        w
    }
}
impl ButtonEvents for FolderSelectDialog {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        let nav = crate::utils::fs::NavSimulator::with_csv(VFS, true, "C:\\");
        let p = PathBuf::from(self.loc.as_str());
        let loc = match self.loc.as_str() {
            "" => dialogs::Location::Last,
            "." => dialogs::Location::Current,
            _ => dialogs::Location::Path(&p),
        };
        if let Some(result) = dialogs::inner_select_folder("Folder", loc, self.flags, nav) {
            self.set_title(&format!("{result:?}"));
        } else {
            self.set_title("Folder selection canceled !");
        }
        EventProcessStatus::Processed
    }
}

#[test]
fn check_small_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0x847C1B71CF1BAB79)
    ";
    App::new()
        .size(Size::new(60, 12))
        .debug_script(script)
        .window(|| CallbackWin::new(|| dialogs::error("Error", "123")))
        .run()
        .unwrap();
}

#[test]
fn check_large_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0x563DF7AC2DDD7DAE)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        dialogs::error("Error", "An error has occured while running the code.")
    })).run().unwrap();
}

#[test]
fn check_very_large_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0xF83F2AE0FC4EC4ED)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        dialogs::error(
            "Error",
            "An error has occured while running the code. Because of this certain operations are no longer possible.",
        )
    })).run().unwrap();
}

#[test]
fn check_too_large_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        // should print:
        // An error has occured while running the code.
        // Because of this certain operations are no 
        // longer possible. All connection to the
        Screen.Paint('Message box');
        Screen.Assert(0xD8F2736351150900)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| dialogs::error("Error", "An error has occured while running the code. Because of this certain operations are no longer possible. All connection to the database have been stop and the file system has been reverted to its original state before this operation has started !"))).run().unwrap();
}

#[test]
fn check_multi_line_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x7948D22070789869)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0x3E34FCDDB9B49649)
    ";
    App::new().size(Size::new(60, 16)).debug_script(script).window(|| CallbackWin::new(|| dialogs::error("Error", "An error has occured during the last operarion. To recover perform the following:\n1. Run the diagnostics\n2. Restart the computer\n3. Reboot"))).run().unwrap();
}

#[test]
fn check_return_from_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0x847C1B71CF1BAB79)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| dialogs::error("Error", "123"))).run().unwrap();
}

#[test]
fn check_retry_error() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry');
        Screen.Assert(0x7C19591705072D6D)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State (result is cancel)')   
        Screen.Assert(0x937CE126B66578D9)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (second time)');
        Screen.Assert(0x7C19591705072D6D)
        Keyboard.Press(Escape)
        Screen.Paint('Back to initial State (after escape)')   
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (third time)');
        Screen.Assert(0x7C19591705072D6D)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('Now we need to retry');
        Screen.Assert(0xC88A5ABECB445F81)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        if dialogs::retry("Error", "An error occured. Retry ?") {
            dialogs::message("Response", "We should retry.")
        } else {
            dialogs::message("Response", "Stop the action.")
        }
    })).run().unwrap();
}

#[test]
fn check_alert() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0xBCA6A406AE5AE98E)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| dialogs::alert("Error", "A problem occured while running the code."))).run().unwrap();
}

#[test]
fn check_proceed() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('No (do not continue)');
        Screen.Assert(0x24B39A0A49793368)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State (result is cancel)')   
        Screen.Assert(0x937CE126B66578D9)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (second time)');
        Screen.Assert(0x24B39A0A49793368)
        Keyboard.Press(Escape)
        Screen.Paint('Back to initial State (after escape)')   
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (third time)');
        Screen.Assert(0x24B39A0A49793368)
        Keyboard.Press(Tab)
        Screen.Paint('Yes button selected')
        Screen.Assert(0x7DB1B8B269F1DAB8)
        Keyboard.Press(Enter)
        Screen.Paint('Now we should continue');
        Screen.Assert(0xF8045E482E522D83)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        if dialogs::proceed("Alert", "An problem occured.\nContinue anyway ?") {
            dialogs::message("Response", "We should continue.")
        } else {
            dialogs::message("Response", "Stop the action.")
        }
    })).run().unwrap();
}

#[test]
fn check_message() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Message box');
        Screen.Assert(0xE2E128A51D518819)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| dialogs::message("Success", "Operation completed succesifully."))).run().unwrap();
}

#[test]
fn check_validate() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('No (do not start the action)');
        Screen.Assert(0xA081FA6B7B9761A1)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State (result is cancel)')   
        Screen.Assert(0x937CE126B66578D9)
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (second time)');
        Screen.Assert(0xA081FA6B7B9761A1)
        Keyboard.Press(Escape)
        Screen.Paint('Back to initial State (after escape)')   
        Keyboard.Press(Enter)
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Retry (third time)');
        Screen.Assert(0xA081FA6B7B9761A1)
        Keyboard.Press(Tab)
        Screen.Paint('Yes button selected')
        Screen.Assert(0x1D8F2EAA023E3949)
        Keyboard.Press(Enter)
        Screen.Paint('Now we should start the action');
        Screen.Assert(0x893A6F5432DC3312)
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        if dialogs::validate("Alert", "Are you sure that you want to start the action ?") {
            dialogs::message("Response", "Start the action.")
        } else {
            dialogs::message("Response", "Stop the action.")
        }
    })).run().unwrap();
}

#[test]
fn check_validate_or_cancel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Save all files ?');
        Screen.Assert(0xAEC8093ED340EABD)    
        Keyboard.Press(Enter)
        Screen.Paint('Cancel exit')  
        Screen.Assert(0xE75AE21563966113)
        Keyboard.Press(Enter)   
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Save all files ?');
        Screen.Assert(0xAEC8093ED340EABD) 
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('Save, then exit')
        Screen.Assert(0xB4DED0FD1E127409) 
        Keyboard.Press(Enter)   
        Screen.Paint('Back to initial State')   
        Screen.Assert(0x90DB478C0FC0C3A9)
        Keyboard.Press(Enter)
        Screen.Paint('Save all files ?');
        Screen.Assert(0xAEC8093ED340EABD) 
        Keyboard.Press(Tab,2)
        Keyboard.Press(Enter)
        Screen.Paint('Exit without saving')
        Screen.Assert(0x1E7B8615E4DBEF3F)  
    ";
    App::new().size(Size::new(60, 12)).debug_script(script).window(|| CallbackWin::new(|| {
        let result = dialogs::validate_or_cancel("Exit", "Save all files ?");
        match result {
            dialogs::ValidateOrCancelResult::Yes => dialogs::message("Response", "Save, then exit"),
            dialogs::ValidateOrCancelResult::No => dialogs::message("Response", "Exit without saving"),
            dialogs::ValidateOrCancelResult::Cancel => dialogs::message("Response", "Cancel exit"),
        }
    })).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_dialog_select_existent() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x21756A7594358988)    
        Keyboard.Press(Alt+T)
        Screen.Paint('3. Open type list');
        Screen.Assert(0x45D8222BE460849C)   
        Keyboard.Press(End)
        Keyboard.Press(Enter) 
        Screen.Paint('4. All files selected');
        Screen.Assert(0x5F99B748EA7DF5CD)
        Keyboard.Press(Tab,4)   
        Screen.Paint('5. File list has focus');
        Screen.Assert(0xFF7E9BC315253CE1)
        Keyboard.Press(Down,3)   
        Screen.Paint('6. readme.txt is selected');
        Screen.Assert(0x66FB1C04540FF3B8)
        Keyboard.Press(Enter)   
        Screen.Paint('7. readme.txt is chosen');
        Screen.Assert(0xEB21471DE6FDA1EA)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "blabla.exe",
        dialogs::Location::Current,
        SaveFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_dialog_cancelt_existent() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x21756A7594358988)    
        Keyboard.Press(Alt+T)
        Screen.Paint('3. Open type list');
        Screen.Assert(0x45D8222BE460849C)   
        Keyboard.Press(End)
        Keyboard.Press(Enter) 
        Screen.Paint('4. All files selected');
        Screen.Assert(0x5F99B748EA7DF5CD)
        Keyboard.Press(Tab,4)   
        Screen.Paint('5. File list has focus');
        Screen.Assert(0xFF7E9BC315253CE1)
        Keyboard.Press(Down,3)   
        Screen.Paint('6. readme.txt is selected');
        Screen.Assert(0x66FB1C04540FF3B8)
        Keyboard.Press(Escape)   
        Screen.Paint('7. readme.txt is chosen');
        Screen.Assert(0xAD065263787B818A)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "blabla.exe",
        dialogs::Location::Current,
        SaveFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_dialog_select_existent_with_validate_overwrite() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x21756A7594358988)    
        Keyboard.Press(Alt+T)
        Screen.Paint('3. Open type list');
        Screen.Assert(0x45D8222BE460849C)   
        Keyboard.Press(End)
        Keyboard.Press(Enter) 
        Screen.Paint('4. All files selected');
        Screen.Assert(0x5F99B748EA7DF5CD)
        Keyboard.Press(Tab,4)   
        Screen.Paint('5. File list has focus');
        Screen.Assert(0xFF7E9BC315253CE1)
        Keyboard.Press(Down,3)   
        Screen.Paint('6. readme.txt is selected');
        Screen.Assert(0x66FB1C04540FF3B8)
        Keyboard.Press(Enter)   
        Screen.Paint('7. Validate overwrite question');
        Screen.Assert(0xCA110EB5BB5ADEAA)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)  
        Keyboard.Press(Tab)
        Screen.Paint('8. readme.txt is chosen');
        Screen.Assert(0xEB21471DE6FDA1EA)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "blabla.exe",
        dialogs::Location::Current,
        SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_hardcoded_relative_path() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x301AEE3E32DC3466)    
        Keyboard.Press(Enter)
        Screen.Paint('3. Selected path: Some(C:\\abc.exe)');
        Screen.Assert(0x66405B20EE6A5135)            
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open(
        "Open",
        "../abc.exe",
        dialogs::Location::Current,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_hardcoded_absolute_path() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x9D35411CA46289A9)    
        Keyboard.Press(Enter)
        Screen.Paint('3. Selected path: Some(E:\\abc.exe)');
        Screen.Assert(0x1F861B0B7CF0B263)            
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open(
        "Open",
        "E:/abc.exe",
        dialogs::Location::Current,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_invalid_path_with_validation_flag() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x9D35411CA46289A9)    
        Keyboard.Press(Enter)
        Screen.Paint('3. Error (File E:\\abc.exe does not exists)');
        Screen.Assert(0xEF1EBEE444B0A935) 
        Keyboard.Press(Enter)
        Screen.Paint('4. back to open dialog window');
        Screen.Assert(0x9D35411CA46289A9)    
        Keyboard.Press(Escape)
        Screen.Paint('5. No file selected (None)');
        Screen.Assert(0xAD065263787B818A)    
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open(
        "Open",
        "E:/abc.exe",
        dialogs::Location::Current,
        OpenFileDialogFlags::CheckIfFileExists,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_last_path() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x6D0409A7FCA6AE9B)    
        Keyboard.Press(Tab,6)
        Screen.Paint('3. Focus on File list');
        Screen.Assert(0x7E2C45D95E26E3FB) 
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Keyboard.Press(Tab)
        Screen.Paint('4. Back on the file name list - folder is C:\\Program Files\\Windows');
        Screen.Assert(0x830F7746A03258A2) 
        Keyboard.Press(Enter)
        Screen.Paint('5. Selected file is Some(C:\\Program Files\\Windows\\myfile.exe)');
        Screen.Assert(0x3703567C51F0C71A)                    
        Keyboard.Press(Enter)
        Screen.Paint('6. Open the file dialog again (Directory should be C:\\Program Files\\Windows)');
        Screen.Assert(0xC8E329F1E80B6D04)                    
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open(
        "Open",
        "myfile.exe",
        dialogs::Location::Last,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_select_drive() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x2328A3E49BBF7A06)    
        Keyboard.Press(Alt+D)
        Screen.Paint('3. Drive selection window is chosen');
        Screen.Assert(0xB3EBC64EAA555682) 
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('4. Now the folder is D:\');
        Screen.Assert(0x9C98C24AA885FA47) 
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open_all(
        "Open",
        "myfile.exe",
        dialogs::Location::Current,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_change_path_manually() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x2328A3E49BBF7A06)    
        Keyboard.Press(Tab,5)
        Screen.Paint('3. PathFinder is selected (C:\\Program Files)');
        Screen.Assert(0xCE4C8945F94D4A52) 
        // delete the entire content
        Keyboard.Press(Backspace,100)
        Keyboard.TypeText('C:\\Program Files\\Windows\\System32\\drivers')
        Keyboard.Press(Enter)
        Keyboard.Press(Tab);
        Screen.Paint('4. Showing files from C:\\Program Files\\Windows\\System32\\drivers');
        Screen.Assert(0xB593E849F4871BAD) 
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open_all(
        "Open",
        "myfile.exe",
        dialogs::Location::Current,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_open_dialog_select_drive_with_mouse() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show open dialog');
        Screen.Assert(0x2328A3E49BBF7A06)    
        Keyboard.Press(Alt+D)
        Screen.Paint('3. Drive selection window is chosen');
        Screen.Assert(0xB3EBC64EAA555682) 
        Mouse.Click(45,20,left)
        Screen.Paint('4. Back to open dialog');
        Screen.Assert(0x6EA9497308742D9A) 
        Mouse.Click(10,7,left)    
        Screen.Paint('5. Back to drive selection dialog');
        Screen.Assert(0xB3EBC64EAA555682)  
        Mouse.Click(22,13,left)
        Mouse.Click(30,20,left)          
        Screen.Paint('6. Now the folder is D:\');
        Screen.Assert(0x9C98C24AA885FA47) 
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::open_all(
        "Open",
        "myfile.exe",
        dialogs::Location::Last,
        OpenFileDialogFlags::None,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_dialog_navigate() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.Press(Tab,6) 
        Screen.Paint('3. Focus on file list');
        Screen.Assert(0x78626038BB410A89)
        Keyboard.Press(Enter)  
        Screen.Paint('4. Now path is C:\\');
        Screen.Assert(0x680204A38D010F47)
        Keyboard.Press(Alt+T)
        Screen.Paint('5. Open type list');
        Screen.Assert(0x787D5122AD4B01F4)
        Keyboard.Press(Down,4)
        Screen.Paint('6. Select all files');
        Screen.Assert(0x16EAEE304AD5967A)
        Keyboard.Press(Enter)
        Keyboard.Press(Tab,4)
        Screen.Paint('7. File list has focus');
        Screen.Assert(0x3235F6FF0D20FA17)
        Keyboard.Press(Enter)
        Screen.Paint('8. C:\\Program Files selected');
        Screen.Assert(0x492F4FCA68F37B10)
        Keyboard.Press(End)
        Keyboard.Press(Enter)
        Screen.Paint('9. Check is readme.txt can be overwritten');
        Screen.Assert(0xCA110EB5BB5ADEAA)  
        Keyboard.Press(Escape)
        Keyboard.TypeText('run')
        Screen.Paint('10. Now focus on runme.exe');
        Screen.Assert(0xC00E126B14811E14)   
        Keyboard.Press(Enter)
        Screen.Paint('11. Ask to overwrite Runme.exe');
        Screen.Assert(0xCA110EB5BB5ADEAA)
        Keyboard.Press(Left)
        Keyboard.Press(Enter)
        Keyboard.Press(Tab)
        Screen.Paint('12. Return with Runme.exe as selection');
        Screen.Assert(0xEB21471DE6FDA1EA)
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_create_folder_select_dialog() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xD04C3E714AC5A212)
        Keyboard.Press(Space)
        Screen.Paint('3. Program Files expanded')   
        Screen.Assert(0xB4761C157E0BC65C)
        Keyboard.Press(Down)
        Screen.Paint('4. Windows selected')   
        Screen.Assert(0x5DD2E869CAAA2C2F)
        Keyboard.Press(Enter)
        Screen.Paint('5. `C:\\Program Files\\Windows` returned')   
        Screen.Assert(0x57FDC0A388354481)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("C:\\Program Files\\", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_expand_collapse_select_dialog() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xD04C3E714AC5A212)
        Keyboard.Press(Space)
        Screen.Paint('3. Program Files expanded')   
        Screen.Assert(0xB4761C157E0BC65C)
        Keyboard.Press(Down)
        Screen.Paint('4. Windows selected')   
        Screen.Assert(0x5DD2E869CAAA2C2F)
        Keyboard.Press(Space)
        Screen.Paint('5. `Windows` expanded')   
        Screen.Assert(0xE04DF44556D7054B)
        Keyboard.Press(Down)
        Keyboard.Press(Space)
        Screen.Paint('6. `System32` expanded (no children)')   
        Screen.Assert(0xEC7FE1642903A5BE)
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('7. `D:` expanded')   
        Screen.Assert(0x965AB5F9A62E278C)
        Keyboard.Press(Down)
        Keyboard.Press(Space)
        Screen.Paint('8. `Windows` from D expanded (no children)')   
        Screen.Assert(0xCC5E647E8E8B8379)
        Keyboard.Press(Home)
        Keyboard.Press(Space)
        Screen.Paint('9. `C` is collapsed')   
        Screen.Assert(0x1EF4952E6256D245)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("C:\\Program Files\\", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_with_icons() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Keyboard.Press(Home)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0x541A8C33A6975193)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new(
        "C:\\Program Files\\Windows\\System32\\drivers",
        SelectFolderDialogFlags::Icons,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_cancel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xD04C3E714AC5A212)
        Keyboard.Press(Space)
        Screen.Paint('3. Program Files expanded')   
        Screen.Assert(0xB4761C157E0BC65C)
        Keyboard.Press(Down)
        Screen.Paint('4. Windows selected')   
        Screen.Assert(0x5DD2E869CAAA2C2F)
        Keyboard.Press(Escape)
        Screen.Paint('5. Nothing selected')   
        Screen.Assert(0x4BA44613FC503131)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("C:\\Program Files\\", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_cancel_via_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xD04C3E714AC5A212)
        Keyboard.Press(Space)
        Screen.Paint('3. Program Files expanded')   
        Screen.Assert(0xB4761C157E0BC65C)
        Keyboard.Press(Down)
        Screen.Paint('4. Windows selected')   
        Screen.Assert(0x5DD2E869CAAA2C2F)
        Keyboard.Press(Tab,2)
        Keyboard.Press(Enter)
        Screen.Paint('5. Nothing selected')   
        Screen.Assert(0x4BA44613FC503131)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("C:\\Program Files\\", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_ok_via_button() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xD04C3E714AC5A212)
        Keyboard.Press(Space)
        Screen.Paint('3. Program Files expanded')   
        Screen.Assert(0xB4761C157E0BC65C)
        Keyboard.Press(Down)
        Screen.Paint('4. Windows selected')   
        Screen.Assert(0x5DD2E869CAAA2C2F)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('5. C:\\Program Files\\Windows selected')   
        Screen.Assert(0x57FDC0A388354481)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("C:\\Program Files\\", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_navigator() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0x9F2DE0204475624D)
        Keyboard.Press(Alt+P)
        Keyboard.TypeText('Program Files\\Windows\\')
        Keyboard.Press(Enter)
        Screen.Paint('3. C:\\Program Files\\Windows selected from Navigator')   
        Screen.Assert(0x2D7EA2EA5CC21257)
        Keyboard.Press(Tab)
        Keyboard.Press(Down)
        Screen.Paint('4. D:\\ selected')   
        Screen.Assert(0xBCF70255B3E29322)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('5. D:\\ selected')   
        Screen.Assert(0xE2640A216D7BFEDC)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("", SelectFolderDialogFlags::None)).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_folder_select_dialog_mouse_usage() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0xDC27AD6BE7A637F4)
        Keyboard.Press(Enter)
        Mouse.Scroll(40,15,up,2)
        Screen.Paint('2. Folder Select Dialog shown')   
        Screen.Assert(0xDE086D26B8B708B7)
        Mouse.Click(9,9,left)
        Screen.Paint('3. C:\\ expanded')   
        Screen.Assert(0xDD33C7F7498AD706)
        Mouse.Click(15,10,left)
        Screen.Paint('4. C:\\Program Files\\ expanded')   
        Screen.Assert(0x6F576C7EE1F145D7)
    ";
    App::new().size(Size::new(80, 30)).debug_script(script).window(|| FolderSelectDialog::new("D:\\Windows", SelectFolderDialogFlags::None)).run().unwrap();
}

#[test]
fn check_file_mask_errors() {
    let fm = FileMask::parse("abc");
    assert!(fm.is_err());
    assert!(fm
        .err()
        .unwrap()
        .starts_with("Unexpecting end of file mask definition. Expecting a assignment operator ('=' or ':')"));

    let fm = FileMask::parse("###");
    assert!(fm.is_err());
    assert!(fm
        .err()
        .unwrap()
        .starts_with("Expected word character (A-Z, a-z, 0-9, _, -, .) but got invalid character"));

    let fm = FileMask::parse("test:123");
    assert!(fm.is_err());
    assert!(fm
        .err()
        .unwrap()
        .starts_with("Expected open square bracket ('[') but got word character (A-Z, a-z, 0-9, _, -, .)"));

    let fm = FileMask::parse("test:[1,,3]");
    assert!(fm.is_err());
    assert!(fm
        .err()
        .unwrap()
        .starts_with("Expected comma (',') separator or close square bracket (']') but got word character (A-Z, a-z, 0-9, _, -, .)"));

    let fm = FileMask::parse("test:[1,");
    assert!(fm.is_err());
    assert!(fm
        .err()
        .unwrap()
        .starts_with("Unexpecting end of file mask definition. Expecting either a comma (',') separator or a close square bracket (']')"));

    // println!("{}",fm.err().unwrap());
}

#[test]
fn check_file_mask_empty() {
    let fm = FileMask::parse("");
    assert!(fm.is_ok());
    assert!(fm.ok().unwrap().is_empty());
    let fm = FileMask::parse("   ").unwrap();
    assert!(fm.is_empty());

    let fm = FileMask::parse("key = []").unwrap();
    assert!(fm.len() == 1);
    assert!(fm[0].extensions_count() == 0);
    assert!(fm[0].name() == "key");
    assert!(fm[0].matches("test.txt"));
    assert!(fm[0].matches("C:\\windows\\test.txt"));
    assert!(fm[0].matches("/etc/test.txt"));
    assert!(fm[0].matches("test"));
    assert!(fm[0].matches("C:\\windows\\test"));
    assert!(fm[0].matches("/etc/test"));
}

#[test]
fn check_file_mask_array() {
    let fm = FileMask::parse("  first key = [value1,  value2 , value3  ], key2 = [1,2,3,4,5]").unwrap();
    assert_eq!(fm.len(), 2);
    assert_eq!(fm[0].name(), "first key");
    assert_eq!(fm[0].extensions_count(), 3);
    assert_eq!(fm[1].name(), "key2");
    assert_eq!(fm[1].extensions_count(), 5);
}

#[test]
fn check_file_mask_ignore_case() {
    let fm = FileMask::parse("images = [png,JPG]").unwrap();
    assert!(fm.len() == 1);
    assert!(fm[0].extensions_count() == 2);
    assert!(fm[0].name() == "images");
    assert!(fm[0].matches("test.png"));
    assert!(fm[0].matches("test.pNG"));
    assert!(fm[0].matches("test.jpg"));
    assert!(fm[0].matches("test.JPG"));
    assert!(!fm[0].matches("test.png123"));
    assert!(!fm[0].matches("test.JpG123"));
}

#[test]
fn check_extension_list() {
    let fm = FileMask::parse("images = [png,JPG, gif, bmp],video = [avi, mp3, hd_video]").unwrap();
    assert_eq!(fm.len(), 2);
    assert_eq!(fm[0].extensions_count(), 4);
    assert_eq!(fm[0].name(), "images");
    assert_eq!(fm[0].extension(0), "gif");
    assert_eq!(fm[0].extension(1), "png");
    assert_eq!(fm[0].extension(2), "bmp");
    assert_eq!(fm[0].extension(3), "JPG");
    assert_eq!(fm[1].name(), "video");
    assert_eq!(fm[1].extension(0), "avi");
    assert_eq!(fm[1].extension(1), "hd_video");
    assert_eq!(fm[1].extension(2), "mp3");
}

#[test]
fn check_input_no_validation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x126FE1C3874DA20C)
        Keyboard.Press(Space)
        Screen.Paint('2. InputBox opened')   
        Screen.Assert(0xFDF1E1D1B8DDE540)
        Keyboard.TypeText('123')
        Screen.Paint('3. <123> value added')   
        Screen.Assert(0x43B3BF19A2CA7D30)
        Keyboard.Press(Enter)
        Screen.Paint('4. Back to main window (title is 123)')   
        Screen.Assert(0x1E02C66F2D12D285)
        Keyboard.Press(Space)
        Screen.Paint('5. InputBox opened')   
        Screen.Assert(0xFDF1E1D1B8DDE540)
        Keyboard.Press(Escape)
        Screen.Paint('6. Back to main window (title is canceled)')   
        Screen.Assert(0x42E05DD410E2F1AD)
        Keyboard.Press(Space)
        Screen.Paint('7. InputBox opened')   
        Screen.Assert(0xFDF1E1D1B8DDE540)
        Keyboard.TypeText('blablabla')
        Screen.Paint('8. <blablabla> invalid value added')   
        Screen.Assert(0x41A0D938CD104527)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('9. Conversion error showed')   
        Screen.Assert(0xC1D875ED3682CBF8)
        Keyboard.Press(Enter)
        Screen.Paint('10. Back to the input box')   
        Screen.Assert(0xC038D5EFF53F966E)
        Keyboard.Press(Tab,2)
        Keyboard.Press(Ctrl+A)
        Keyboard.TypeText('-1234')
        Screen.Paint('11. <-1234> invalid value added')   
        Screen.Assert(0x3D95BDAB623C7CD5)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('12. Back to main window (title is -1234)')   
        Screen.Assert(0x925677BC32B5898)
        Keyboard.Press(Enter)
        Screen.Paint('13. Input dialog showed')   
        Screen.Assert(0xFDF1E1D1B8DDE540)
        Keyboard.Press(Tab,2)
        Screen.Paint('14. Focus on cancel button')   
        Screen.Assert(0x534E994BE4EED6C9)
        Keyboard.Press(Enter)
        Screen.Paint('15. Back to main window (title is canceled)')   
        Screen.Assert(0x42E05DD410E2F1AD)
    ";

    #[Window(events = ButtonEvents, internal: true)]
    struct MyWin {}

    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:30,h:7"),
            };
            me.add(button!("Click,a:c,w:15,h:100%"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let s = if let Some(res) = dialogs::input::<i32>("i32", "Enter a i32 value bigger in the textfield below and press enter", None, None) {
                format!("{res}")
            } else {
                "canceled".to_string()
            };
            self.set_title(&s);
            EventProcessStatus::Processed
        }
    }

    App::new().size(Size::new(80, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_input_validation() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x126FE1C3874DA20C)
        Keyboard.Press(Space)
        Screen.Paint('2. InputBox opened')   
        Screen.Assert(0x97A2D438E0E074B1)
        Keyboard.TypeText('123')
        Screen.Paint('3. <123> value added')   
        Screen.Assert(0xAEA3A85BCAAAE961)
        Keyboard.Press(Enter)
        Screen.Paint('4. Validation fails with error')   
        Screen.Assert(0xA3ED5C76A4A16AF6)
        Keyboard.Press(Enter)
        Screen.Paint('5. Back to input window')   
        Screen.Assert(0x117DCE6F7053870E)
        Keyboard.TypeText(50)
        Keyboard.Press(Enter)
        Screen.Paint('6. Back t original window (title is 50)')   
        Screen.Assert(0x635EC263AD67AB3)
    ";

    #[Window(events = ButtonEvents, internal: true)]
    struct MyWin {}

    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:30,h:7"),
            };
            me.add(button!("Click,a:c,w:15,h:100%"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let s = if let Some(res) = dialogs::input::<i32>(
                "i32",
                "Enter a i32 value bigger than 10 and smaller than 100",
                None,
                Some(|x: &i32| {
                    if *x > 10 && *x < 100 {
                        Ok(())
                    } else {
                        Err("Value should be between 10 and 123".to_string())
                    }
                }),
            ) {
                format!("{res}")
            } else {
                "canceled".to_string()
            };
            self.set_title(&s);
            EventProcessStatus::Processed
        }
    }

    App::new().size(Size::new(80, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_input_with_initial_value() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x126FE1C3874DA20C)
        Keyboard.Press(Space)
        Screen.Paint('2. InputBox opened (with value 95 written)')   
        Screen.Assert(0xD718042D771F9CCC)
    ";

    #[Window(events = ButtonEvents, internal: true)]
    struct MyWin {}

    impl MyWin {
        fn new() -> Self {
            let mut me = Self {
                base: window!("Test,a:c,w:30,h:7"),
            };
            me.add(button!("Click,a:c,w:15,h:100%"));
            me
        }
    }
    impl ButtonEvents for MyWin {
        fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
            let s = if let Some(res) = dialogs::input::<i32>("i32", "Enter a value:", Some(95), None) {
                format!("{res}")
            } else {
                "canceled".to_string()
            };
            self.set_title(&s);
            EventProcessStatus::Processed
        }
    }

    App::new().size(Size::new(80, 12)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile without extension is typed');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Enter)
        Screen.Paint('4. Validate extension selection');
        Screen.Assert(0xDD59640B190846EE)
        Keyboard.Press(Enter)
        Screen.Paint('5. combobox opened');
        Screen.Assert(0x2840F03ECF7FFA00)           
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('6. selected extension: png -> file is: C:\\Program Files\\myfile.png');
        Screen.Assert(0x5AEDD66519EB7207)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_but_quit() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile without extension is typed');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Enter)
        Screen.Paint('4. Validate extension selection');
        Screen.Assert(0xDD59640B190846EE)
        Keyboard.Press(Enter)
        Screen.Paint('5. combobox opened');
        Screen.Assert(0x2840F03ECF7FFA00)           
        Keyboard.Press(Tab)
        Keyboard.Press(Escape)
        Screen.Paint('6. selected extension: None -> file is: C:\\Program Files\\myfile');
        Screen.Assert(0x7F769C57E0A16CE4)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_different() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile without extension is typed');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Enter)
        Screen.Paint('4. Validate extension selection');
        Screen.Assert(0xDD59640B190846EE)
        Keyboard.Press(Enter)
        Keyboard.Press(Down,2)
        Screen.Paint('5. combobox opened + select jpg');
        Screen.Assert(0xCCFB713ECDD5FFB8)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('6. selected extension: jpg -> file is: C:\\Program Files\\myfile.jpg');
        Screen.Assert(0xA446E306398B35EF)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_do_not_change() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile without extension is typed');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Enter)
        Screen.Paint('4. Validate extension selection');
        Screen.Assert(0xDD59640B190846EE)
        Keyboard.Press(Enter)
        Keyboard.Press(Down,3)
        Screen.Paint('5. combobox opened + select do_not_change');
        Screen.Assert(0x403BD91BBB561AEF)
        Keyboard.Press(Tab)
        Keyboard.Press(Enter)
        Screen.Paint('6. selected extension: None -> file is: C:\\Program Files\\myfile');
        Screen.Assert(0x7F769C57E0A16CE4)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_not_called_due_to_correct_extension() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile.png')
        Screen.Paint('3. myfile.png typed');
        Screen.Assert(0x1AC52ACDDC935620)   
        Keyboard.Press(Enter)
        Screen.Paint('4. selected extension: png -> file is: C:\\Program Files\\myfile.png');
        Screen.Assert(0x5AEDD66519EB7207)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_not_called_due_one_extension() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile typed (no extension0');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Tab, 2)
        Keyboard.Press(Down,3)
        Screen.Paint('4. Selected Presentation type')
        Screen.Assert(0x7992999EBAE045ED)           
        Keyboard.Press(Alt+O)
        Keyboard.Press(Tab)
        // selection dialog should not be triggered because there is only one selection in the Presentation category
        Screen.Paint('5. selected extension: ppt -> file is: C:\\Program Files\\myfile.ppt');
        Screen.Assert(0x4C351F165DC22042)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}

#[cfg(all(target_os = "windows", not(target_arch = "wasm32")))]
#[test]
fn check_save_select_extension_not_called_due_all_files_mask() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial State')   
        Screen.Assert(0x5ED47A4336110FC4)
        Keyboard.Press(Enter)
        Screen.Paint('2. Show save dialog');
        Screen.Assert(0x6D6E678D8633D6C1)   
        Keyboard.TypeText('myfile')
        Screen.Paint('3. myfile typed (no extension0');
        Screen.Assert(0x276FB959EE1AE207)   
        Keyboard.Press(Tab, 2)
        // make sure that we select the 'All files' mask
        Keyboard.Press(Down,100)
        Screen.Paint('4. Selected All Files type')
        Screen.Assert(0xB9275C623A71C4E6)           
        Keyboard.Press(Alt+O)
        Keyboard.Press(Tab)
        // selection dialog should not be trigered because we have used the All Files mask
        Screen.Paint('5. selected extension: None -> file is: C:\\Program Files\\myfile');
        Screen.Assert(0x7F769C57E0A16CE4)           
    ";

    App::new().size(Size::new(80, 30)).debug_script(script).window(|| OpenSaveTestWindow::save(
        "Save",
        "myfile.exe",
        dialogs::Location::Last,
        SaveFileDialogFlags::Icons | SaveFileDialogFlags::ValidateOverwrite,
    )).run().unwrap();
}
