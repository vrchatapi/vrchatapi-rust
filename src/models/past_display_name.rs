use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct PastDisplayName {
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "overrideCooldown")]
    pub override_cooldown: bool,
    #[serde(rename = "reverted")]
    pub reverted: bool,
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl PastDisplayName {
    pub fn new(
        display_name: String,
        override_cooldown: bool,
        reverted: bool,
        updated_at: chrono::DateTime<chrono::FixedOffset>,
    ) -> PastDisplayName {
        PastDisplayName {
            display_name,
            override_cooldown,
            reverted,
            updated_at,
        }
    }
}
