use appcui::prelude::*;

struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn new(text: &str, done: bool) -> Self {
        Self {
            text: text.to_string(),
            done,
        }
    }
}

#[Window(events = ButtonEvents+ListBoxEvents+CommandBarEvents, commands = [Add, Delete])]
struct TodoWin {
    tasks: Vec<Task>,
    list: Handle<ListBox>,
    status: Handle<Label>,
    b_add: Handle<Button>,
    b_delete: Handle<Button>,
}

impl TodoWin {
    fn new() -> Self {
        let mut win = TodoWin {
            base: window!("'To-do list',a:c,w:50,h:14"),
            tasks: vec![
                Task::new("Read the AppCUI book", true),
                Task::new("Write a to-do list example", false),
                Task::new("Buy milk", false),
            ],
            list: Handle::None,
            status: Handle::None,
            b_add: Handle::None,
            b_delete: Handle::None,
        };
        win.status = win.add(label!("'',l:1,r:1,b:2,h:1"));
        win.b_add = win.add(button!("&Add,x:1,y:10,w:14"));
        win.b_delete = win.add(button!("&Delete,x:16,y:10,w:14"));
        // the list is added last so that it has the focus when the window is shown
        win.list = win.add(listbox!("l:1,t:1,r:1,b:4,flags: ScrollBars+CheckBoxes,em:'Nothing to do'"));
        win.refresh(0);
        win
    }

    // The ListBox has no method to remove or change a single item, so the tasks are kept
    // in `self.tasks` and the control is filled again after every change.
    fn refresh(&mut self, index: usize) {
        let done = self.tasks.iter().filter(|t| t.done).count();
        let text = format!("{} of {} tasks done", done, self.tasks.len());
        let h = self.status;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(&text);
        }
        let items: Vec<listbox::Item> = self.tasks.iter().map(|t| listbox::Item::new(&t.text, t.done)).collect();
        let h = self.list;
        if let Some(list) = self.control_mut(h) {
            list.clear();
            for item in items {
                list.add_item(item);
            }
            if list.count() > 0 {
                list.set_index(index.min(list.count() - 1));
            }
        }
        // keep the focus on the list so that Space and the arrow keys keep working after a button was used
        self.request_focus_for_control(h);
    }

    fn add_task(&mut self) {
        // the dialog returns None if it was cancelled
        let validation = |value: &String| {
            if value.trim().is_empty() {
                Err(String::from("The task can not be empty"))
            } else {
                Ok(())
            }
        };
        if let Some(text) = dialogs::input::<String>("New task", "What needs to be done ?", None, Some(validation)) {
            self.tasks.push(Task::new(text.trim(), false));
            self.refresh(self.tasks.len() - 1);
        }
    }

    fn delete_task(&mut self) {
        let index = self.control(self.list).map(|list| list.index()).unwrap_or(0);
        if index < self.tasks.len() {
            self.tasks.remove(index);
            self.refresh(index);
        }
    }
}

impl ListBoxEvents for TodoWin {
    // Called when a task is checked or unchecked with Space, Enter or a mouse click.
    // The control has already updated the checkbox, so only the model and the status have to change.
    fn on_item_checked(&mut self, _handle: Handle<ListBox>, index: usize, checked: bool) -> EventProcessStatus {
        if let Some(task) = self.tasks.get_mut(index) {
            task.done = checked;
            self.refresh(index);
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}

impl ButtonEvents for TodoWin {
    // Called when a button is clicked or its hotkey (Alt+A, Alt+D) is pressed.
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.b_add {
            self.add_task();
            return EventProcessStatus::Processed;
        }
        if handle == self.b_delete {
            self.delete_task();
            return EventProcessStatus::Processed;
        }
        EventProcessStatus::Ignored
    }
}

impl CommandBarEvents for TodoWin {
    // The command bar (the last line of the screen) binds the Insert and Delete keys to
    // the same actions as the buttons. Its entries can also be clicked with the mouse.
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        commandbar.set(key!("Insert"), "Add task", todowin::Commands::Add);
        commandbar.set(key!("Delete"), "Delete task", todowin::Commands::Delete);
    }

    fn on_event(&mut self, command_id: todowin::Commands) {
        match command_id {
            todowin::Commands::Add => self.add_task(),
            todowin::Commands::Delete => self.delete_task(),
        }
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().command_bar().window(TodoWin::new).run()
}
