use appcui::prelude::*;
use std::time::Duration;

const TICK: Duration = Duration::from_millis(250);

/// A value that moves up and down at random between two limits (replace it with a real reading).
struct Simulated {
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    seed: u32,
}

impl Simulated {
    fn new(value: f64, min: f64, max: f64, step: f64, seed: u32) -> Self {
        Self { value, min, max, step, seed }
    }
    fn next(&mut self) -> f64 {
        // xorshift: good enough for a demo, and it needs no dependencies
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let direction = (self.seed % 2001) as f64 / 1000.0 - 1.0; // -1.0 .. 1.0
        self.value = (self.value + direction * self.step).clamp(self.min, self.max);
        self.value
    }
}

#[Window(events = TimerEvents)]
struct Monitor {
    cpu: Handle<Sparkline<u32>>,
    memory: Handle<Sparkline<u32>>,
    sensor: Handle<Sparkline<f32>>,
    network: Handle<Sparkline<u32>>,
    cpu_source: Simulated,
    memory_source: Simulated,
    sensor_source: Simulated,
    network_source: Simulated,
}

impl Monitor {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Monitor,a:c,w:60,h:11,flags:Sizeable"),
            cpu: Handle::None,
            memory: Handle::None,
            sensor: Handle::None,
            network: Handle::None,
            cpu_source: Simulated::new(40.0, 0.0, 100.0, 18.0, 11),
            memory_source: Simulated::new(55.0, 30.0, 90.0, 4.0, 222),
            sensor_source: Simulated::new(21.5, 18.0, 25.0, 0.3, 3333),
            network_source: Simulated::new(900.0, 0.0, 12000.0, 1500.0, 44444),
        };
        // percentages: a fixed scale, so that the height of a bar always means the same thing
        w.add(label!("CPU,x:1,y:1,w:8"));
        w.cpu = w.add(sparkline!("u32,scale:Fixed(0,100),nf:{dec,suffix:'%'},flags:ShowValue,l:10,r:1,t:1"));
        w.add(label!("Memory,x:1,y:3,w:8"));
        w.memory = w.add(sparkline!("u32,scale:Fixed(0,100),nf:{dec,suffix:'%'},color:green,flags:ShowValue,l:10,r:1,t:3"));
        // small changes: the default scale (FitData) makes them visible
        w.add(label!("Sensor,x:1,y:5,w:8"));
        w.sensor = w.add(sparkline!("f32,color:yellow,flags:ShowValue,l:10,r:1,t:5"));
        // traffic can drop to zero, so the scale includes zero
        w.add(label!("Network,x:1,y:7,w:8"));
        w.network = w.add(sparkline!("u32,scale:FromZero,nf:{dec,group:3,suffix:' KB/s'},vw:11,flags:ShowValue,l:10,r:1,t:7"));
        // some history, so that the charts are not empty at the start
        for _ in 0..200 {
            w.read_values();
        }
        if let Some(timer) = w.timer() {
            timer.start(TICK);
        }
        w
    }

    fn read_values(&mut self) {
        let (cpu, memory, sensor, network) = (self.cpu, self.memory, self.sensor, self.network);
        let value = self.cpu_source.next() as u32;
        if let Some(s) = self.control_mut(cpu) {
            s.add_value(value);
        }
        let value = self.memory_source.next() as u32;
        if let Some(s) = self.control_mut(memory) {
            s.add_value(value);
        }
        let value = self.sensor_source.next() as f32;
        if let Some(s) = self.control_mut(sensor) {
            s.add_value(value);
        }
        let value = self.network_source.next() as u32;
        if let Some(s) = self.control_mut(network) {
            s.add_value(value);
        }
    }
}

impl TimerEvents for Monitor {
    fn on_update(&mut self, _ticks: u64) -> EventProcessStatus {
        self.read_values();
        EventProcessStatus::Processed // repaints the window
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(Monitor::new).run()
}
