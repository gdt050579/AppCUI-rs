use std::collections::VecDeque;

use crate::system::{Handle, RuntimeManager, SystemEvent};
use super::Timer;

/// What the Timer.Assert debug command can check about a timer
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum TimerStatus {
    /// created, but not started yet
    Ready,
    Running,
    Paused,
    /// stopped (its slot is freed at the end of the current step)
    Stopped,
}
impl TimerStatus {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            TimerStatus::Ready => "ready",
            TimerStatus::Running => "running",
            TimerStatus::Paused => "paused",
            TimerStatus::Stopped => "stopped",
        }
    }
}

/// One used timer slot, as reported to the Timer.Assert debug command
#[derive(Copy, Clone, Debug)]
pub(crate) struct TimerSlotStatus {
    pub(crate) slot: usize,
    pub(crate) status: TimerStatus,
    pub(crate) tick: u64,
    /// index of the control that owns the timer (None while the control is not registered yet)
    pub(crate) control: Option<usize>,
}

pub(crate) struct TimerManager {
    slots: Vec<Option<Timer>>,
    last_id: u32,
}

impl TimerManager {
    pub(crate) fn new(capacity: u8) -> Self {
        let mut r = Self {
            slots: Vec::with_capacity(capacity as usize),
            last_id: 1,
        };
        for _ in 0..capacity {
            r.slots.push(None);
        }
        r
    }
    pub(crate) fn allocate_for(&mut self, control_handle: Handle<()>) -> Handle<Timer> {
        // find first empty slot
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if slot.is_none() {
                let handle: Handle<Timer> = Handle::with_id(self.last_id, index as u32);
                *slot = Some(Timer::new(control_handle, handle));
                self.last_id += 1;
                return handle;
            }
        }
        Handle::None
    }
    pub(crate) fn get_mut(&mut self, handle: Handle<Timer>) -> Option<&mut Timer> {
        if handle.index() < self.slots.len() {
            self.slots[handle.index()].as_mut().filter(|timer| timer.handle() == handle)
        } else {
            None
        }
    }
    pub(crate) fn update_control_handle(&mut self, handle: Handle<Timer>, control_handle: Handle<()>) {
        if let Some(timer) = self.get_mut(handle) {
            timer.update_control_handle(control_handle);
        }
    }
    pub(crate) fn update_threads(&mut self) {

        let rm = RuntimeManager::get();
        let simulated = rm.is_single_threaded();
        for slot in self.slots.iter_mut() {
            if let Some(timer) = slot {
                if timer.is_ready() {
                    // we need to start a new timer
                    if simulated {
                        timer.start_simulated();
                    } else {
                        timer.start_thread(rm.get_system_event_sender());
                    }
                } else if timer.is_closed() {
                    // timer is about to close (empty the slot)
                    *slot = None;
                }
            }
        }
    }
    /// One step of a tick round: the first running (simulated) timer whose slot is `from_slot` or later
    /// receives its next tick. Returns the slot where the next step continues, or `None` if the round is over.
    /// Timers are ticked one at a time, so a tick that pauses or stops another timer is seen by the rest of
    /// the round.
    pub(crate) fn simulate_tick(&mut self, from_slot: usize, events: &mut VecDeque<SystemEvent>) -> Option<usize> {
        for (index, slot) in self.slots.iter_mut().enumerate().skip(from_slot) {
            if let Some(event) = slot.as_mut().and_then(|timer| timer.simulated_tick()) {
                events.push_back(event);
                return Some(index + 1);
            }
        }
        None
    }
    /// every used slot, in slot order (used by the Timer.Assert debug command)
    pub(crate) fn status_list(&self) -> Vec<TimerSlotStatus> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(slot, timer)| {
                timer.as_ref().map(|timer| {
                    let (status, tick) = timer.status();
                    let control = timer.control_handle();
                    TimerSlotStatus {
                        slot,
                        status,
                        tick,
                        control: if control.is_none() { None } else { Some(control.index()) },
                    }
                })
            })
            .collect()
    }
    pub(crate) fn control_handle(&self, index: u8) -> Handle<()> {
        if (index as usize) < self.slots.len() {
            if let Some(timer) = &self.slots[index as usize] {
                return timer.control_handle();
            }
        }
        Handle::None
    }
    pub(crate) fn index_mut(&mut self, index: u8) -> Option<&mut Timer> {
        if (index as usize) < self.slots.len() {
            if let Some(timer) = &mut self.slots[index as usize] {
                Some(timer)
            } else {
                None
            }
        } else {
            None
        }
    }
    pub(crate) fn terminate_thread(&mut self, index: usize) {
        if index < self.slots.len() {
            if let Some(timer) = &mut self.slots[index] {
                timer.stop();
            }
            self.slots[index] = None;
        } 
    }
}
