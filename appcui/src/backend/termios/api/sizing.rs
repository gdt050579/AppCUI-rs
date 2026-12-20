// reference: https://man7.org/linux/man-pages/man2/TIOCGWINSZ.2const.html

use std::sync::{Arc, Condvar, Mutex, OnceLock};

use std::ffi::c_int;

use super::common::{ioctl, signal, SigHandler, Winsize, SIG_ERR, STDOUT_FILENO};
use super::platform::ioctl_request::{TIOCGWINSZ, TIOCSWINSZ};
use super::platform::SIGWINCH;

use crate::graphics::CellSize;
use crate::prelude::Size;

pub struct ResizeNotification {
    pub mutex: Mutex<Size>,
    pub cond_var: Condvar
}

pub static RESIZE_ARC: OnceLock<Arc<ResizeNotification>> = OnceLock::new();

pub fn get_resize_notification() -> &'static Arc<ResizeNotification> {
    RESIZE_ARC.get_or_init(|| Arc::new(ResizeNotification {mutex: Mutex::new(Size::default()), cond_var: Condvar::new()}))
}

extern "C" fn handle_resize(_: c_int) {
    let resize_not = get_resize_notification();
    let mut guard = resize_not.mutex.lock().unwrap();
    *guard = Size::default();
    if let Ok(size) = get_terminal_size() {
        *guard = size;
        resize_not.cond_var.notify_one();
    }
}

pub(crate) fn listen_for_resizes () -> Result<(), std::io::Error> {
    let _ = get_resize_notification();
    
    unsafe {
        if SIG_ERR == signal(SIGWINCH, handle_resize as extern "C" fn(c_int) as *const () as SigHandler) {
            return Err(std::io::Error::last_os_error());
        };
    };

    Ok(())
}

pub(crate) fn get_terminal_size() -> Result<Size, std::io::Error> {
    let mut w_size = Winsize::default();
    if unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut w_size as *mut Winsize) } == -1 {
        return Err(std::io::Error::last_os_error());
    }

    Ok(Size::new(w_size.ws_col.into(), w_size.ws_row.into()))
}

pub(crate) fn set_terminal_size(size: &Size) -> Result<(), std::io::Error> {
    // keep the pixel size reported by the terminal emulator, sixel rendering derives the cell size from it
    let mut current = Winsize::default();
    unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut current as *mut Winsize) };
    let w_size = Winsize {
        ws_col: size.width as u16,
        ws_row: size.height as u16,
        ws_xpixel: current.ws_xpixel,
        ws_ypixel: current.ws_ypixel,
    };

    if unsafe {
        ioctl(STDOUT_FILENO, TIOCSWINSZ, &w_size as *const Winsize)
    } == -1 {
        return Err(std::io::Error::last_os_error());
    }

    Ok(())
}

/// Get the cell size in pixels using TIOCGWINSZ ioctl.
/// Returns default cell size if the terminal doesn't report pixel dimensions.
pub(crate) fn get_cell_size() -> CellSize {
    let mut w_size = Winsize::default();
    // https://stackoverflow.com/questions/1022957/getting-terminal-width-in-c
    if unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut w_size as *mut Winsize) } != -1
        && w_size.ws_xpixel > 0
        && w_size.ws_ypixel > 0
        && w_size.ws_col > 0
        && w_size.ws_row > 0
    {
        let cell_width = w_size.ws_xpixel / w_size.ws_col;
        let cell_height = w_size.ws_ypixel / w_size.ws_row;
        if cell_width > 0 && cell_height > 0 {
            return CellSize::new(cell_width, cell_height);
        }
    }
    CellSize::default()
}
