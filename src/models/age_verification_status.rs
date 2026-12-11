use crate::models;
use serde::{Deserialize, Serialize};

/// Age verification status of the user.  If the user is not age verified, the status is always `hidden` and cannot be changed. If the user is age verified and is 18+, the status can be changed to either `hidden` or `plus18`. The current user profile can be checked reliably for 18+ status using the `isAdult` member.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum AgeVerificationStatus {
    #[serde(rename = "18+")]
    plus18,
    #[serde(rename = "hidden")]
    hidden,
    #[serde(rename = "verified")]
    verified,
}

impl std::fmt::Display for AgeVerificationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::plus18 => write!(f, "18+"),
            Self::hidden => write!(f, "hidden"),
            Self::verified => write!(f, "verified"),
        }
    }
}

impl Default for AgeVerificationStatus {
    fn default() -> AgeVerificationStatus {
        Self::plus18
    }
}
