/// How the entries of a [`struct@super::ChartLegend`] are placed.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Arrangement {
    /// All the entries on one row.
    Row,
    /// One entry on each row.
    Column,
    /// Rows with this number of columns, filled from left to right and then from top to bottom.
    ///
    /// The entries from the same column are aligned. `Grid(0)` is the same as `Grid(1)`.
    Grid(u16),
}

impl Arrangement {
    pub(super) fn columns(&self, entries_count: usize) -> usize {
        match self {
            Arrangement::Row => entries_count.max(1),
            Arrangement::Column => 1,
            Arrangement::Grid(columns) => (*columns).max(1) as usize,
        }
    }
}
