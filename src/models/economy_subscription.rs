use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct EconomySubscription {
    #[serde(rename = "groupIcon")]
    pub group_icon: String,
    #[serde(rename = "groupId")]
    pub group_id: String,
    #[serde(rename = "groupName")]
    pub group_name: String,
    #[serde(rename = "listingCurrentlyAvailable")]
    pub listing_currently_available: bool,
    #[serde(rename = "listingDescription")]
    pub listing_description: String,
    #[serde(rename = "listingDisplayName")]
    pub listing_display_name: String,
    #[serde(rename = "listingId")]
    pub listing_id: String,
    #[serde(rename = "listingImageId")]
    pub listing_image_id: String,
    #[serde(rename = "listingType")]
    pub listing_type: models::ProductListingType,
    #[serde(rename = "sellerDisplayName")]
    pub seller_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "sellerId")]
    pub seller_id: String,
    #[serde(rename = "subscriptionExpiry")]
    pub subscription_expiry: chrono::DateTime<chrono::FixedOffset>,
    #[serde(rename = "subscriptionFirstStarted")]
    pub subscription_first_started: chrono::DateTime<chrono::FixedOffset>,
}

impl EconomySubscription {
    pub fn new(
        group_icon: String,
        group_id: String,
        group_name: String,
        listing_currently_available: bool,
        listing_description: String,
        listing_display_name: String,
        listing_id: String,
        listing_image_id: String,
        listing_type: models::ProductListingType,
        seller_display_name: String,
        seller_id: String,
        subscription_expiry: chrono::DateTime<chrono::FixedOffset>,
        subscription_first_started: chrono::DateTime<chrono::FixedOffset>,
    ) -> EconomySubscription {
        EconomySubscription {
            group_icon,
            group_id,
            group_name,
            listing_currently_available,
            listing_description,
            listing_display_name,
            listing_id,
            listing_image_id,
            listing_type,
            seller_display_name,
            seller_id,
            subscription_expiry,
            subscription_first_started,
        }
    }
}
