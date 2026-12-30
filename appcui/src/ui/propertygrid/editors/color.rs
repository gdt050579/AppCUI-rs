use super::{panel_inner_event, panel_inner_size, paint_panel_frame, StringArena, EditResult, EditorContext, EditorLayout, PropertyDescriptor, PropertyEditor, StoredValue};
use crate::prelude::*;

const RGB_SUPPORTED: bool = cfg!(feature = "TRUE_COLORS");
const PALETTE_COLORS: u8 = 16;
const GRID_COLUMNS: u8 = 4;
const SWATCH_WIDTH: i32 = 3;
const PANEL_HEIGHT: u32 = 5;
const BOTTOM_ROW: i32 = 4;
const TRANSPARENT_LABEL: &str = "[ ] Transparent";
const PALETTE_LABEL: &str = "PAL";
const RGB_LABEL: &str = "RGB";
const CHANNEL_NAMES: [&str; 3] = ["R", "G", "B"];
const CHANNEL_COLORS: [Color; 3] = [Color::Red, Color::Green, Color::Blue];
const BAR_X: i32 = 3;

#[derive(Copy, Clone, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Palette,
    Rgb,
}

#[derive(Copy, Clone, PartialEq, Eq, Default)]
enum Focus {
    #[default]
    Grid,
    Channel(u8),
    Transparent,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Hover {
    Swatch(u8),
    Transparent,
    PaletteTab,
    RgbTab,
}

#[derive(Copy, Clone, Default)]
pub(in super::super) struct ColorEditor {
    page: Page,
    index: u8,
    rgb: [u8; 3],
    transparent: bool,
    focus: Focus,
    size: Size,
    panel: Option<Size>,
    hovered: Option<Hover>,
    pressed_transparent: bool,
    dragging: Option<u8>,
}

impl ColorEditor {
    pub(super) fn layout(_: &'static PropertyDescriptor) -> EditorLayout {
        EditorLayout {
            min_width: if RGB_SUPPORTED { 27 } else { 19 },
            min_height: PANEL_HEIGHT as u8 + 2,
            prefered_hight: PANEL_HEIGHT as u8 + 2,
        }
    }

    fn is_panel(&self) -> bool {
        self.panel.is_some()
    }

    fn area(&self) -> Size {
        self.panel.unwrap_or(self.size)
    }

    fn palette_color(index: u8) -> Color {
        Color::from_value(index).unwrap_or(Color::Black)
    }

    fn rgb_tab_x(&self) -> i32 {
        self.area().width as i32 - 1 - RGB_LABEL.len() as i32
    }

    fn palette_tab_x(&self) -> i32 {
        self.rgb_tab_x() - 1 - PALETTE_LABEL.len() as i32
    }

    fn bar_width(&self) -> i32 {
        (self.area().width as i32 - BAR_X - 4).max(1)
    }

    fn color(&self) -> Color {
        if self.transparent {
            Color::Transparent
        } else {
            match self.page {
                Page::Palette => Self::palette_color(self.index),
                Page::Rgb => Color::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2]),
            }
        }
    }

    fn switch_page(&mut self) {
        if !RGB_SUPPORTED {
            return;
        }
        match self.page {
            Page::Palette => {
                if let Some((r, g, b)) = Self::palette_color(self.index).to_rgb() {
                    self.rgb = [r, g, b];
                }
                self.page = Page::Rgb;
                if self.focus == Focus::Grid {
                    self.focus = Focus::Channel(0);
                }
            }
            Page::Rgb => {
                self.index = Color::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2]).as_color_index().min(PALETTE_COLORS - 1);
                self.page = Page::Palette;
                if let Focus::Channel(_) = self.focus {
                    self.focus = Focus::Grid;
                }
            }
        }
        self.hovered = None;
    }

    fn select_swatch(&mut self, index: u8) {
        self.index = index.min(PALETTE_COLORS - 1);
        self.transparent = false;
        self.focus = Focus::Grid;
    }

    fn channel_value_at(&self, x: i32) -> u8 {
        let bar_width = self.bar_width();
        if bar_width <= 1 {
            return 255;
        }
        let position = (x - BAR_X).clamp(0, bar_width - 1);
        (position * 255 / (bar_width - 1)) as u8
    }

    fn change_channel(&mut self, channel: u8, value: u8) {
        self.rgb[channel as usize] = value;
        self.transparent = false;
    }

    fn step_selector(&mut self, forward: bool) {
        let current = if self.transparent {
            PALETTE_COLORS
        } else {
            match self.page {
                Page::Palette => self.index,
                Page::Rgb => Color::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2]).as_color_index().min(PALETTE_COLORS - 1),
            }
        };
        let count = PALETTE_COLORS + 1;
        let next = if forward { (current + 1) % count } else { (current + count - 1) % count };
        self.page = Page::Palette;
        if next == PALETTE_COLORS {
            self.transparent = true;
        } else {
            self.select_swatch(next);
        }
    }

    fn jump_to_letter(&mut self, character: char) {
        let wanted = character.to_lowercase().next().unwrap_or(character);
        for offset in 1..=PALETTE_COLORS {
            let index = (self.index + offset) % PALETTE_COLORS;
            let first = Self::palette_color(index).name().chars().next().and_then(|c| c.to_lowercase().next());
            if first == Some(wanted) {
                self.page = Page::Palette;
                self.select_swatch(index);
                return;
            }
        }
    }

    fn hover_at(&self, x: i32, y: i32) -> Option<Hover> {
        if y == BOTTOM_ROW {
            if (1..1 + TRANSPARENT_LABEL.len() as i32).contains(&x) {
                return Some(Hover::Transparent);
            }
            if RGB_SUPPORTED {
                if (self.palette_tab_x()..self.palette_tab_x() + PALETTE_LABEL.len() as i32).contains(&x) {
                    return Some(Hover::PaletteTab);
                }
                if (self.rgb_tab_x()..self.rgb_tab_x() + RGB_LABEL.len() as i32).contains(&x) {
                    return Some(Hover::RgbTab);
                }
            }
            return None;
        }
        if self.page == Page::Palette && (0..4).contains(&y) && (1..1 + SWATCH_WIDTH * GRID_COLUMNS as i32).contains(&x) {
            let column = ((x - 1) / SWATCH_WIDTH) as u8;
            return Some(Hover::Swatch(y as u8 * GRID_COLUMNS + column));
        }
        None
    }

    fn paint_palette(&self, surface: &mut Surface) {
        for index in 0..PALETTE_COLORS {
            let color = Self::palette_color(index);
            let x = 1 + (index % GRID_COLUMNS) as i32 * SWATCH_WIDTH;
            let y = (index / GRID_COLUMNS) as i32;
            surface.fill_horizontal_line_with_size(x, y, SWATCH_WIDTH as u32, Character::new(' ', Color::Black, color, CharFlags::None));
            let mark = color.contrast_color();
            if !self.transparent && index == self.index {
                surface.write_char(x + 1, y, Character::new(SpecialChar::CheckMark, mark, color, CharFlags::None));
            }
            if self.hovered == Some(Hover::Swatch(index)) {
                surface.write_char(x, y, Character::new(SpecialChar::TriangleLeft, mark, color, CharFlags::None));
                surface.write_char(x + 2, y, Character::new(SpecialChar::TriangleRight, mark, color, CharFlags::None));
            }
        }
    }

    fn paint_rgb(&self, surface: &mut Surface, theme: &Theme) {
        let width = self.area().width;
        let bar_width = self.bar_width();
        for channel in 0..3u8 {
            let y = channel as i32;
            let attr = if self.focus == Focus::Channel(channel) {
                theme.menu.text.pressed_or_selected
            } else {
                theme.menu.text.normal
            };
            surface.fill_horizontal_line_with_size(0, y, width, Character::with_attributes(' ', attr));
            surface.write_string(1, y, CHANNEL_NAMES[channel as usize], attr, false);
            let value = self.rgb[channel as usize] as i32;
            let filled = (value * bar_width + 127) / 255;
            let color = CHANNEL_COLORS[channel as usize];
            for i in 0..bar_width {
                let glyph = if i < filled { SpecialChar::Block100 } else { SpecialChar::Block25 };
                surface.write_char(BAR_X + i, y, Character::new(glyph, color, Color::Transparent, CharFlags::None));
            }
            let mut text = [0u8; 2];
            let hex = Self::hex_byte(self.rgb[channel as usize], &mut text);
            surface.write_string(width as i32 - 3, y, hex, attr, false);
        }
        let preview = Color::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2]);
        surface.fill_horizontal_line_with_size(1, 3, SWATCH_WIDTH as u32, Character::new(' ', Color::Black, preview, CharFlags::None));
        self.write_hex_color(surface, 1 + SWATCH_WIDTH + 1, 3, theme.menu.text.normal);
        if let Focus::Channel(channel) = self.focus {
            surface.set_cursor(width as i32 - 2, channel as i32);
        }
    }

    fn write_hex_color(&self, surface: &mut Surface, x: i32, y: i32, attr: CharAttribute) {
        surface.write_char(x, y, Character::with_attributes('#', attr));
        for (channel, value) in self.rgb.iter().enumerate() {
            let mut text = [0u8; 2];
            let hex = Self::hex_byte(*value, &mut text);
            surface.write_string(x + 1 + channel as i32 * 2, y, hex, attr, false);
        }
    }

    fn hex_byte(value: u8, buffer: &mut [u8; 2]) -> &str {
        const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
        buffer[0] = DIGITS[(value >> 4) as usize];
        buffer[1] = DIGITS[(value & 15) as usize];
        std::str::from_utf8(&buffer[..]).unwrap_or("??")
    }

    fn paint_bottom(&self, surface: &mut Surface, theme: &Theme) {
        let attr = match () {
            _ if self.focus == Focus::Transparent => theme.menu.text.pressed_or_selected,
            _ if self.hovered == Some(Hover::Transparent) => theme.menu.text.hovered,
            _ => theme.menu.text.normal,
        };
        surface.write_string(1, BOTTOM_ROW, TRANSPARENT_LABEL, attr, false);
        if self.transparent {
            surface.write_char(2, BOTTOM_ROW, Character::with_attributes(SpecialChar::CheckMark, theme.menu.symbol.normal));
        }
        if self.focus == Focus::Transparent {
            surface.set_cursor(2, BOTTOM_ROW);
        }
        if RGB_SUPPORTED {
            let tab_attr = |page: Page, hover: Hover| match () {
                _ if self.page == page => theme.menu.text.focused,
                _ if self.hovered == Some(hover) => theme.menu.text.hovered,
                _ => theme.menu.text.inactive,
            };
            surface.write_string(self.palette_tab_x(), BOTTOM_ROW, PALETTE_LABEL, tab_attr(Page::Palette, Hover::PaletteTab), false);
            surface.write_char(self.rgb_tab_x() - 1, BOTTOM_ROW, Character::with_attributes('|', theme.menu.text.normal));
            surface.write_string(self.rgb_tab_x(), BOTTOM_ROW, RGB_LABEL, tab_attr(Page::Rgb, Hover::RgbTab), false);
        }
    }

    fn paint_selector(&self, surface: &mut Surface, theme: &Theme) {
        let width = self.size.width as i32;
        let attr = theme.editor.focused;
        surface.clear(Character::with_attributes(' ', attr));
        surface.write_char(0, 0, Character::with_attributes(SpecialChar::TriangleLeft, attr));
        let color = self.color();
        if color != Color::Transparent {
            surface.fill_horizontal_line_with_size(2, 0, SWATCH_WIDTH as u32, Character::new(' ', Color::Black, color, CharFlags::None));
        }
        if self.page == Page::Rgb && !self.transparent {
            self.write_hex_color(surface, 2 + SWATCH_WIDTH + 1, 0, attr);
        } else {
            surface.write_string(2 + SWATCH_WIDTH + 1, 0, color.name(), attr, false);
        }
        surface.write_char(width - 1, 0, Character::with_attributes(SpecialChar::TriangleRight, attr));
    }

    fn panel_key(&mut self, key: Key, character: char) -> EditResult {
        match (self.page, self.focus) {
            (Page::Palette, Focus::Grid) => {
                let column = self.index % GRID_COLUMNS;
                let row = self.index / GRID_COLUMNS;
                match key.value() {
                    key!("Left") if column > 0 => self.select_swatch(self.index - 1),
                    key!("Right") if column + 1 < GRID_COLUMNS => self.select_swatch(self.index + 1),
                    key!("Up") if row > 0 => self.select_swatch(self.index - GRID_COLUMNS),
                    key!("Down") if row + 1 < PALETTE_COLORS / GRID_COLUMNS => self.select_swatch(self.index + GRID_COLUMNS),
                    key!("Down") => self.focus = Focus::Transparent,
                    key!("Home") => self.select_swatch(0),
                    key!("End") => self.select_swatch(PALETTE_COLORS - 1),
                    key!("Left") | key!("Right") | key!("Up") | key!("Space") => {}
                    _ if character != '\0' => self.jump_to_letter(character),
                    _ => return EditResult::Ignored,
                }
            }
            (_, Focus::Transparent) => match key.value() {
                key!("Up") => {
                    self.focus = match self.page {
                        Page::Palette => Focus::Grid,
                        Page::Rgb => Focus::Channel(2),
                    }
                }
                key!("Space") => self.transparent = !self.transparent,
                key!("Down") | key!("Left") | key!("Right") => {}
                _ if character != '\0' && self.page == Page::Palette => self.jump_to_letter(character),
                _ if character != '\0' => {}
                _ => return EditResult::Ignored,
            },
            (_, Focus::Channel(channel)) => {
                let value = self.rgb[channel as usize];
                match key.value() {
                    key!("Up") => self.focus = Focus::Channel(channel.saturating_sub(1)),
                    key!("Down") if channel < 2 => self.focus = Focus::Channel(channel + 1),
                    key!("Down") => self.focus = Focus::Transparent,
                    key!("Left") => self.change_channel(channel, value.saturating_sub(1)),
                    key!("Right") => self.change_channel(channel, value.saturating_add(1)),
                    key!("PageUp") => self.change_channel(channel, value.saturating_add(16)),
                    key!("PageDown") => self.change_channel(channel, value.saturating_sub(16)),
                    key!("Home") => self.change_channel(channel, 255),
                    key!("End") => self.change_channel(channel, 0),
                    _ if character != '\0' => {}
                    _ => return EditResult::Ignored,
                }
            }
            (Page::Rgb, Focus::Grid) => self.focus = Focus::Channel(0),
        }
        EditResult::Handled
    }

    fn panel_mouse(&mut self, event: &MouseEvent) -> EditResult {
        match event {
            MouseEvent::Over(point) => {
                self.hovered = self.hover_at(point.x, point.y);
                EditResult::Handled
            }
            MouseEvent::Leave => {
                self.hovered = None;
                EditResult::Ignored
            }
            MouseEvent::Pressed(data) => {
                self.pressed_transparent = false;
                self.dragging = None;
                match self.hover_at(data.x, data.y) {
                    Some(Hover::Swatch(index)) => {
                        self.select_swatch(index);
                        return EditResult::Commit;
                    }
                    Some(Hover::Transparent) => {
                        self.transparent = !self.transparent;
                        self.focus = Focus::Transparent;
                        self.pressed_transparent = true;
                    }
                    Some(Hover::PaletteTab) if self.page == Page::Rgb => self.switch_page(),
                    Some(Hover::RgbTab) if self.page == Page::Palette => self.switch_page(),
                    _ => {
                        if self.page == Page::Rgb && (0..3).contains(&data.y) && data.x >= BAR_X {
                            let channel = data.y as u8;
                            self.focus = Focus::Channel(channel);
                            if data.x < BAR_X + self.bar_width() {
                                self.change_channel(channel, self.channel_value_at(data.x));
                                self.dragging = Some(channel);
                            }
                        }
                    }
                }
                EditResult::Handled
            }
            MouseEvent::Drag(data) => match self.dragging {
                Some(channel) if self.page == Page::Rgb => {
                    self.change_channel(channel, self.channel_value_at(data.x));
                    EditResult::Handled
                }
                _ => EditResult::Ignored,
            },
            MouseEvent::Released(_) => {
                if self.dragging.take().is_some() {
                    EditResult::Handled
                } else {
                    EditResult::Ignored
                }
            }
            MouseEvent::DoubleClick(data) => {
                let pressed_transparent = std::mem::take(&mut self.pressed_transparent);
                match self.hover_at(data.x, data.y) {
                    Some(Hover::Swatch(index)) => {
                        self.select_swatch(index);
                        EditResult::Commit
                    }
                    Some(Hover::Transparent) if !pressed_transparent => {
                        self.transparent = !self.transparent;
                        self.focus = Focus::Transparent;
                        EditResult::Handled
                    }
                    _ => EditResult::Handled,
                }
            }
            _ => EditResult::Ignored,
        }
    }
}

impl PropertyEditor for ColorEditor {
    fn init(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) {
        self.size = ctx.size;
        self.hovered = None;
        self.pressed_transparent = false;
        self.dragging = None;
        let color = match ctx.value {
            StoredValue::Color(color) => color,
            _ => Color::Black,
        };
        self.transparent = color == Color::Transparent;
        if let Some((r, g, b)) = color.as_rgb() {
            self.page = Page::Rgb;
            self.rgb = [r, g, b];
            self.index = color.as_color_index().min(PALETTE_COLORS - 1);
            self.focus = Focus::Channel(0);
        } else {
            self.page = Page::Palette;
            self.index = if self.transparent { 0 } else { color.as_color_index().min(PALETTE_COLORS - 1) };
            self.rgb = color.to_rgb().map(|(r, g, b)| [r, g, b]).unwrap_or([0, 0, 0]);
            self.focus = if self.transparent { Focus::Transparent } else { Focus::Grid };
        }
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
    }

    fn set_panel(&mut self, size: Option<Size>) {
        self.panel = panel_inner_size(size);
        self.dragging = None;
    }

    fn paint(&self, surface: &mut Surface, theme: &Theme, _ctx: &EditorContext, _arena: &StringArena) {
        self.paint_selector(surface, theme);
    }

    fn paint_panel(&self, surface: &mut Surface, theme: &Theme, ctx: &EditorContext, _arena: &StringArena) {
        if !self.is_panel() || !paint_panel_frame(surface, theme, ctx, false, false) {
            return;
        }
        match self.page {
            Page::Palette => self.paint_palette(surface),
            Page::Rgb => self.paint_rgb(surface, theme),
        }
        self.paint_bottom(surface, theme);
    }

    fn on_key_pressed(&mut self, key: Key, character: char, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match key.value() {
            key!("Enter") => return EditResult::Commit,
            key!("Escape") => return EditResult::Cancel,
            key!("Tab") if RGB_SUPPORTED && self.is_panel() => {
                self.switch_page();
                return EditResult::Handled;
            }
            _ => {}
        }
        if self.is_panel() {
            self.hovered = None;
            return self.panel_key(key, character);
        }
        match key.value() {
            key!("Left") => self.step_selector(false),
            key!("Right") => self.step_selector(true),
            _ if character == '-' => self.step_selector(false),
            _ if character == '+' => self.step_selector(true),
            _ if character != '\0' => self.jump_to_letter(character),
            _ => return EditResult::Ignored,
        }
        EditResult::Handled
    }

    fn on_panel_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        self.panel_mouse(&panel_inner_event(event))
    }

    fn on_mouse_event(&mut self, event: &MouseEvent, _ctx: &mut EditorContext, _arena: &mut StringArena) -> EditResult {
        match event {
            MouseEvent::Pressed(data) => {
                self.step_selector(data.x != 0);
                EditResult::Handled
            }
            MouseEvent::DoubleClick(_) => EditResult::Handled,
            _ => EditResult::Ignored,
        }
    }

    fn commit(&mut self, ctx: &mut EditorContext, _arena: &mut StringArena) -> Result<(), String> {
        ctx.value = StoredValue::Color(self.color());
        Ok(())
    }
}
