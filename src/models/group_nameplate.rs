use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupNameplate {
    #[serde(rename = "nameplateAnchor")]
    pub nameplate_anchor: models::GroupNameplateAnchor,
    #[serde(rename = "nameplateId", deserialize_with = "Option::deserialize")]
    pub nameplate_id: Option<String>,
    #[serde(rename = "nameplateUrl", deserialize_with = "Option::deserialize")]
    pub nameplate_url: Option<String>,
}

impl GroupNameplate {
    pub fn new(
        nameplate_anchor: models::GroupNameplateAnchor,
        nameplate_id: Option<String>,
        nameplate_url: Option<String>,
    ) -> GroupNameplate {
        GroupNameplate {
            nameplate_anchor,
            nameplate_id,
            nameplate_url,
        }
    }
}
