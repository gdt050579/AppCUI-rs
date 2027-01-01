//! Examples for the `VirtualListBox` control.
//!
//! Use the `Example` menu to open them:
//! * `1.000.000 items` - a large list of strings served through `on_items_requested`
//! * `Emoji` - check boxes, large icons, colors and descriptions with 1 to 3 lines
//! * `Slow source` - the items come from a background task that needs 300 ms for every request

use appcui::prelude::*;
use appcui::ui::appbar::*;

mod emoji;
mod million;
mod slow_source;

#[Desktop(events    = [MenuEvents,DesktopEvents,AppBarEvents],
          overwrite = OnPaint,
          commands  = [ShowMillion, ShowEmoji, ShowSlowSource,
                       Exit, About,
                       NoArrange, Cascade, Vertical, Horizontal, Grid])]
struct MyDesktop {
    arrange_method: Option<desktop::ArrangeWindowsMethod>,
    menu_arrange: Handle<MenuButton>,
    menu_example: Handle<MenuButton>,
    menu_help: Handle<MenuButton>,
}
impl MyDesktop {
    fn new() -> Self {
        Self {
            base: Desktop::new(),
            arrange_method: None,
            menu_arrange: Handle::None,
            menu_example: Handle::None,
            menu_help: Handle::None,
        }
    }
    fn update_arrange_windows_method(&mut self, method: Option<desktop::ArrangeWindowsMethod>) {
        self.arrange_method = method;
        if let Some(method) = method {
            self.arrange_windows(method);
        }
    }
}
impl OnPaint for MyDesktop {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme) {
        let attr = CharAttribute::with_color(theme.desktop.character.foreground, theme.desktop.character.background);
        surface.clear(Character::with_attributes(' ', attr));
        let size = surface.size();
        let text = "Open an example from the 'Example' menu";
        let x = (size.width as i32 - text.len() as i32) / 2;
        surface.write_string(x, size.height as i32 / 2, text, attr, false);
    }
}
impl DesktopEvents for MyDesktop {
    fn on_update_window_count(&mut self, _count: usize) {
        let m = self.arrange_method;
        if let Some(method) = m {
            self.arrange_windows(method);
        }
    }

    fn on_start(&mut self) {
        self.menu_arrange = self.appbar().add(MenuButton::new(
            "&Windows",
            menu!(
                "
            class: MyDesktop, items:[
                {'&No arrangament',cmd: NoArrange, select: true},
                {&Cascade,cmd: Cascade, select: false},
                {&Vertical,cmd: Vertical, select: false},
                {&Horizontal,cmd: Horizontal, select: false},
                {&Grid,cmd: Grid, select: false},
            ]
        "
            ),
            0,
            Side::Left,
        ));
        self.menu_example = self.appbar().add(MenuButton::new(
            "&Example",
            menu!(
                "
            class: MyDesktop, items:[
                {'&1.000.000 items',cmd: ShowMillion},
                {&Emoji,cmd: ShowEmoji},
                {'&Slow source',cmd: ShowSlowSource},
            ]
        "
            ),
            0,
            Side::Left,
        ));
        self.menu_help = self.appbar().add(MenuButton::new(
            "&Help",
            menu!(
                "
            class: MyDesktop, items:[
                {&About,cmd: About},
                {E&xit,cmd: Exit},
            ]
        "
            ),
            0,
            Side::Left,
        ));
    }
}
impl MenuEvents for MyDesktop {
    fn on_select(&mut self, _menu: Handle<Menu>, _item: Handle<menu::SingleChoice>, command: mydesktop::Commands) {
        match command {
            mydesktop::Commands::NoArrange => self.update_arrange_windows_method(None),
            mydesktop::Commands::Cascade => self.update_arrange_windows_method(Some(desktop::ArrangeWindowsMethod::Cascade)),
            mydesktop::Commands::Vertical => self.update_arrange_windows_method(Some(desktop::ArrangeWindowsMethod::Vertical)),
            mydesktop::Commands::Horizontal => self.update_arrange_windows_method(Some(desktop::ArrangeWindowsMethod::Horizontal)),
            mydesktop::Commands::Grid => self.update_arrange_windows_method(Some(desktop::ArrangeWindowsMethod::Grid)),
            _ => {}
        }
    }
    fn on_command(&mut self, _menu: Handle<Menu>, _item: Handle<menu::Command>, command: mydesktop::Commands) {
        match command {
            mydesktop::Commands::ShowMillion => {
                self.add_window(million::Win::new());
            }
            mydesktop::Commands::ShowEmoji => {
                self.add_window(emoji::Win::new());
            }
            mydesktop::Commands::ShowSlowSource => {
                self.add_window(slow_source::Win::new());
            }
            mydesktop::Commands::Exit => self.close(),
            mydesktop::Commands::About => {
                dialogs::message("Virtual List Box Example", "Examples of the VirtualListBox control in AppCUI");
            }
            _ => {}
        }
    }
}
impl AppBarEvents for MyDesktop {
    fn on_update(&self, appbar: &mut AppBar) {
        appbar.show(self.menu_example);
        appbar.show(self.menu_arrange);
        appbar.show(self.menu_help);
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::new().desktop(MyDesktop::new()).app_bar().run()
}
