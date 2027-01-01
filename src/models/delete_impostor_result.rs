use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeleteImpostorResult {
    #[serde(rename = "removed")]
    pub removed: i32,
}

impl DeleteImpostorResult {
    pub fn new(removed: i32) -> DeleteImpostorResult {
        DeleteImpostorResult { removed }
    }
}
