use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum JamState {
    #[serde(rename = "announced")]
    Announced,
    #[serde(rename = "closed")]
    Closed,
    #[serde(rename = "submissions_closed")]
    SubmissionsClosed,
    #[serde(rename = "submissions_open")]
    SubmissionsOpen,
    #[serde(rename = "winners_selected")]
    WinnersSelected,
}

impl std::fmt::Display for JamState {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Announced => write!(f, "announced"),
            Self::Closed => write!(f, "closed"),
            Self::SubmissionsClosed => write!(f, "submissions_closed"),
            Self::SubmissionsOpen => write!(f, "submissions_open"),
            Self::WinnersSelected => write!(f, "winners_selected"),
        }
    }
}

impl Default for JamState {
    fn default() -> JamState {
        Self::Announced
    }
}
