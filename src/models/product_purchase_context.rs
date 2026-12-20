use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProductPurchaseContext {
    #[serde(rename = "groupIcon", skip_serializing_if = "Option::is_none")]
    pub group_icon: Option<String>,
    #[serde(rename = "groupId", skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(rename = "groupName", skip_serializing_if = "Option::is_none")]
    pub group_name: Option<String>,
    #[serde(rename = "locationType", skip_serializing_if = "Option::is_none")]
    pub location_type: Option<String>,
    /// WorldID be \"offline\" on User profiles if you are not friends with that user.
    #[serde(rename = "worldId", skip_serializing_if = "Option::is_none")]
    pub world_id: Option<String>,
    #[serde(rename = "worldName", skip_serializing_if = "Option::is_none")]
    pub world_name: Option<String>,
}

impl ProductPurchaseContext {
    pub fn new() -> ProductPurchaseContext {
        ProductPurchaseContext {
            group_icon: None,
            group_id: None,
            group_name: None,
            location_type: None,
            world_id: None,
            world_name: None,
        }
    }
}
