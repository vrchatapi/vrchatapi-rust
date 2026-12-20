use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeldLicense {
    #[serde(flatten)]
    pub license: models::License,
    #[serde(rename = "created")]
    pub created: chrono::DateTime<chrono::FixedOffset>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "isActive")]
    pub is_active: bool,
    #[serde(rename = "isCurrent")]
    pub is_current: bool,
    #[serde(rename = "licenseHolderDisplayName")]
    pub license_holder_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "licenseHolderId")]
    pub license_holder_id: String,
    #[serde(rename = "licenseHolderType")]
    pub license_holder_type: String,
    #[serde(rename = "notes")]
    pub notes: Vec<serde_json::Value>,
    #[serde(rename = "ownerDisplayName")]
    pub owner_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "ownerId")]
    pub owner_id: String,
    #[serde(rename = "productId")]
    pub product_id: String,
    #[serde(rename = "productType")]
    pub product_type: models::ProductType,
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "untilDate")]
    pub until_date: chrono::DateTime<chrono::FixedOffset>,
}

impl HeldLicense {
    pub fn new(
        license: models::License,
        created: chrono::DateTime<chrono::FixedOffset>,
        id: String,
        is_active: bool,
        is_current: bool,
        license_holder_display_name: String,
        license_holder_id: String,
        license_holder_type: String,
        notes: Vec<serde_json::Value>,
        owner_display_name: String,
        owner_id: String,
        product_id: String,
        product_type: models::ProductType,
        tags: Vec<String>,
        until_date: chrono::DateTime<chrono::FixedOffset>,
    ) -> HeldLicense {
        HeldLicense {
            license,
            created,
            id,
            is_active,
            is_current,
            license_holder_display_name,
            license_holder_id,
            license_holder_type,
            notes,
            owner_display_name,
            owner_id,
            product_id,
            product_type,
            tags,
            until_date,
        }
    }
}
