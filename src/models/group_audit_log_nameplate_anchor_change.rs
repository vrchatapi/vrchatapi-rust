use crate::models;
use serde::{Deserialize, Serialize};

/// A nameplate anchor before and after an update, `null` where the group had no nameplate image.
#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupAuditLogNameplateAnchorChange {
    #[serde(rename = "new", deserialize_with = "Option::deserialize")]
    pub new: Option<models::GroupNameplateAnchor>,
    #[serde(rename = "old", deserialize_with = "Option::deserialize")]
    pub old: Option<models::GroupNameplateAnchor>,
}

impl GroupAuditLogNameplateAnchorChange {
    /// A nameplate anchor before and after an update, `null` where the group had no nameplate image.
    pub fn new(
        new: Option<models::GroupNameplateAnchor>,
        old: Option<models::GroupNameplateAnchor>,
    ) -> GroupAuditLogNameplateAnchorChange {
        GroupAuditLogNameplateAnchorChange { new, old }
    }
}
