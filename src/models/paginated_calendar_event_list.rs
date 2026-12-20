use crate::models;
use serde::{Deserialize, Serialize};

/// An offset-based list of CalendarEvents
#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaginatedCalendarEventList {
    /// Whether there are more results after this page.
    #[serde(rename = "hasNext", skip_serializing_if = "Option::is_none")]
    pub has_next: Option<bool>,
    /// The cursor for the next page.
    #[serde(rename = "nextCursor", skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(rename = "results", skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<models::CalendarEvent>>,
    /// The total number of results that the query would return if there were no pagination.
    #[serde(rename = "totalCount", skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i32>,
}

impl PaginatedCalendarEventList {
    /// An offset-based list of CalendarEvents
    pub fn new() -> PaginatedCalendarEventList {
        PaginatedCalendarEventList {
            has_next: None,
            next_cursor: None,
            results: None,
            total_count: None,
        }
    }
}
