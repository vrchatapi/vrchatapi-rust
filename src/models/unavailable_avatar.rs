use crate::models;
use serde::{Deserialize, Serialize};

/// An avatar that is no longer available.
#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnavailableAvatar {
    #[serde(rename = "assetUrl")]
    pub asset_url: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "authorId")]
    pub author_id: String,
    #[serde(rename = "authorName")]
    pub author_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "featured")]
    pub featured: bool,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "imageUrl")]
    pub image_url: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "releaseStatus")]
    pub release_status: models::ReleaseStatus,
    #[serde(rename = "thumbnailImageUrl")]
    pub thumbnail_image_url: String,
    #[serde(rename = "unityPackageUrl")]
    pub unity_package_url: String,
    #[serde(rename = "unityPackageUrlObject")]
    pub unity_package_url_object: models::AvatarUnityPackageUrlObject,
    #[serde(rename = "unityPackages")]
    pub unity_packages: String,
    #[serde(rename = "version")]
    pub version: i32,
}

impl UnavailableAvatar {
    /// An avatar that is no longer available.
    pub fn new(
        asset_url: String,
        author_id: String,
        author_name: String,
        description: String,
        featured: bool,
        id: String,
        image_url: String,
        name: String,
        release_status: models::ReleaseStatus,
        thumbnail_image_url: String,
        unity_package_url: String,
        unity_package_url_object: models::AvatarUnityPackageUrlObject,
        unity_packages: String,
        version: i32,
    ) -> UnavailableAvatar {
        UnavailableAvatar {
            asset_url,
            author_id,
            author_name,
            description,
            featured,
            id,
            image_url,
            name,
            release_status,
            thumbnail_image_url,
            unity_package_url,
            unity_package_url_object,
            unity_packages,
            version,
        }
    }
}
