//! 1.000.000 strings kept by the window and served through `on_items_requested`.

use appcui::prelude::*;
use std::ops::Range;

const COUNT: usize = 1_000_000;

#[Window(events = VirtualListBoxEvents)]
pub(crate) struct Win {
    data: Vec<String>,
    list: Handle<VirtualListBox>,
    log: Handle<ListBox>,
    requests: usize,
}

impl Win {
    pub(crate) fn new() -> Self {
        let data = (0..COUNT)
            .map(|i| {
                if i % 10 == 9 {
                    format!("Item #{i}\n    a second line for item {i}")
                } else {
                    format!("Item #{i}: the quick brown fox jumps over the lazy dog")
                }
            })
            .collect();
        let mut w = Self {
            base: window!("Title:'1.000.000 items',a:c,w:90%,h:90%,flags:Sizeable"),
            data,
            list: Handle::None,
            log: Handle::None,
            requests: 0,
        };
        w.list = w.add(VirtualListBox::new(
            COUNT,
            layout!("l:0,t:0,b:0,w:65%"),
            virtuallistbox::Flags::ScrollBars | virtuallistbox::Flags::MultiLine,
        ));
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
}

impl VirtualListBoxEvents for Win {
    fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {
        self.requests += 1;
        self.log(format!("#{} request {}..{} ({} items)", self.requests, interval.start, interval.end, interval.len()));
        // `control_mut` borrows the whole window, so move the data out while the items are copied
        let data = std::mem::take(&mut self.data);
        if let Some(list) = self.control_mut(handle) {
            for index in interval {
                if let Some(text) = data.get(index) {
                    list.update_item(index, text);
                }
            }
        }
        self.data = data;
    }

    fn on_current_item_changed(&mut self, _handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        self.log(format!("current item: {index}"));
        EventProcessStatus::Processed
    }
}
