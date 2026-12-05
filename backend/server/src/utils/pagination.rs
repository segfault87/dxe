use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};
use dxe_data::pagination::{Cursor, PageCursor};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::models::Error;

const MAX_LIMIT: i64 = 100;

#[derive(Serialize, Deserialize)]
struct RawCursor<I> {
    t: DateTime<Utc>,
    id: I,
}

fn encode<I: Serialize + Copy>(cursor: &Cursor<I>) -> String {
    let raw = RawCursor {
        t: cursor.time,
        id: cursor.id,
    };
    // Serializing a timestamp and an id cannot fail.
    let json = serde_json::to_vec(&raw).expect("cursor serialization");
    BASE64_URL_SAFE_NO_PAD.encode(json)
}

fn decode<I: DeserializeOwned>(value: &str) -> Result<Cursor<I>, Error> {
    let json = BASE64_URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| Error::MissingField("cursor"))?;
    let raw: RawCursor<I> =
        serde_json::from_slice(&json).map_err(|_| Error::MissingField("cursor"))?;

    Ok(Cursor {
        time: raw.t,
        id: raw.id,
    })
}

/// A page request parsed from `after` / `before` / `limit` query parameters.
pub struct PageRequest<I> {
    pub cursor: PageCursor<I>,
    pub limit: i64,
}

impl<I: DeserializeOwned + Copy> PageRequest<I> {
    pub fn parse(
        after: Option<&str>,
        before: Option<&str>,
        limit: Option<i64>,
        default_limit: i64,
    ) -> Result<Self, Error> {
        let cursor = match (after, before) {
            (Some(_), Some(_)) => return Err(Error::MissingField("cursor")),
            (Some(after), None) => PageCursor::After(decode(after)?),
            (None, Some(before)) => PageCursor::Before(decode(before)?),
            (None, None) => PageCursor::First,
        };

        Ok(Self {
            cursor,
            limit: limit.unwrap_or(default_limit).clamp(1, MAX_LIMIT),
        })
    }

    /// The number of rows to fetch: one extra to learn whether more exist.
    pub fn fetch_limit(&self) -> i64 {
        self.limit + 1
    }
}

/// One page of results, newest first, with cursors to its neighbours.
pub struct Page<T> {
    pub items: Vec<T>,
    pub prev_cursor: Option<String>,
    pub next_cursor: Option<String>,
}

impl<I: Serialize + Copy> PageRequest<I> {
    /// Builds a page from rows fetched with `fetch_limit()`, ordered newest first.
    pub fn finish<T>(&self, mut items: Vec<T>, key: impl Fn(&T) -> Cursor<I>) -> Page<T> {
        let has_more = items.len() as i64 > self.limit;

        let (prev, next) = match &self.cursor {
            PageCursor::First | PageCursor::After(_) => {
                if has_more {
                    items.truncate(self.limit as usize);
                }
                let prev = match &self.cursor {
                    PageCursor::After(c) => Some(items.first().map(&key).unwrap_or(*c)),
                    _ => None,
                };
                let next = if has_more {
                    items.last().map(&key)
                } else {
                    None
                };
                (prev, next)
            }
            PageCursor::Before(c) => {
                if has_more {
                    // The extra row is the one furthest from the cursor: the newest.
                    items.remove(0);
                }
                let prev = if has_more {
                    items.first().map(&key)
                } else {
                    None
                };
                let next = Some(items.last().map(&key).unwrap_or(*c));
                (prev, next)
            }
        };

        Page {
            items,
            prev_cursor: prev.as_ref().map(encode),
            next_cursor: next.as_ref().map(encode),
        }
    }
}

