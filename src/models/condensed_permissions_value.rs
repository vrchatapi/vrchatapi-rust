use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CondensedPermissionsValue {
    AnyOf0(bool),
    AnyOf1(i32),
    PermissionData(models::PermissionData),
}

impl Default for CondensedPermissionsValue {
    fn default() -> Self {
        Self::AnyOf0(Default::default())
    }
}

impl From<models::PermissionData> for CondensedPermissionsValue {
    fn from(value: models::PermissionData) -> Self {
        Self::PermissionData(value)
    }
}

impl TryFrom<CondensedPermissionsValue> for models::PermissionData {
    type Error = CondensedPermissionsValue;

    fn try_from(value: CondensedPermissionsValue) -> Result<Self, Self::Error> {
        match value {
            CondensedPermissionsValue::PermissionData(inner) => Ok(inner),
            other => Err(other),
        }
    }
}
