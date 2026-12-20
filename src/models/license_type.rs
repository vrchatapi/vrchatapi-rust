use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum LicenseType {
    #[serde(rename = "avatar")]
    Avatar,
    #[serde(rename = "item")]
    Item,
    #[serde(rename = "licenseGroup")]
    LicenseGroup,
    #[serde(rename = "permission")]
    Permission,
    #[serde(rename = "product")]
    Product,
    #[serde(rename = "role")]
    Role,
}

impl std::fmt::Display for LicenseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Avatar => write!(f, "avatar"),
            Self::Item => write!(f, "item"),
            Self::LicenseGroup => write!(f, "licenseGroup"),
            Self::Permission => write!(f, "permission"),
            Self::Product => write!(f, "product"),
            Self::Role => write!(f, "role"),
        }
    }
}

impl Default for LicenseType {
    fn default() -> LicenseType {
        Self::Avatar
    }
}
