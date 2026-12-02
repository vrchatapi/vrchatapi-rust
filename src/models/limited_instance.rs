use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct LimitedInstance {
    /// `type`, `groupAccessType` and `canRequestInvite` folded into one value.  | `type` | `groupAccessType` | `canRequestInvite` | `accessType` | | --- | --- | --- | --- | | `public` | | | `public` | | `friends` | | | `friends` | | `hidden` | | | `friendsPlus` | | `private` | | `false` | `invite` | | `private` | | `true` | `invitePlus` | | `group` | `public` | | `groupPublic` | | `group` | `plus` | | `groupPlus` | | `group` | `members` | | `group` |
    #[serde(rename = "accessType")]
    pub access_type: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "calendarEntryId", deserialize_with = "Option::deserialize")]
    pub calendar_entry_id: Option<String>,
    #[serde(rename = "capacity")]
    pub capacity: i32,
    #[serde(rename = "categoryId", deserialize_with = "Option::deserialize")]
    pub category_id: Option<String>,
    /// The `languages` the instance was created with.
    #[serde(rename = "creationLanguages")]
    pub creation_languages: Vec<String>,
    #[serde(rename = "description", deserialize_with = "Option::deserialize")]
    pub description: Option<String>,
    #[serde(rename = "disabledPropAbilities")]
    pub disabled_prop_abilities: Vec<String>,
    #[serde(
        rename = "displayName",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<Option<String>>,
    #[serde(rename = "displayVibeId", deserialize_with = "Option::deserialize")]
    pub display_vibe_id: Option<String>,
    /// Empty while the instance has no users.
    #[serde(rename = "dominantLanguage")]
    pub dominant_language: String,
    #[serde(rename = "friendIcons")]
    pub friend_icons: Vec<serde_json::Value>,
    #[serde(rename = "friendOccupants")]
    pub friend_occupants: Vec<serde_json::Value>,
    #[serde(rename = "full")]
    pub full: bool,
    #[serde(rename = "groupAccessType", skip_serializing_if = "Option::is_none")]
    pub group_access_type: Option<models::GroupAccessType>,
    #[serde(rename = "hasCapacityForYou", skip_serializing_if = "Option::is_none")]
    pub has_capacity_for_you: Option<bool>,
    /// InstanceID can be \"offline\" on User profiles if you are not friends with that user and \"private\" if you are friends and user is in private instance.
    #[serde(rename = "id")]
    pub id: String,
    /// InstanceID can be \"offline\" on User profiles if you are not friends with that user and \"private\" if you are friends and user is in private instance.
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    #[serde(rename = "languageRatio")]
    pub language_ratio: std::collections::HashMap<String, serde_json::Value>,
    /// The keys of languageRatio, ordered by their share of the instance.
    #[serde(rename = "languages")]
    pub languages: Vec<String>,
    #[serde(rename = "languagesIso639")]
    pub languages_iso639: Vec<String>,
    /// Represents a unique location, consisting of a world identifier and an instance identifier, or \"offline\" if the user is not on your friends list.
    #[serde(rename = "location")]
    pub location: String,
    #[serde(
        rename = "minimumAvatarPerformance",
        deserialize_with = "Option::deserialize"
    )]
    pub minimum_avatar_performance: Option<String>,
    #[serde(rename = "n_users")]
    pub n_users: i32,
    /// The icon of the group `ownerId` names, or `null` when `ownerId` is.
    #[serde(rename = "ownerIconUrl", deserialize_with = "Option::deserialize")]
    pub owner_icon_url: Option<String>,
    /// A groupId if the instance type is \"group\", null if instance type is public, or a userId otherwise
    #[serde(rename = "ownerId", deserialize_with = "Option::deserialize")]
    pub owner_id: Option<String>,
    /// The `name` of the group `ownerId` names, or `null` when `ownerId` is.
    #[serde(rename = "ownerName", deserialize_with = "Option::deserialize")]
    pub owner_name: Option<String>,
    #[serde(rename = "permanent")]
    pub permanent: bool,
    #[serde(rename = "photonRegion")]
    pub photon_region: models::Region,
    #[serde(rename = "platforms")]
    pub platforms: models::InstancePlatforms,
    #[serde(rename = "queueEnabled")]
    pub queue_enabled: bool,
    #[serde(rename = "queueSize")]
    pub queue_size: i32,
    #[serde(rename = "recommendedCapacity")]
    pub recommended_capacity: i32,
    #[serde(rename = "region")]
    pub region: models::InstanceRegion,
    #[serde(rename = "roleRestricted", skip_serializing_if = "Option::is_none")]
    pub role_restricted: Option<bool>,
    #[serde(rename = "shortName", deserialize_with = "Option::deserialize")]
    pub short_name: Option<String>,
    /// The tags array on Instances usually contain the language tags of the people in the instance.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "type")]
    pub r#type: models::InstanceType,
    #[serde(rename = "userCount")]
    pub user_count: i32,
    #[serde(rename = "userIcons")]
    pub user_icons: Vec<String>,
    #[serde(rename = "vibeIds")]
    pub vibe_ids: Vec<String>,
    #[serde(rename = "world")]
    pub world: models::World,
    /// WorldID be \"offline\" on User profiles if you are not friends with that user.
    #[serde(rename = "worldId")]
    pub world_id: String,
}

impl LimitedInstance {
    pub fn new(
        access_type: String,
        active: bool,
        calendar_entry_id: Option<String>,
        capacity: i32,
        category_id: Option<String>,
        creation_languages: Vec<String>,
        description: Option<String>,
        disabled_prop_abilities: Vec<String>,
        display_vibe_id: Option<String>,
        dominant_language: String,
        friend_icons: Vec<serde_json::Value>,
        friend_occupants: Vec<serde_json::Value>,
        full: bool,
        id: String,
        instance_id: String,
        language_ratio: std::collections::HashMap<String, serde_json::Value>,
        languages: Vec<String>,
        languages_iso639: Vec<String>,
        location: String,
        minimum_avatar_performance: Option<String>,
        n_users: i32,
        owner_icon_url: Option<String>,
        owner_id: Option<String>,
        owner_name: Option<String>,
        permanent: bool,
        photon_region: models::Region,
        platforms: models::InstancePlatforms,
        queue_enabled: bool,
        queue_size: i32,
        recommended_capacity: i32,
        region: models::InstanceRegion,
        short_name: Option<String>,
        tags: Vec<String>,
        r#type: models::InstanceType,
        user_count: i32,
        user_icons: Vec<String>,
        vibe_ids: Vec<String>,
        world: models::World,
        world_id: String,
    ) -> LimitedInstance {
        LimitedInstance {
            access_type,
            active,
            calendar_entry_id,
            capacity,
            category_id,
            creation_languages,
            description,
            disabled_prop_abilities,
            display_name: None,
            display_vibe_id,
            dominant_language,
            friend_icons,
            friend_occupants,
            full,
            group_access_type: None,
            has_capacity_for_you: None,
            id,
            instance_id,
            language_ratio,
            languages,
            languages_iso639,
            location,
            minimum_avatar_performance,
            n_users,
            owner_icon_url,
            owner_id,
            owner_name,
            permanent,
            photon_region,
            platforms,
            queue_enabled,
            queue_size,
            recommended_capacity,
            region,
            role_restricted: None,
            short_name,
            tags,
            r#type,
            user_count,
            user_icons,
            vibe_ids,
            world,
            world_id,
        }
    }
}
