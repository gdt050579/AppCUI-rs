//! Module representing an `TermiosTerminal` abstraction over the ANSI protocol using the termios
//! API to set it into raw mode. Targeted for UNIX systems, including `linux` and `mac`

use copypasta::ClipboardContext;
use copypasta::ClipboardProvider;
use std::sync::mpsc::Sender;
use crate::backend::TerminalRestorer;
use crate::backend::RestoreReason;

use super::{
    super::SystemEvent,
    api::sizing::{get_resize_notification, get_terminal_size, set_terminal_size},
    input::Input,
    size_reader::SizeReader,
};
use crate::backend::utils::{AnsiFlags, AnsiFormatter};
use crate::{
    backend::{termios::api::sizing::listen_for_resizes, Backend, SystemEventReader},
    graphics::*,
    system::Error,
};

#[cfg(target_family = "unix")]
use super::api::Termios;

/// Represents a terminal interface that has support for termios API terminals, supported by unix
/// family and outputs ANSI escape codes and receives input from
/// the standard input descriptor
pub struct TermiosTerminal {
    size: Size,
    ansi_buffer: AnsiFormatter,
    restorer: Option<Box<dyn TerminalRestorer>>,
}

pub(crate) struct TermiosTerminalRestorer {
    orig_termios: Termios,    
    palette_changed: bool,
}

impl TerminalRestorer for TermiosTerminalRestorer {
    fn restore(mut self: Box<Self>, reason: RestoreReason) {
        let mut af = AnsiFormatter::new(256, AnsiFlags::None);
        af.clear();
        if reason == RestoreReason::Normal {
            af.reset_screen();
        }
        if self.palette_changed {
            af.reset_palette();
        }
        af.disable_mouse_events();
        if reason == RestoreReason::Panic {
            // Last visible row. The newline after cooked mode scrolls the panic text under the desktop.
            if let Ok(size) = get_terminal_size() {
                af.set_cursor_position(0, size.height.saturating_sub(1) as i32);
            }
        }
        af.show_cursor();
        af.execute();
        self.orig_termios.restore();
        if reason == RestoreReason::Panic {
            println!();
        }
    }
}

impl TermiosTerminal {
    pub(crate) fn new(builder: &crate::system::InternalBuilder, sender: Sender<SystemEvent>) -> Result<Self, Error> {
        let Ok(orig_termios) = Termios::enable_raw_mode() else {
            return Err(Error::new(
                crate::prelude::ErrorKind::InitializationFailure,
                "Cannot enable raw mode in Termios backend to get input from stdin".to_string(),
            ));
        };

        let mut restorer = TermiosTerminalRestorer {
            orig_termios,
            palette_changed: false,
        };
        let mut t = TermiosTerminal {
            size: Size::new(80, 30),
            restorer: None,
            ansi_buffer: AnsiFormatter::new(
                16384,
                if builder.use_rgb_for_palette {
                    AnsiFlags::None
                } else {
                    AnsiFlags::Use16ColorSchema
                },
            ),
        };

        if let Err(err) = listen_for_resizes() {
            return Err(Error::new(
                crate::system::ErrorKind::InitializationFailure,
                format!("Failed to setup terminal resize listener: {:?}", err),
            ));
        }

        if let Some(sz) = builder.size {
            t.size = sz;
        }

        match get_terminal_size() {
            Err(err) => {
                return Err(Error::new(crate::system::ErrorKind::InitializationFailure, err.to_string()));
            }
            Ok(size) => {
                if size != t.size {
                    if let Err(err) = set_terminal_size(&size) {
                        return Err(Error::new(crate::system::ErrorKind::InitializationFailure, err.to_string()));
                    }
                }
                t.size = size;
            }
        }
        restorer.palette_changed = builder.is_palette_changed();
        t.ansi_buffer.clear();
        t.ansi_buffer.enable_mouse_events();
        t.ansi_buffer.set_palette(builder.palette);
        //t.ansi_buffer.write_string("\x1b[?1000h\x1b[?1002h\x1b[?1003h");
        t.ansi_buffer.execute();
        t.restorer = Some(Box::new(restorer));
        Input::new().start(sender.clone());
        SizeReader::new(get_resize_notification().clone()).start(sender);
        Ok(t)
    }
}

impl Backend for TermiosTerminal {
    fn update_screen(&mut self, surface: &Surface) {
        //self.clear();
        self.ansi_buffer.render(surface, Point::new(0, 0));
        self.ansi_buffer.execute();
        // let _ = std::io::stdout().write_all(self.ansi_buffer.text().as_bytes());
        // let _ = std::io::stdout().flush();
    }

    fn on_resize(&mut self, new_size: Size) {
        self.size = new_size;
    }

    fn size(&self) -> Size {
        self.size
    }

    fn cell_size(&self) -> CellSize {
        crate::backend::termios::get_cell_size()
    }

    fn clipboard_text(&self) -> Option<String> {
        let mut ctx: ClipboardContext = ClipboardContext::new().ok()?;
        ctx.get_contents().ok()
    }

    fn set_clipboard_text(&mut self, text: &str) {
        let mut ctx: ClipboardContext = ClipboardContext::new().unwrap();
        ctx.set_contents(text.to_owned()).unwrap();
    }

    fn has_clipboard_text(&self) -> bool {
        let mut ctx: ClipboardContext = ClipboardContext::new().unwrap();
        ctx.get_contents().is_ok()
    }

    fn query_system_event(&mut self) -> Option<SystemEvent> {
        None
    }

    fn is_single_threaded(&self) -> bool {
        false
    }

    fn take_restorer(&mut self) -> Option<Box<dyn TerminalRestorer>> {
        self.restorer.take()
    }
}
