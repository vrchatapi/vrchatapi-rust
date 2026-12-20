use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct InventoryUserAttributes {
    #[serde(rename = "companionOffset", skip_serializing_if = "Option::is_none")]
    pub companion_offset: Option<String>,
    /// Six hexadecimal digits after a `#`.
    #[serde(rename = "primary", skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
    /// Six hexadecimal digits after a `#`.
    #[serde(rename = "primaryColor", skip_serializing_if = "Option::is_none")]
    pub primary_color: Option<String>,
    /// Six hexadecimal digits after a `#`.
    #[serde(rename = "secondaryColor", skip_serializing_if = "Option::is_none")]
    pub secondary_color: Option<String>,
    /// Six hexadecimal digits after a `#`.
    #[serde(rename = "trailColor", skip_serializing_if = "Option::is_none")]
    pub trail_color: Option<String>,
}

impl InventoryUserAttributes {
    pub fn new() -> InventoryUserAttributes {
        InventoryUserAttributes {
            companion_offset: None,
            primary: None,
            primary_color: None,
            secondary_color: None,
            trail_color: None,
        }
    }
}
