use std::time::Duration;

use crate::graphics::Size;

#[derive(Copy, Clone, Debug)]
pub struct Statistics {
    pub init_time: Duration,
    pub run_time: Duration,
    pub uninit_time: Duration,
    pub update_screen_time: Duration,
    pub update_screen_count: usize,
    pub terminal_size: Size,
}
impl Statistics {
    pub(crate) const fn new() -> Self {
        Self {
            init_time: Duration::ZERO,
            run_time: Duration::ZERO,
            uninit_time: Duration::ZERO,
            update_screen_time: Duration::ZERO,
            update_screen_count: 0,
            terminal_size: Size { width: 0, height: 0 },
        }
    }
}
