use crate::prelude::*;
use std::marker::PhantomData;

#[CustomControl(overwrite = OnPaint + OnResize + OnKeyPressed + OnMouseEvent, internal = true)]
/// A horizontal stacked bar chart for rows of numeric segments of type `T`.
///
/// Each row is a [`BarsStack`](super::BarsStack). Positive segments stack to the right of zero
/// and negative segments stack to the left. Optional behavior is controlled by [`Flags`](super::Flags).
///
/// This is a skeleton: the data model, painting and input handling are not implemented yet.
pub struct HStackedBarChart<T>
where
    T: crate::ui::common::Number + 'static,
{
    _phantom: PhantomData<T>,
}

impl<T> OnPaint for HStackedBarChart<T>
where
    T: crate::ui::common::Number + 'static,
{
    fn on_paint(&self, _surface: &mut Surface, _theme: &Theme) {}
}

impl<T> OnResize for HStackedBarChart<T>
where
    T: crate::ui::common::Number + 'static,
{
    fn on_resize(&mut self, _old_size: Size, _new_size: Size) {}
}

impl<T> OnKeyPressed for HStackedBarChart<T>
where
    T: crate::ui::common::Number + 'static,
{
    fn on_key_pressed(&mut self, _key: Key, _character: char) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

impl<T> OnMouseEvent for HStackedBarChart<T>
where
    T: crate::ui::common::Number + 'static,
{
    fn on_mouse_event(&mut self, _event: &MouseEvent) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
