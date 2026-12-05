use chrono::{DateTime, Utc};

/// Position of a row in a keyset ordered by `(time, id)` descending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor<I> {
    pub time: DateTime<Utc>,
    pub id: I,
}

/// Which slice of a `(time, id) DESC` keyset to fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageCursor<I> {
    /// The newest rows.
    First,
    /// Rows strictly older than the cursor.
    After(Cursor<I>),
    /// Rows strictly newer than the cursor, closest to it first.
    Before(Cursor<I>),
}

impl<I: Copy> PageCursor<I> {
    pub fn is_backward(&self) -> bool {
        matches!(self, Self::Before(_))
    }

    /// The bind values `(time, id, backward)` used by keyset queries.
    pub fn binds(&self) -> (Option<DateTime<Utc>>, Option<I>, bool) {
        match self {
            Self::First => (None, None, false),
            Self::After(c) => (Some(c.time), Some(c.id), false),
            Self::Before(c) => (Some(c.time), Some(c.id), true),
        }
    }
}
