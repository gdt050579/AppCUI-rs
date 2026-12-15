use crate::digits_painter::{DigitsPainter, DIGIT_HEIGHT, DIGIT_SPACING, DIGIT_WIDTH};
use crate::engine::{Action, Engine, Operation, Prepared, MAX_CHARS};
use crate::operation_painter::*;
use appcui::immediate::painters::{FrameButtonPainter, OnOffPainter, TextPainter};
use appcui::immediate::{Button, Display, Edit, StateAttr, Toggle};
use appcui::prelude::*;

const MARGIN: u32 = 1;
const COLUMNS: u32 = 5;
const ROWS: u32 = 4;
const BUTTON_WIDTH: u32 = 11;
const BUTTON_HEIGHT: u32 = 3;
const BUTTON_GAP: u32 = 1;
const GRID_WIDTH: u32 = COLUMNS * BUTTON_WIDTH + (COLUMNS - 1) * BUTTON_GAP;
const GRID_HEIGHT: u32 = ROWS * BUTTON_HEIGHT;
const SWITCH_WIDTH: u32 = 16;
const DISPLAY_HEIGHT: u32 = DIGIT_HEIGHT + 2;
const DISPLAY_TOP: u32 = MARGIN + 2;
const GRID_TOP: u32 = DISPLAY_TOP + DISPLAY_HEIGHT + 1;
const TITLE: &str = "Scene calculator";
const OPERATION_WIDTH: u32 = 3;

pub fn scene_size() -> Size {
    Size::new(GRID_WIDTH + 2 * MARGIN, GRID_TOP + GRID_HEIGHT + MARGIN)
}
const _: () = assert!(GRID_WIDTH >= 4 + MAX_CHARS as u32 * (DIGIT_WIDTH + DIGIT_SPACING) - DIGIT_SPACING);

#[derive(SharedData)]
pub struct Data;

#[derive(SceneType, Copy, Clone)]
pub enum Screens {
    Main,
}

pub struct Calculator {
    power: Toggle<OnOffPainter>,
    title: Display<TextPainter>,
    display: Edit<DigitsPainter>,
    operation: Display<TextPainter>,
    keys: Vec<(Button<FrameButtonPainter>, Action)>,
    operations: Vec<(Button<OperationPainter>, Action)>,
    engine: Engine,
}

fn power_attr(on: bool) -> StateAttr {
    if on {
        StateAttr::new(charattr!("black,green"))
            .with_hovered(charattr!("white,green"))
            .with_pressed(charattr!("white,darkgreen"))
    } else {
        StateAttr::new(charattr!("white,red"))
            .with_hovered(charattr!("yellow,red"))
            .with_pressed(charattr!("white,darkred"))
    }
}

fn operation_symbol(operation: Operation) -> &'static str {
    match operation {
        Operation::Add => " + ",
        Operation::Subtract => " − ",
        Operation::Multiply => " × ",
        Operation::Divide => " ÷ ",
    }
}

fn button_rect(column: u32, row: u32) -> Rect {
    Rect::with_point_and_size(
        Point::new(
            (MARGIN + column * (BUTTON_WIDTH + BUTTON_GAP)) as i32,
            (GRID_TOP + row * BUTTON_HEIGHT) as i32,
        ),
        Size::new(BUTTON_WIDTH, BUTTON_HEIGHT),
    )
}

impl Calculator {
    pub fn new() -> Self {
        let inactive = charattr!("gray,black");
        let key_text = StateAttr::new(charattr!("white,black"))
            .with_hovered(charattr!("yellow,black"))
            .with_pressed(charattr!("black,aqua"))
            .with_inactive(inactive);
        let key_frame = StateAttr::new(charattr!("aqua,black"))
            .with_hovered(charattr!("yellow,black"))
            .with_pressed(charattr!("black,aqua"))
            .with_inactive(inactive);
        let function_text = StateAttr::new(charattr!("pink,black"))
            .with_hovered(charattr!("white,black"))
            .with_pressed(charattr!("black,pink"))
            .with_inactive(inactive);
        let function_frame = StateAttr::new(charattr!("magenta,black"))
            .with_hovered(charattr!("pink,black"))
            .with_pressed(charattr!("black,pink"))
            .with_inactive(inactive);
        let operation = StateAttr::new(charattr!("white,olive"))
            .with_hovered(charattr!("black,yellow"))
            .with_pressed(charattr!("white,red"))
            .with_inactive(charattr!("gray,black"));
        let equal = StateAttr::new(charattr!("white,darkgreen"))
            .with_hovered(charattr!("black,green"))
            .with_pressed(charattr!("white,green"))
            .with_inactive(charattr!("gray,black"));

        let mut keys = Vec::new();
        let mut key = |column, row, text: &str, action, functional: bool| {
            let (t, f) = if functional {
                (function_text, function_frame)
            } else {
                (key_text, key_frame)
            };
            keys.push((
                Button::new(button_rect(column, row), FrameButtonPainter::new(text, t, f, LineType::SingleRound)),
                action,
            ));
        };
        for (row, digits) in ["789", "456", "123"].iter().enumerate() {
            for (column, d) in digits.chars().enumerate() {
                key(column as u32, row as u32, &d.to_string(), Action::Digit(d), false);
            }
        }
        key(0, 3, "0", Action::Digit('0'), false);
        key(1, 3, ".", Action::Digit('.'), false);
        key(2, 3, "±", Action::ChangeSign, true);
        key(4, 0, "C", Action::Clear, true);
        key(4, 1, "←", Action::Backspace, true);

        let operation_button = |column, row, glyph, attr, action| (Button::new(button_rect(column, row), OperationPainter::new(glyph, attr)), action);
        let operations = vec![
            operation_button(3, 0, DIVIDE, operation, Action::Operation(Operation::Divide)),
            operation_button(3, 1, MULTIPLY, operation, Action::Operation(Operation::Multiply)),
            operation_button(3, 2, SUBTRACT, operation, Action::Operation(Operation::Subtract)),
            operation_button(3, 3, ADD, operation, Action::Operation(Operation::Add)),
            operation_button(4, 2, PERCENT, operation, Action::Percent),
            operation_button(4, 3, EQUAL, equal, Action::Equal),
        ];

        let display_attr = StateAttr::new(charattr!("green,black")).with_inactive(inactive);
        let display_frame = StateAttr::new(charattr!("darkgreen,black")).with_inactive(inactive);
        let mut display = Edit::new(
            Rect::with_point_and_size(Point::new(MARGIN as i32, DISPLAY_TOP as i32), Size::new(GRID_WIDTH, DISPLAY_HEIGHT)),
            DigitsPainter::new(display_attr, display_frame),
            "0",
        )
        .with_filter(|c| c.is_ascii_digit() || c == '.')
        .with_max_len(MAX_CHARS);
        display.set_focused(true);

        let switch_text = StateAttr::new(charattr!("white,black"))
            .with_hovered(charattr!("yellow,black"))
            .with_pressed(charattr!("yellow,black"));
        let switch_unselected = StateAttr::new(charattr!("silver,gray"))
            .with_hovered(charattr!("white,gray"))
            .with_pressed(charattr!("white,gray"));
        let power = Toggle::new(
            Rect::with_point_and_size(Point::new(MARGIN as i32, MARGIN as i32), Size::new(SWITCH_WIDTH, 1)),
            OnOffPainter::new("Power", switch_text, power_attr(true), switch_unselected),
            true,
        );
        let title_width = TITLE.chars().count() as u32;
        let title = Display::new(
            Rect::with_point_and_size(
                Point::new((MARGIN + GRID_WIDTH - title_width) as i32, MARGIN as i32),
                Size::new(title_width, 1),
            ),
            TextPainter::new(TITLE, charattr!("gray,black")),
        );

        let mut operation = Display::new(
            Rect::with_point_and_size(Point::new((MARGIN + 2) as i32, DISPLAY_TOP as i32), Size::new(OPERATION_WIDTH, 1)),
            TextPainter::new("", charattr!("yellow,black")),
        );
        operation.set_visible(false);

        Self {
            power,
            title,
            display,
            operation,
            keys,
            operations,
            engine: Engine::new(),
        }
    }

    fn set_power(&mut self, on: bool) {
        self.power.set_selected_attr(power_attr(on));
        self.operation
            .set_attr(if on { charattr!("yellow,black") } else { charattr!("gray,black") });
        self.display.set_enabled(on);
        for (b, _) in self.keys.iter_mut() {
            b.set_enabled(on);
        }
        for (b, _) in self.operations.iter_mut() {
            b.set_enabled(on);
        }
    }

    fn act(&mut self, action: Action) {
        if !self.power.is_checked() {
            return;
        }
        if let Action::Digit(d) = action {
            match self.engine.prepare_digit(d, self.display.text()) {
                Prepared::Type => {
                    self.display.process((Key::from(d), d));
                }
                Prepared::Replace(text) => self.display.set_text(&text),
                Prepared::Ignore => {}
            }
        } else if let Some(text) = self.engine.apply(action, self.display.text()) {
            self.display.set_text(&text);
        }
        self.show_operation();
    }

    fn show_operation(&mut self) {
        match self.engine.pending() {
            Some(op) => {
                self.operation.set_text(operation_symbol(op));
                self.operation.set_visible(true);
            }
            None => self.operation.set_visible(false),
        }
    }
}

impl Scene<Data, Screens> for Calculator {
    fn on_paint(&self, _: &Context<Data, Screens>, surface: &mut Surface) {
        surface.clear(char!("' ',white,black"));
        self.power.paint(surface);
        self.title.paint(surface);
        self.display.paint(surface);
        self.operation.paint(surface);
        for (b, _) in &self.keys {
            b.paint(surface);
        }
        for (b, _) in &self.operations {
            b.paint(surface);
        }
    }

    fn on_mouse_event(&mut self, _: &mut Context<Data, Screens>, ev: &MouseEvent) {
        let r = self.power.process(*ev);
        if r.changed() {
            self.set_power(r.checked());
        }
        let mut action = None;
        for (b, a) in self.keys.iter_mut() {
            if b.process(*ev).clicked() {
                action = Some(*a);
            }
        }
        for (b, a) in self.operations.iter_mut() {
            if b.process(*ev).clicked() {
                action = Some(*a);
            }
        }
        if let Some(action) = action {
            self.act(action);
        }
    }

    fn on_key_pressed(&mut self, ctx: &mut Context<Data, Screens>, key: Key, ch: char) {
        let action = match key.value() {
            key!("Escape") => Some(Action::Clear),
            key!("Back") => Some(Action::Backspace),
            key!("Enter") => Some(Action::Equal),
            key!("Q") => {
                ctx.close();
                return;
            }
            _ => match ch {
                '0'..='9' | '.' => Some(Action::Digit(ch)),
                '+' => Some(Action::Operation(Operation::Add)),
                '-' => Some(Action::Operation(Operation::Subtract)),
                '*' => Some(Action::Operation(Operation::Multiply)),
                '/' => Some(Action::Operation(Operation::Divide)),
                '%' => Some(Action::Percent),
                '=' => Some(Action::Equal),
                _ => None,
            },
        };
        if let Some(action) = action {
            self.act(action);
        }
    }
}
