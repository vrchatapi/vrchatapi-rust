use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AssignedPermissions {
    ArrayVecPermission(Vec<models::Permission>),
    CondensedPermissions(std::collections::HashMap<String, models::CondensedPermissionsValue>),
}

impl Default for AssignedPermissions {
    fn default() -> Self {
        Self::ArrayVecPermission(Default::default())
    }
}
