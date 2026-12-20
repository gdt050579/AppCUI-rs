use crate::prelude::*;

const MIN_HEIGHT: u32 = 3;
const MIN_WIDTH: u32 = 5;
const INFO_MAX_WIDTH: u32 = 60;
const INFO_MAX_ROWS: u32 = 10;
const LIST_MIN_WIDTH: u32 = 12;
const LIST_MAX_WIDTH: u32 = 50;
pub(super) const LIST_ROWS: u32 = 8;

pub(super) fn place(x: i32, y: i32, width: u32, height: u32, area: Size, above: bool) -> Option<Rect> {
    let width = width.min(area.width);
    if width < MIN_WIDTH || height < MIN_HEIGHT || y < 0 || y >= area.height as i32 {
        return None;
    }
    let space_above = y as u32;
    let space_below = area.height - y as u32 - 1;
    let fits_above = height <= space_above;
    let fits_below = height <= space_below;
    let (top, height) = if fits_above && (above || !fits_below) {
        (y - height as i32, height)
    } else if fits_below {
        (y + 1, height)
    } else if space_above >= space_below && space_above >= MIN_HEIGHT {
        (0, space_above)
    } else if space_below >= MIN_HEIGHT {
        (y + 1, space_below)
    } else {
        return None;
    };
    let left = x.clamp(0, (area.width - width) as i32);
    Some(Rect::with_size(left, top, width as u16, height as u16))
}

fn draw_frame(surface: &mut Surface, rect: Rect, attr: CharAttribute) {
    surface.fill_rect(rect, Character::with_attributes(' ', attr));
    surface.draw_rect(rect, LineType::Single, attr);
}

fn write_clipped(surface: &mut Surface, x: i32, y: i32, limit: i32, text: &str, attr: CharAttribute) {
    for (i, ch) in text.chars().enumerate() {
        let cx = x + i as i32;
        if cx >= limit {
            break;
        }
        surface.write_char(cx, y, Character::with_attributes(ch, attr));
    }
}

pub(super) struct InfoBox {
    text: String,
}

impl InfoBox {
    pub(super) fn new(text: &str) -> Option<Self> {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if text.trim().is_empty() {
            return None;
        }
        Some(Self { text })
    }

    fn lines(&self, area_width: u32) -> Vec<String> {
        let inner = (INFO_MAX_WIDTH.min(area_width).saturating_sub(4)).max(1) as usize;
        let mut lines = Vec::new();
        for line in self.text.split('\n') {
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                lines.push(String::new());
                continue;
            }
            for chunk in chars.chunks(inner) {
                lines.push(chunk.iter().collect());
            }
        }
        lines
    }

    pub(super) fn rect(&self, x: i32, y: i32, area: Size) -> Option<Rect> {
        let lines = self.lines(area.width);
        let inner = lines.iter().map(|l| l.chars().count() as u32).max().unwrap_or(0);
        let height = (lines.len() as u32).min(INFO_MAX_ROWS) + 2;
        place(x, y, inner + 4, height, area, true)
    }

    pub(super) fn paint(&self, surface: &mut Surface, rect: Rect, attr: CharAttribute, area: Size) {
        draw_frame(surface, rect, attr);
        let limit = rect.right() - 1;
        let rows = rect.height().saturating_sub(2) as usize;
        for (row, line) in self.lines(area.width).iter().take(rows).enumerate() {
            write_clipped(surface, rect.left() + 2, rect.top() + 1 + row as i32, limit, line, attr);
        }
    }
}

#[derive(Copy, Clone)]
pub(super) struct ListColors {
    pub(super) normal: CharAttribute,
    pub(super) selected: CharAttribute,
    pub(super) detail: CharAttribute,
    pub(super) selected_detail: CharAttribute,
}

pub(super) struct Suggestions {
    items: Vec<String>,
    values: Vec<String>,
    start: usize,
    origin: usize,
    matches: Vec<usize>,
    index: usize,
    first: usize,
}

impl Suggestions {
    pub(super) fn new(items: Vec<(String, String)>, start: usize, origin: usize) -> Self {
        let (items, values) = items.into_iter().unzip();
        Self {
            items,
            values,
            start,
            origin,
            matches: Vec::new(),
            index: 0,
            first: 0,
        }
    }

    #[inline(always)]
    pub(super) fn start(&self) -> usize {
        self.start
    }

    #[inline(always)]
    pub(super) fn origin(&self) -> usize {
        self.origin
    }

    pub(super) fn filter(&mut self, prefix: &str) -> bool {
        let prefix = prefix.to_lowercase();
        let matches: Vec<usize> = (0..self.items.len())
            .filter(|&i| prefix.is_empty() || self.items[i].to_lowercase().contains(&prefix))
            .collect();
        if matches != self.matches {
            self.matches = matches;
            self.index = 0;
            self.first = 0;
        }
        !self.matches.is_empty()
    }

    pub(super) fn move_by(&mut self, delta: i32) {
        if self.matches.is_empty() {
            return;
        }
        let last = self.matches.len() as i32 - 1;
        self.index = (self.index as i32 + delta).clamp(0, last) as usize;
    }

    pub(super) fn selected_value(&self) -> Option<&str> {
        self.matches.get(self.index).map(|&i| self.values[i].as_str())
    }

    fn first_visible(&self, rows: usize) -> usize {
        if rows == 0 {
            return 0;
        }
        if self.index < self.first {
            self.index
        } else if self.index >= self.first + rows {
            self.index + 1 - rows
        } else {
            self.first
        }
    }

    fn keep_visible(&mut self, rows: usize) {
        self.first = self.first_visible(rows);
    }

    fn detail(&self, item: usize) -> Option<&str> {
        let value = self.values[item].as_str();
        (value != self.items[item]).then_some(value)
    }

    fn name_width(&self) -> u32 {
        self.matches.iter().map(|&i| self.items[i].chars().count() as u32).max().unwrap_or(0)
    }

    fn detail_width(&self) -> u32 {
        self.matches
            .iter()
            .filter_map(|&i| self.detail(i))
            .map(|d| d.chars().count() as u32)
            .max()
            .unwrap_or(0)
    }

    pub(super) fn rect(&self, x: i32, y: i32, area: Size) -> Option<Rect> {
        let detail = self.detail_width();
        let inner = self.name_width() + if detail > 0 { detail + 2 } else { 0 };
        let width = (inner + 4).clamp(LIST_MIN_WIDTH, LIST_MAX_WIDTH);
        let height = (self.matches.len() as u32).min(LIST_ROWS) + 2;
        place(x, y, width, height, area, false)
    }

    pub(super) fn item_at(&self, rect: Rect, x: i32, y: i32) -> Option<usize> {
        if !rect.contains(Point::new(x, y)) {
            return None;
        }
        let rows = rect.height().saturating_sub(2) as usize;
        let row = y - rect.top() - 1;
        if row < 0 || row as usize >= rows {
            return None;
        }
        let index = self.first_visible(rows) + row as usize;
        (index < self.matches.len()).then_some(index)
    }

    pub(super) fn select(&mut self, index: usize, rect: Rect) -> bool {
        if index >= self.matches.len() || index == self.index {
            return false;
        }
        self.index = index;
        self.keep_visible(rect.height().saturating_sub(2) as usize);
        true
    }

    pub(super) fn scroll_into_view(&mut self, rect: Rect) {
        self.keep_visible(rect.height().saturating_sub(2) as usize);
    }

    pub(super) fn paint(&self, surface: &mut Surface, rect: Rect, attr: ListColors) {
        draw_frame(surface, rect, attr.normal);
        let rows = rect.height().saturating_sub(2) as usize;
        let inner = rect.width().saturating_sub(2);
        let first = self.first_visible(rows);
        let limit = rect.right() - 1;
        let detail_x = rect.left() + 4 + self.name_width() as i32;
        for (row, index) in (first..self.matches.len()).take(rows).enumerate() {
            let y = rect.top() + 1 + row as i32;
            let item = self.matches[index];
            let (name_attr, detail_attr) = if index == self.index {
                surface.fill_horizontal_line_with_size(rect.left() + 1, y, inner, Character::with_attributes(' ', attr.selected));
                (attr.selected, attr.selected_detail)
            } else {
                (attr.normal, attr.detail)
            };
            write_clipped(surface, rect.left() + 2, y, limit, &self.items[item], name_attr);
            if let Some(detail) = self.detail(item) {
                write_clipped(surface, detail_x, y, limit, detail, detail_attr);
            }
        }
    }
}
