use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct FavoritedWorld {
    /// The author's account of how AI was used in the world. Empty when the author gave none.
    #[serde(rename = "aiDisclosure", skip_serializing_if = "Option::is_none")]
    pub ai_disclosure: Option<String>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "authorId", skip_serializing_if = "Option::is_none")]
    pub author_id: Option<String>,
    #[serde(rename = "authorName")]
    pub author_name: String,
    #[serde(rename = "capacity")]
    pub capacity: i32,
    #[serde(rename = "created_at", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(
        rename = "defaultContentSettings",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_content_settings: Option<models::InstanceContentSettings>,
    #[serde(rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(
        rename = "disabledPropAbilities",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_prop_abilities: Option<Vec<String>>,
    #[serde(rename = "favoriteGroup", skip_serializing_if = "Option::is_none")]
    pub favorite_group: Option<String>,
    #[serde(rename = "favoriteId", skip_serializing_if = "Option::is_none")]
    pub favorite_id: Option<String>,
    #[serde(rename = "favorites", skip_serializing_if = "Option::is_none")]
    pub favorites: Option<i32>,
    #[serde(rename = "featured", skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    #[serde(rename = "heat", skip_serializing_if = "Option::is_none")]
    pub heat: Option<i32>,
    /// WorldID be \"offline\" on User profiles if you are not friends with that user.
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "imageUrl")]
    pub image_url: String,
    #[serde(
        rename = "isHypeTrainEligible",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_hype_train_eligible: Option<bool>,
    #[serde(
        rename = "labsPublicationDate",
        skip_serializing_if = "Option::is_none"
    )]
    pub labs_publication_date: Option<String>,
    #[serde(rename = "major_updated_at", skip_serializing_if = "Option::is_none")]
    pub major_updated_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "occupants", skip_serializing_if = "Option::is_none")]
    pub occupants: Option<i32>,
    #[serde(rename = "organization", skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    #[serde(rename = "popularity", skip_serializing_if = "Option::is_none")]
    pub popularity: Option<i32>,
    #[serde(
        rename = "previewYoutubeId",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub preview_youtube_id: Option<Option<String>>,
    #[serde(rename = "publicationDate", skip_serializing_if = "Option::is_none")]
    pub publication_date: Option<String>,
    #[serde(
        rename = "recommendedCapacity",
        skip_serializing_if = "Option::is_none"
    )]
    pub recommended_capacity: Option<i32>,
    #[serde(rename = "releaseStatus")]
    pub release_status: models::ReleaseStatus,
    #[serde(rename = "storeId", skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    #[serde(rename = "supportedPlatforms", skip_serializing_if = "Option::is_none")]
    pub supported_platforms: Option<Vec<String>>,
    #[serde(rename = "tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "thumbnailImageUrl")]
    pub thumbnail_image_url: String,
    #[serde(rename = "udonProducts", skip_serializing_if = "Option::is_none")]
    pub udon_products: Option<Vec<String>>,
    #[serde(rename = "unityPackages", skip_serializing_if = "Option::is_none")]
    pub unity_packages: Option<Vec<models::UnityPackage>>,
    #[serde(rename = "updated_at", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "urlList", skip_serializing_if = "Option::is_none")]
    pub url_list: Option<Vec<String>>,
    #[serde(rename = "version", skip_serializing_if = "Option::is_none")]
    pub version: Option<i32>,
    #[serde(rename = "visits", skip_serializing_if = "Option::is_none")]
    pub visits: Option<i32>,
}

impl FavoritedWorld {
    pub fn new(
        author_name: String,
        capacity: i32,
        id: String,
        image_url: String,
        name: String,
        release_status: models::ReleaseStatus,
        thumbnail_image_url: String,
    ) -> FavoritedWorld {
        FavoritedWorld {
            ai_disclosure: None,
            author_id: None,
            author_name,
            capacity,
            created_at: None,
            default_content_settings: None,
            description: None,
            disabled_prop_abilities: None,
            favorite_group: None,
            favorite_id: None,
            favorites: None,
            featured: None,
            heat: None,
            id,
            image_url,
            is_hype_train_eligible: None,
            labs_publication_date: None,
            major_updated_at: None,
            name,
            occupants: None,
            organization: None,
            popularity: None,
            preview_youtube_id: None,
            publication_date: None,
            recommended_capacity: None,
            release_status,
            store_id: None,
            supported_platforms: None,
            tags: None,
            thumbnail_image_url,
            udon_products: None,
            unity_packages: None,
            updated_at: None,
            url_list: None,
            version: None,
            visits: None,
        }
    }
}
