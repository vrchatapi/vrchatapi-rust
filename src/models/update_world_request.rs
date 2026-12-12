use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateWorldRequest {
    #[serde(rename = "aiDisclosure", skip_serializing_if = "Option::is_none")]
    pub ai_disclosure: Option<String>,
    #[serde(rename = "assetUrl", skip_serializing_if = "Option::is_none")]
    pub asset_url: Option<String>,
    #[serde(rename = "assetVersion", skip_serializing_if = "Option::is_none")]
    pub asset_version: Option<String>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "authorId", skip_serializing_if = "Option::is_none")]
    pub author_id: Option<String>,
    #[serde(rename = "authorName", skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    #[serde(rename = "capacity", skip_serializing_if = "Option::is_none")]
    pub capacity: Option<i32>,
    #[serde(rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(
        rename = "disabledPropAbilities",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_prop_abilities: Option<Vec<String>>,
    #[serde(rename = "imageUrl", skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<models::UpdateWorldRequestMetadata>,
    #[serde(rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// This is normally `android`, `ios`, `standalonewindows`, `web`, or the empty value ``, but also supposedly can be any random Unity version such as `2019.2.4-801-Release` or `2019.2.2-772-Release` or even `unknownplatform`.
    #[serde(rename = "platform", skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(
        rename = "previewYoutubeId",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub preview_youtube_id: Option<Option<String>>,
    #[serde(
        rename = "recommendedCapacity",
        skip_serializing_if = "Option::is_none"
    )]
    pub recommended_capacity: Option<i32>,
    #[serde(rename = "releaseStatus", skip_serializing_if = "Option::is_none")]
    pub release_status: Option<models::ReleaseStatus>,
    #[serde(rename = "tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "unityPackageUrl", skip_serializing_if = "Option::is_none")]
    pub unity_package_url: Option<String>,
    #[serde(rename = "unityVersion", skip_serializing_if = "Option::is_none")]
    pub unity_version: Option<String>,
    #[serde(rename = "urlList", skip_serializing_if = "Option::is_none")]
    pub url_list: Option<Vec<String>>,
}

impl UpdateWorldRequest {
    pub fn new() -> UpdateWorldRequest {
        UpdateWorldRequest {
            ai_disclosure: None,
            asset_url: None,
            asset_version: None,
            author_id: None,
            author_name: None,
            capacity: None,
            description: None,
            disabled_prop_abilities: None,
            image_url: None,
            metadata: None,
            name: None,
            platform: None,
            preview_youtube_id: None,
            recommended_capacity: None,
            release_status: None,
            tags: None,
            unity_package_url: None,
            unity_version: None,
            url_list: None,
        }
    }
}
