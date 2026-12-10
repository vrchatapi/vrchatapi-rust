use crate::models;
use serde::{Deserialize, Serialize};

/// Age verification status of the user: * `18+` (`plus18`) - User is age-verified and 18 or older. * `hidden` - Age verification status is hidden. * `verified` - *(Obsolete)* Legacy verified status.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgeVerificationStatus {
    Plus18(String),
    Hidden(String),
    Verified(String),
}

impl Default for AgeVerificationStatus {
    fn default() -> Self {
        Self::Plus18(Default::default())
    }
}
