use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FavoriteGroupAvatar {
    Avatar(models::Avatar),
    UnavailableAvatar(models::UnavailableAvatar),
}

impl Default for FavoriteGroupAvatar {
    fn default() -> Self {
        Self::Avatar(Default::default())
    }
}

impl From<models::Avatar> for FavoriteGroupAvatar {
    fn from(value: models::Avatar) -> Self {
        Self::Avatar(value)
    }
}

impl TryFrom<FavoriteGroupAvatar> for models::Avatar {
    type Error = FavoriteGroupAvatar;

    fn try_from(value: FavoriteGroupAvatar) -> Result<Self, Self::Error> {
        match value {
            FavoriteGroupAvatar::Avatar(inner) => Ok(inner),
            other => Err(other),
        }
    }
}

impl From<models::UnavailableAvatar> for FavoriteGroupAvatar {
    fn from(value: models::UnavailableAvatar) -> Self {
        Self::UnavailableAvatar(value)
    }
}

impl TryFrom<FavoriteGroupAvatar> for models::UnavailableAvatar {
    type Error = FavoriteGroupAvatar;

    fn try_from(value: FavoriteGroupAvatar) -> Result<Self, Self::Error> {
        match value {
            FavoriteGroupAvatar::UnavailableAvatar(inner) => Ok(inner),
            other => Err(other),
        }
    }
}
