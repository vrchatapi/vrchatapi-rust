use crate::models;
use serde::{Deserialize, Serialize};

/// An integer field's value before and after an update, `null` where the field was unset.
#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupAuditLogNullableIntegerChange {
    #[serde(rename = "new", deserialize_with = "Option::deserialize")]
    pub new: Option<i32>,
    #[serde(rename = "old", deserialize_with = "Option::deserialize")]
    pub old: Option<i32>,
}

impl GroupAuditLogNullableIntegerChange {
    /// An integer field's value before and after an update, `null` where the field was unset.
    pub fn new(new: Option<i32>, old: Option<i32>) -> GroupAuditLogNullableIntegerChange {
        GroupAuditLogNullableIntegerChange { new, old }
    }
}
