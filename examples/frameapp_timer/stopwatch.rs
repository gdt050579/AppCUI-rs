pub struct Stopwatch {
    fps: u64,
    running: bool,
    started: bool,
    elapsed_ticks: u64,
    last_ticks: u64,
}
impl Stopwatch {
    pub fn new(fps: u32) -> Self {
        Self {
            fps: fps.max(1) as u64,
            running: false,
            started: false,
            elapsed_ticks: 0,
            last_ticks: 0,
        }
    }
    pub fn update(&mut self, ticks: u64) {
        if self.running {
            self.elapsed_ticks += ticks.saturating_sub(self.last_ticks);
        }
        self.last_ticks = ticks;
    }
    pub fn start(&mut self) {
        self.started = true;
        self.running = true;
        self.elapsed_ticks = 0;
    }
    pub fn pause(&mut self) {
        self.running = false;
    }
    pub fn resume(&mut self) {
        if self.started {
            self.running = true;
        }
    }
    pub fn seconds(&self) -> u64 {
        self.elapsed_ticks / self.fps
    }
    pub fn is_running(&self) -> bool {
        self.running
    }
    pub fn is_paused(&self) -> bool {
        self.started && !self.running
    }
}
