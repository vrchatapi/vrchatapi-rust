use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    /// The author's account of how AI was used in the world. Empty when the author gave none.
    #[serde(rename = "aiDisclosure")]
    pub ai_disclosure: String,
    #[serde(rename = "authorIconUrl", skip_serializing_if = "Option::is_none")]
    pub author_icon_url: Option<String>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "authorId")]
    pub author_id: String,
    #[serde(rename = "authorName")]
    pub author_name: String,
    #[serde(rename = "capacity")]
    pub capacity: i32,
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(
        rename = "defaultContentSettings",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_content_settings: Option<models::InstanceContentSettings>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(
        rename = "disabledPropAbilities",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_prop_abilities: Option<Vec<String>>,
    #[serde(rename = "favorites", skip_serializing_if = "Option::is_none")]
    pub favorites: Option<i32>,
    #[serde(rename = "featured")]
    pub featured: bool,
    #[serde(rename = "heat")]
    pub heat: i32,
    /// WorldID be \"offline\" on User profiles if you are not friends with that user.
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "imageUrl")]
    pub image_url: String,
    /// The display name of each instance, keyed by instance ID.
    #[serde(rename = "instanceNames", skip_serializing_if = "Option::is_none")]
    pub instance_names: Option<std::collections::HashMap<String, String>>,
    /// Will always be an empty list when unauthenticated.
    #[serde(rename = "instances", skip_serializing_if = "Option::is_none")]
    pub instances: Option<Vec<Vec<serde_json::Value>>>,
    #[serde(
        rename = "isHypeTrainEligible",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_hype_train_eligible: Option<bool>,
    #[serde(rename = "labsPublicationDate")]
    pub labs_publication_date: String,
    #[serde(rename = "major_updated_at")]
    pub major_updated_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "namespace", skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Will always be `0` when unauthenticated.
    #[serde(rename = "occupants", skip_serializing_if = "Option::is_none")]
    pub occupants: Option<i32>,
    #[serde(rename = "organization")]
    pub organization: String,
    #[serde(rename = "pendingUpload", skip_serializing_if = "Option::is_none")]
    pub pending_upload: Option<bool>,
    #[serde(rename = "popularity")]
    pub popularity: i32,
    #[serde(
        rename = "previewYoutubeId",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub preview_youtube_id: Option<Option<String>>,
    /// Will always be `0` when unauthenticated.
    #[serde(rename = "privateOccupants", skip_serializing_if = "Option::is_none")]
    pub private_occupants: Option<i32>,
    /// Will always be `0` when unauthenticated.
    #[serde(rename = "publicOccupants", skip_serializing_if = "Option::is_none")]
    pub public_occupants: Option<i32>,
    #[serde(rename = "publicationDate")]
    pub publication_date: String,
    #[serde(rename = "recommendedCapacity")]
    pub recommended_capacity: i32,
    #[serde(rename = "releaseStatus")]
    pub release_status: models::ReleaseStatus,
    #[serde(rename = "slimInstances", skip_serializing_if = "Option::is_none")]
    pub slim_instances: Option<Vec<models::WorldSlimInstance>>,
    #[serde(rename = "storeId", skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    #[serde(rename = "supportedPlatforms")]
    pub supported_platforms: Vec<String>,
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "thumbnailImageUrl")]
    pub thumbnail_image_url: String,
    #[serde(rename = "udonProducts", skip_serializing_if = "Option::is_none")]
    pub udon_products: Option<Vec<String>>,
    /// Empty if unauthenticated.
    #[serde(rename = "unityPackages", skip_serializing_if = "Option::is_none")]
    pub unity_packages: Option<Vec<models::UnityPackage>>,
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(rename = "urlList", skip_serializing_if = "Option::is_none")]
    pub url_list: Option<Vec<String>>,
    #[serde(rename = "version")]
    pub version: i32,
    #[serde(rename = "visits")]
    pub visits: i32,
}

impl World {
    pub fn new(
        ai_disclosure: String,
        author_id: String,
        author_name: String,
        capacity: i32,
        created_at: chrono::DateTime<chrono::FixedOffset>,
        description: String,
        featured: bool,
        heat: i32,
        id: String,
        image_url: String,
        labs_publication_date: String,
        major_updated_at: chrono::DateTime<chrono::FixedOffset>,
        name: String,
        organization: String,
        popularity: i32,
        publication_date: String,
        recommended_capacity: i32,
        release_status: models::ReleaseStatus,
        supported_platforms: Vec<String>,
        tags: Vec<String>,
        thumbnail_image_url: String,
        updated_at: chrono::DateTime<chrono::FixedOffset>,
        version: i32,
        visits: i32,
    ) -> World {
        World {
            ai_disclosure,
            author_icon_url: None,
            author_id,
            author_name,
            capacity,
            created_at,
            default_content_settings: None,
            description,
            disabled_prop_abilities: None,
            favorites: None,
            featured,
            heat,
            id,
            image_url,
            instance_names: None,
            instances: None,
            is_hype_train_eligible: None,
            labs_publication_date,
            major_updated_at,
            name,
            namespace: None,
            occupants: None,
            organization,
            pending_upload: None,
            popularity,
            preview_youtube_id: None,
            private_occupants: None,
            public_occupants: None,
            publication_date,
            recommended_capacity,
            release_status,
            slim_instances: None,
            store_id: None,
            supported_platforms,
            tags,
            thumbnail_image_url,
            udon_products: None,
            unity_packages: None,
            updated_at,
            url_list: None,
            version,
            visits,
        }
    }
}
