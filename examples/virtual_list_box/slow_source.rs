//! Items that come from a slow source (a background task that needs 400 ms for every request).
//!
//! The requests are kept in a queue and served one at a time, newest first.
//! While a request waits, the user may scroll away: `is_item_requested` is used to drop the
//! requests that are no longer needed, and to stop a load that is no longer needed.
//! Every 37th item fails to load, to show the error placeholder.

use appcui::prelude::*;
use std::collections::VecDeque;
use std::ops::Range;
use std::time::Duration;

const COUNT: usize = 100_000;
const LATENCY: Duration = Duration::from_millis(400);
const TIME_PER_ITEM: Duration = Duration::from_millis(5);

// background task -> window
enum Message {
    WhatToLoad,
    Loaded(usize, String),
    Failed(usize),
}

// window -> background task
enum Answer {
    Load(Range<usize>),
    Nothing,
}

#[Window(events = VirtualListBoxEvents + BackgroundTaskEvents<Message,Answer> + WindowEvents)]
pub(crate) struct Win {
    list: Handle<VirtualListBox>,
    log: Handle<ListBox>,
    task: Handle<BackgroundTask<Message, Answer>>,
    queue: VecDeque<Range<usize>>,
    next: Option<Range<usize>>,
    loading: Option<Range<usize>>,
    stopping: bool,
}

impl Win {
    pub(crate) fn new() -> Self {
        let mut w = Self {
            base: window!("Title:'Slow source (100.000 items)',a:c,w:90%,h:90%,flags:Sizeable"),
            list: Handle::None,
            log: Handle::None,
            task: Handle::None,
            queue: VecDeque::new(),
            next: None,
            loading: None,
            stopping: false,
        };
        let mut list = VirtualListBox::new(COUNT, layout!("l:0,t:0,b:0,w:65%"), virtuallistbox::Flags::ScrollBars);
        list.set_loading_text("... loading");
        list.set_error_text("<failed to load>");
        w.list = w.add(list);
        let mut p = panel!("caption:'Events',l:65%,t:0,r:0,b:0,type: TopBar");
        w.log = p.add(listbox!("d:f,flags: ScrollBars+AutoScroll"));
        w.add(p);
        w
    }

    fn log(&mut self, text: String) {
        let h = self.log;
        if let Some(log) = self.control_mut(h) {
            log.add(&text);
        }
    }

    // the part of `range` that the list still waits for (None if the user scrolled away)
    fn still_needed(&self, range: Range<usize>) -> Option<Range<usize>> {
        let list = self.control(self.list)?;
        let start = range.clone().find(|&i| list.is_item_requested(i))?;
        let end = range.rev().find(|&i| list.is_item_requested(i))? + 1;
        Some(start..end)
    }

    // starts a background task for the newest request that is still needed
    fn load_next(&mut self) {
        while let Some(range) = self.queue.pop_back() {
            match self.still_needed(range.clone()) {
                Some(needed) => {
                    self.log(format!("loading {}..{} ({} waiting)", needed.start, needed.end, self.queue.len()));
                    self.next = Some(needed.clone());
                    self.loading = Some(needed);
                    self.task = BackgroundTask::<Message, Answer>::run(load_items, self.handle());
                    return;
                }
                None => self.log(format!("dropped {}..{} (not needed)", range.start, range.end)),
            }
        }
    }
}

impl VirtualListBoxEvents for Win {
    fn on_items_requested(&mut self, _handle: Handle<VirtualListBox>, interval: Range<usize>) {
        self.log(format!("queued {}..{}", interval.start, interval.end));
        self.queue.push_back(interval);
        match self.loading.clone() {
            None => self.load_next(),
            // the user moved away from the items that are being loaded: stop (`on_finish` starts the next load)
            Some(range) if !self.stopping && self.still_needed(range.clone()).is_none() => {
                self.stopping = true;
                self.log(format!("stopped {}..{} (not needed)", range.start, range.end));
                if let Some(task) = self.background_task(self.task) {
                    task.stop();
                }
            }
            Some(_) => {}
        }
    }
}

impl BackgroundTaskEvents<Message, Answer> for Win {
    fn on_update(&mut self, value: Message, _: &BackgroundTask<Message, Answer>) -> EventProcessStatus {
        let h = self.list;
        if let Some(list) = self.control_mut(h) {
            match value {
                // the item might not be needed any more (the list was scrolled in the mean time)
                Message::Loaded(index, text) if list.is_item_requested(index) => list.update_item(index, &text),
                Message::Failed(index) if list.is_item_requested(index) => list.set_item_error(index),
                _ => {}
            }
        }
        EventProcessStatus::Processed
    }

    fn on_query(&mut self, _: Message, _: &BackgroundTask<Message, Answer>) -> Answer {
        match self.next.take() {
            Some(range) => Answer::Load(range),
            None => Answer::Nothing,
        }
    }

    fn on_finish(&mut self, _: &BackgroundTask<Message, Answer>) -> EventProcessStatus {
        self.loading = None;
        self.stopping = false;
        self.load_next();
        EventProcessStatus::Processed
    }
}

impl WindowEvents for Win {
    fn on_cancel(&mut self) -> ActionRequest {
        // stop the background task (if any) before the window is closed
        self.queue.clear();
        if let Some(task) = self.background_task(self.task) {
            task.stop();
        }
        ActionRequest::Allow
    }
}

// runs on a separate thread: asks what to load, waits like a slow server, then sends the items one by one
fn load_items(conector: &BackgroundTaskConector<Message, Answer>) {
    let Some(Answer::Load(range)) = conector.query(Message::WhatToLoad) else {
        return;
    };
    std::thread::sleep(LATENCY);
    for index in range {
        if conector.should_stop() {
            return;
        }
        std::thread::sleep(TIME_PER_ITEM);
        let message = if index % 37 == 36 {
            Message::Failed(index)
        } else {
            Message::Loaded(index, format!("Record #{index:06}: loaded from a slow source"))
        };
        if !conector.notify(message) {
            return;
        }
    }
}
