pub const MAX_CHARS: usize = 9;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Action {
    Digit(char),
    Operation(Operation),
    Equal,
    Percent,
    ChangeSign,
    Backspace,
    Clear,
}

pub struct Engine {
    stored: f64,
    pending: Option<Operation>,
    start_new: bool,
    error: bool,
}
impl Engine {
    pub fn new() -> Self {
        Self {
            stored: 0.0,
            pending: None,
            start_new: false,
            error: false,
        }
    }

    pub fn apply(&mut self, action: Action, text: &str) -> Option<String> {
        if self.error && action != Action::Clear && !matches!(action, Action::Digit(_)) {
            return None;
        }
        match action {
            Action::Digit(_) => None,
            Action::Clear => {
                *self = Engine::new();
                Some("0".to_string())
            }
            Action::Backspace => {
                if self.start_new {
                    return None;
                }
                let mut t = text.to_string();
                t.pop();
                if t.is_empty() || t == "-" {
                    t = "0".to_string();
                }
                Some(t)
            }
            Action::ChangeSign => {
                let value = -parse(text);
                if self.start_new {
                    self.stored = value;
                }
                self.show(value)
            }
            Action::Percent => {
                let value = parse(text) / 100.0;
                self.start_new = true;
                self.show(value)
            }
            Action::Operation(op) => {
                let current = parse(text);
                let mut shown = None;
                if !self.start_new {
                    match self.pending {
                        Some(pending) => {
                            self.stored = compute(self.stored, pending, current);
                            shown = self.show(self.stored);
                        }
                        None => self.stored = current,
                    }
                }
                if !self.error {
                    self.pending = Some(op);
                    self.start_new = true;
                }
                shown
            }
            Action::Equal => {
                let pending = self.pending.take()?;
                self.stored = compute(self.stored, pending, parse(text));
                self.start_new = true;
                self.show(self.stored)
            }
        }
    }

    pub fn prepare_digit(&mut self, digit: char, text: &str) -> Prepared {
        if self.error {
            *self = Engine::new();
            return Prepared::Replace(start_with(digit));
        }
        if self.start_new {
            self.start_new = false;
            return Prepared::Replace(start_with(digit));
        }
        if digit == '.' && text.contains('.') {
            return Prepared::Ignore;
        }
        if text == "0" && digit != '.' {
            return Prepared::Replace(digit.to_string());
        }
        Prepared::Type
    }

    pub fn pending(&self) -> Option<Operation> {
        self.pending
    }

    fn show(&mut self, value: f64) -> Option<String> {
        match format_number(value) {
            Some(text) => Some(text),
            None => {
                self.error = true;
                self.pending = None;
                Some("E".to_string())
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum Prepared {
    Type,
    Replace(String),
    Ignore,
}

fn start_with(digit: char) -> String {
    if digit == '.' {
        "0.".to_string()
    } else {
        digit.to_string()
    }
}

fn parse(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

fn compute(a: f64, op: Operation, b: f64) -> f64 {
    match op {
        Operation::Add => a + b,
        Operation::Subtract => a - b,
        Operation::Multiply => a * b,
        Operation::Divide => {
            if b == 0.0 {
                f64::NAN
            } else {
                a / b
            }
        }
    }
}

pub fn format_number(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let sign = usize::from(value < 0.0);
    let integer_digits = format!("{:.0}", value.abs().trunc()).len();
    if integer_digits + sign > MAX_CHARS {
        return None;
    }
    let decimals = MAX_CHARS.saturating_sub(integer_digits + sign + 1);
    let mut text = format!("{:.*}", decimals, value);
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if text.chars().count() > MAX_CHARS {
        text = format!("{:.0}", value);
        if text.chars().count() > MAX_CHARS {
            return None;
        }
    }
    if text == "-0" {
        text = "0".to_string();
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &str) -> String {
        let mut engine = Engine::new();
        let mut text = "0".to_string();
        for k in keys.chars() {
            let action = match k {
                '0'..='9' | '.' => Action::Digit(k),
                '+' => Action::Operation(Operation::Add),
                '-' => Action::Operation(Operation::Subtract),
                '*' => Action::Operation(Operation::Multiply),
                '/' => Action::Operation(Operation::Divide),
                '=' => Action::Equal,
                '%' => Action::Percent,
                '~' => Action::ChangeSign,
                '<' => Action::Backspace,
                'C' => Action::Clear,
                _ => panic!("unknown key {k}"),
            };
            if let Action::Digit(d) = action {
                match engine.prepare_digit(d, &text) {
                    Prepared::Type => {
                        if text.chars().count() < MAX_CHARS {
                            text.push(d)
                        }
                    }
                    Prepared::Replace(t) => text = t,
                    Prepared::Ignore => {}
                }
            } else if let Some(t) = engine.apply(action, &text) {
                text = t;
            }
        }
        text
    }

    #[test]
    fn arithmetic() {
        assert_eq!(run("12+7="), "19");
        assert_eq!(run("12-20="), "-8");
        assert_eq!(run("6*7="), "42");
        assert_eq!(run("1/4="), "0.25");
        assert_eq!(run("1/3="), "0.3333333");
        assert_eq!(run("2+3*4="), "20", "operations apply left to right, like a pocket calculator");
        assert_eq!(run("2+3+"), "5", "an operation shows the running result");
        assert_eq!(run("2+*3="), "6", "a second operation replaces the first");
    }

    #[test]
    fn typing() {
        assert_eq!(run("007"), "7", "leading zeros are dropped");
        assert_eq!(run(".5"), "0.5");
        assert_eq!(run("1.2.3"), "1.23", "a second '.' is ignored");
        assert_eq!(run("1234567890123"), "123456789", "at most 9 characters");
        assert_eq!(run("123<<"), "1");
        assert_eq!(run("1<<"), "0");
        assert_eq!(run("5+3=2"), "2", "a digit after a result starts a new number");
    }

    #[test]
    fn sign_percent_and_clear() {
        assert_eq!(run("5~"), "-5");
        assert_eq!(run("5~~"), "5");
        assert_eq!(run("50%"), "0.5");
        assert_eq!(run("200+10%="), "200.1");
        assert_eq!(run("12+3C"), "0");
        assert_eq!(run("12+3C4="), "4", "clear also drops the pending operation");
    }

    #[test]
    fn errors() {
        assert_eq!(run("5/0="), "E");
        assert_eq!(run("5/0=+"), "E", "operations are ignored after an error");
        assert_eq!(run("5/0=+3="), "3", "a digit after an error starts a new calculation");
        assert_eq!(run("5/0=7"), "7", "a digit starts again");
        assert_eq!(run("5/0=C"), "0");
        assert_eq!(run("99999999*99="), "E", "too large for 9 characters");
    }

    #[test]
    fn formatting() {
        assert_eq!(format_number(0.0).as_deref(), Some("0"));
        assert_eq!(format_number(-0.0).as_deref(), Some("0"));
        assert_eq!(format_number(123456789.0).as_deref(), Some("123456789"));
        assert_eq!(format_number(-12345678.0).as_deref(), Some("-12345678"));
        assert_eq!(format_number(-123456789.0), None);
        assert_eq!(format_number(2.0 / 3.0).as_deref(), Some("0.6666667"));
        assert_eq!(format_number(99999999.99).as_deref(), Some("100000000"));
    }
}
