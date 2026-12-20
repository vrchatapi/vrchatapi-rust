use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum LicenseAction {
    #[serde(rename = "have")]
    Have,
    #[serde(rename = "interest")]
    Interest,
    #[serde(rename = "wear")]
    Wear,
}

impl std::fmt::Display for LicenseAction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Have => write!(f, "have"),
            Self::Interest => write!(f, "interest"),
            Self::Wear => write!(f, "wear"),
        }
    }
}

impl Default for LicenseAction {
    fn default() -> LicenseAction {
        Self::Have
    }
}
