use crate::models;
use serde::{Deserialize, Serialize};

/// A File ID field's value before and after an update, `null` where the field was unset.
#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupAuditLogNullableFileIdChange {
    #[serde(rename = "new", deserialize_with = "Option::deserialize")]
    pub new: Option<String>,
    #[serde(rename = "old", deserialize_with = "Option::deserialize")]
    pub old: Option<String>,
}

impl GroupAuditLogNullableFileIdChange {
    /// A File ID field's value before and after an update, `null` where the field was unset.
    pub fn new(new: Option<String>, old: Option<String>) -> GroupAuditLogNullableFileIdChange {
        GroupAuditLogNullableFileIdChange { new, old }
    }
}
