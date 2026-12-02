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
