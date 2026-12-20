use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct File {
    #[serde(
        rename = "animationStyle",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub animation_style: Option<Option<models::ImageAnimationStyle>>,
    #[serde(rename = "extension")]
    pub extension: String,
    /// The number of frames for animated spritesheet images.
    #[serde(rename = "frames", skip_serializing_if = "Option::is_none")]
    pub frames: Option<i32>,
    /// The frames per second for animated spritesheet images.
    #[serde(rename = "framesOverTime", skip_serializing_if = "Option::is_none")]
    pub frames_over_time: Option<i32>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "loopStyle", skip_serializing_if = "Option::is_none")]
    pub loop_style: Option<models::ImageLoopStyle>,
    #[serde(rename = "maskTag", skip_serializing_if = "Option::is_none")]
    pub mask_tag: Option<models::ImageMask>,
    #[serde(rename = "mimeType")]
    pub mime_type: models::MimeType,
    #[serde(
        rename = "modifiedThumbnailFileName",
        skip_serializing_if = "Option::is_none"
    )]
    pub modified_thumbnail_file_name: Option<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "order", skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "ownerId")]
    pub owner_id: String,
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "versions")]
    pub versions: Vec<models::FileVersion>,
}

impl File {
    pub fn new(
        extension: String,
        id: String,
        mime_type: models::MimeType,
        name: String,
        owner_id: String,
        tags: Vec<String>,
        versions: Vec<models::FileVersion>,
    ) -> File {
        File {
            animation_style: None,
            extension,
            frames: None,
            frames_over_time: None,
            id,
            loop_style: None,
            mask_tag: None,
            mime_type,
            modified_thumbnail_file_name: None,
            name,
            order: None,
            owner_id,
            tags,
            versions,
        }
    }
}
