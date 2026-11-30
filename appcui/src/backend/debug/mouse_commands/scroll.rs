use std::collections::VecDeque;

use crate::{
    graphics::Point,
    input::{MouseButton, MouseWheelDirection},
    system::{MouseMoveEvent, MouseWheelEvent, SystemEvent},
};

use super::super::command_parser::{CommandParser, ParserError};

pub(crate) struct MouseScrollCommand {
    x: i32,
    y: i32,
    direction: MouseWheelDirection,
    times: u32,
}

impl MouseScrollCommand {
    pub(crate) fn new(parser: &CommandParser) -> Result<Self, ParserError> {
        if parser.get_params_count() != 4 {
            return Err(ParserError::new("Mouse.Scroll command requires 4 parameters"));
        }
        let x = parser.get_i32(0);
        let y = parser.get_i32(1);
        let d = parser.get_scroll_direction(2);
        let t = parser.get_i32(3);
        if x.is_none() {
            return Err(ParserError::new("First parameter for Mouse.Scroll command should be an integer (x value)"));
        }
        if y.is_none() {
            return Err(ParserError::new("Second parameter for Mouse.Scroll command should be an integer (y value)"));
        }
        if d.is_none() {
            return Err(ParserError::new(
                "Third parameter for Mouse.Scroll command should be a direction (one of left,right,up,down)",
            ));
        }
        if t.is_none() {
            return Err(ParserError::new(
                "Fourth parameter for Mouse.Scroll should be a positive number (bigger than 0) - number of times",
            ));
        }
        if t.unwrap() < 1 {
            return Err(ParserError::new(
                "Fourth parameter for Mouse.Scroll should be a positive number (bigger than 0) - number of times",
            ));
        }
        Ok(Self {
            x: x.unwrap(),
            y: y.unwrap(),
            direction: d.unwrap(),
            times: t.unwrap() as u32,
        })
    }
    pub(crate) fn generate_event(&self, mouse_pos: Point, sys_events: &mut VecDeque<SystemEvent>) {
        if (mouse_pos.x != self.x) || (mouse_pos.y != self.y) {
            sys_events.push_back(SystemEvent::MouseMove(MouseMoveEvent {
                x: self.x,
                y: self.y,
                button: MouseButton::None,
            }));
        }
        for _ in 0..self.times {
            sys_events.push_back(SystemEvent::MouseWheel(MouseWheelEvent {
                x: self.x,
                y: self.y,
                direction: self.direction,
            }));
        }
    }
}
