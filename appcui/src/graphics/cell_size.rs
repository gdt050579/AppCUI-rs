use std::sync::atomic::{AtomicU32, Ordering};

static CURRENT_CELL_SIZE: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSize {
    /// Width of a single character cell in pixels
    pub width: u16,
    /// Height of a single character cell in pixels
    pub height: u16,
}

impl CellSize {
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    pub const fn default_size() -> Self {
        Self { width: 8, height: 16 }
    }

    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0
    }

    pub(crate) fn current() -> CellSize {
        let value = CURRENT_CELL_SIZE.load(Ordering::Relaxed);
        let cell_size = CellSize::new((value >> 16) as u16, value as u16);
        if cell_size.is_valid() {
            cell_size
        } else {
            CellSize::default()
        }
    }

    pub(crate) fn set_current(cell_size: CellSize) {
        CURRENT_CELL_SIZE.store(((cell_size.width as u32) << 16) | (cell_size.height as u32), Ordering::Relaxed);
    }
}

impl Default for CellSize {
    fn default() -> Self {
        Self::default_size()
    }
}
