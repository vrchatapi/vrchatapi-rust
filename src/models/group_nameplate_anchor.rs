use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum GroupNameplateAnchor {
    #[serde(rename = "anchored")]
    Anchored,
    #[serde(rename = "centered")]
    Centered,
}

impl std::fmt::Display for GroupNameplateAnchor {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Anchored => write!(f, "anchored"),
            Self::Centered => write!(f, "centered"),
        }
    }
}

impl Default for GroupNameplateAnchor {
    fn default() -> GroupNameplateAnchor {
        Self::Anchored
    }
}
