use appcui::prelude::*;
use std::ops::Range;

const COUNT: usize = 1_000_000;

#[Window(events = VirtualListBoxEvents)]
struct MyWin {
    data: Vec<String>,
    list: Handle<VirtualListBox>,
    log: Handle<ListBox>,
    requests: usize,
}

impl MyWin {
    fn new() -> Self {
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
            base: window!("Title:'Virtual list box (1.000.000 items)',a:c,w:100,h:25,flags:Sizeable"),
            data,
            list: Handle::None,
            log: Handle::None,
            requests: 0,
        };
        let mut vs = vsplitter!("65%,d:f");
        w.list = vs.add(
            vsplitter::Panel::Left,
            VirtualListBox::new(
                COUNT,
                layout!("d:f"),
                virtual_list_box::Flags::ScrollBars | virtual_list_box::Flags::MultiLine,
            ),
        );
        let mut p = panel!("caption:'Events',d:f,type: TopBar");
        w.log = p.add(listbox!("d:f,flags: ScrollBars+AutoScroll"));
        vs.add(vsplitter::Panel::Right, p);
        w.add(vs);
        w
    }

    fn log(&mut self, text: String) {
        let h = self.log;
        if let Some(log) = self.control_mut(h) {
            log.add(&text);
        }
    }
}

impl VirtualListBoxEvents for MyWin {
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

fn main() -> Result<(), appcui::system::Error> {
    App::new().window(MyWin::new).run()
}
