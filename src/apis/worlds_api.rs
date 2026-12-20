use super::{configuration, ContentType, Error};
use crate::{apis::ResponseContent, models};
use reqwest;
use serde::{de::Error as _, Deserialize, Serialize};

/// struct for typed errors of method [`add_world_tags`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AddWorldTagsError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`check_user_persistence_exists`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CheckUserPersistenceExistsError {
    Status401(models::Error),
    Status403(models::BareError),
    Status404(),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`create_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateWorldError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_all_user_persistence_data`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteAllUserPersistenceDataError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_user_persistence`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteUserPersistenceError {
    Status401(models::Error),
    Status403(models::BareError),
    Status404(),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteWorldError {
    Status401(models::Error),
    Status403(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_world_platform`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteWorldPlatformError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_world_rating`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteWorldRatingError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_active_worlds`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetActiveWorldsError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_favorited_worlds`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFavoritedWorldsError {
    Status401(models::Error),
    Status403(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_recent_worlds`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetRecentWorldsError {
    Status401(models::Error),
    Status403(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldError {
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world_feedback`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldFeedbackError {
    Status400(models::Error),
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world_instance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldInstanceError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world_metadata`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldMetadataError {
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world_publish_status`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldPublishStatusError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_world_rating`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWorldRatingError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`publish_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PublishWorldError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`remove_world_tags`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoveWorldTagsError {
    Status400(models::Error),
    Status401(models::Error),
    Status403(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`search_worlds`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchWorldsError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`set_world_rating`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SetWorldRatingError {
    Status400(models::Error),
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`unpublish_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UnpublishWorldError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`update_world`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateWorldError {
    Status400(models::Error),
    Status401(models::Error),
    Status403(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// Adds tags to the world's profile
pub async fn add_world_tags(
    configuration: &configuration::Configuration,
    world_id: &str,
    change_world_tags_request: models::ChangeWorldTagsRequest,
) -> Result<models::World, Error<AddWorldTagsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_body_change_world_tags_request = change_world_tags_request;

    let uri_str = format!(
        "{}/worlds/{worldId}/addTags",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_change_world_tags_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("add_world_tags returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::World`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::World`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("add_world_tags returned: {content}");
        }
        let entity: Option<AddWorldTagsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Checks whether the user has persistence data for a given world
pub async fn check_user_persistence_exists(
    configuration: &configuration::Configuration,
    user_id: &str,
    world_id: &str,
) -> Result<(), Error<CheckUserPersistenceExistsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_user_id = user_id;
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/users/{userId}/{worldId}/persist/exists",
        configuration.base_path,
        userId = crate::apis::urlencode(p_path_user_id),
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("check_user_persistence_exists returned: {content}");
        }
        let entity: Option<CheckUserPersistenceExistsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Create a new world. This endpoint requires `assetUrl` to be a valid File object with `.vrcw` file extension, and `imageUrl` to be a valid File object with an image file extension.
pub async fn create_world(
    configuration: &configuration::Configuration,
    create_world_request: Option<models::CreateWorldRequest>,
) -> Result<models::World, Error<CreateWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_body_create_world_request = create_world_request;

    let uri_str = format!("{}/worlds", configuration.base_path);
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_create_world_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("create_world returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::World`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::World`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("create_world returned: {content}");
        }
        let entity: Option<CreateWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Deletes all of the user's persistence data for every world.
pub async fn delete_all_user_persistence_data(
    configuration: &configuration::Configuration,
    user_id: &str,
) -> Result<(), Error<DeleteAllUserPersistenceDataError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_user_id = user_id;

    let uri_str = format!(
        "{}/users/{userId}/persist",
        configuration.base_path,
        userId = crate::apis::urlencode(p_path_user_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_all_user_persistence_data returned: {content}");
        }
        let entity: Option<DeleteAllUserPersistenceDataError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Deletes the user's persistence data for a given world
pub async fn delete_user_persistence(
    configuration: &configuration::Configuration,
    user_id: &str,
    world_id: &str,
) -> Result<(), Error<DeleteUserPersistenceError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_user_id = user_id;
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/users/{userId}/{worldId}/persist",
        configuration.base_path,
        userId = crate::apis::urlencode(p_path_user_id),
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_user_persistence returned: {content}");
        }
        let entity: Option<DeleteUserPersistenceError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Delete a world. Notice a world is never fully \"deleted\", only its ReleaseStatus is set to \"hidden\" and the linked Files are deleted. The WorldID is permanently reserved.
pub async fn delete_world(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<serde_json::Value, Error<DeleteWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_world returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `serde_json::Value`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `serde_json::Value`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_world returned: {content}");
        }
        let entity: Option<DeleteWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Deletes a world platform.
pub async fn delete_world_platform(
    configuration: &configuration::Configuration,
    world_id: &str,
    published_platform: &str,
) -> Result<(), Error<DeleteWorldPlatformError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_path_published_platform = published_platform;

    let uri_str = format!(
        "{}/worlds/{worldId}/platform/{publishedPlatform}",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id),
        publishedPlatform = crate::apis::urlencode(p_path_published_platform)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_world_platform returned: {content}");
        }
        let entity: Option<DeleteWorldPlatformError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Removes the rating the current user has given a world.
pub async fn delete_world_rating(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<models::WorldRating, Error<DeleteWorldRatingError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/rating",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_world_rating returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldRating`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldRating`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_world_rating returned: {content}");
        }
        let entity: Option<DeleteWorldRatingError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Search and list currently Active worlds by query filters.
pub async fn get_active_worlds(
    configuration: &configuration::Configuration,
    featured: Option<bool>,
    sort: Option<models::SortOption>,
    n: Option<i32>,
    order: Option<models::OrderOption>,
    offset: Option<i32>,
    search: Option<&str>,
    tag: Option<&str>,
    notag: Option<&str>,
    release_status: Option<models::ReleaseStatus>,
    max_unity_version: Option<&str>,
    min_unity_version: Option<&str>,
    platform: Option<&str>,
    noplatform: Option<&str>,
) -> Result<Vec<models::LimitedWorld>, Error<GetActiveWorldsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_featured = featured;
    let p_query_sort = sort;
    let p_query_n = n;
    let p_query_order = order;
    let p_query_offset = offset;
    let p_query_search = search;
    let p_query_tag = tag;
    let p_query_notag = notag;
    let p_query_release_status = release_status;
    let p_query_max_unity_version = max_unity_version;
    let p_query_min_unity_version = min_unity_version;
    let p_query_platform = platform;
    let p_query_noplatform = noplatform;

    let uri_str = format!("{}/worlds/active", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_featured {
        req_builder = req_builder.query(&[("featured", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_sort {
        req_builder = req_builder.query(&[("sort", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_order {
        req_builder = req_builder.query(&[("order", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_search {
        req_builder = req_builder.query(&[("search", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_tag {
        req_builder = req_builder.query(&[("tag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_notag {
        req_builder = req_builder.query(&[("notag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_release_status {
        req_builder = req_builder.query(&[("releaseStatus", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_max_unity_version {
        req_builder = req_builder.query(&[("maxUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_min_unity_version {
        req_builder = req_builder.query(&[("minUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_platform {
        req_builder = req_builder.query(&[("platform", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_noplatform {
        req_builder = req_builder.query(&[("noplatform", &param_value.to_string())]);
    }
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_active_worlds returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `Vec&lt;models::LimitedWorld&gt;`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `Vec&lt;models::LimitedWorld&gt;`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_active_worlds returned: {content}");
        }
        let entity: Option<GetActiveWorldsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Search and list favorited worlds by query filters.
pub async fn get_favorited_worlds(
    configuration: &configuration::Configuration,
    featured: Option<bool>,
    sort: Option<models::SortOption>,
    n: Option<i32>,
    order: Option<models::OrderOption>,
    offset: Option<i32>,
    search: Option<&str>,
    tag: Option<&str>,
    notag: Option<&str>,
    release_status: Option<models::ReleaseStatus>,
    max_unity_version: Option<&str>,
    min_unity_version: Option<&str>,
    platform: Option<&str>,
    user_id: Option<&str>,
) -> Result<Vec<models::FavoritedWorld>, Error<GetFavoritedWorldsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_featured = featured;
    let p_query_sort = sort;
    let p_query_n = n;
    let p_query_order = order;
    let p_query_offset = offset;
    let p_query_search = search;
    let p_query_tag = tag;
    let p_query_notag = notag;
    let p_query_release_status = release_status;
    let p_query_max_unity_version = max_unity_version;
    let p_query_min_unity_version = min_unity_version;
    let p_query_platform = platform;
    let p_query_user_id = user_id;

    let uri_str = format!("{}/worlds/favorites", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_featured {
        req_builder = req_builder.query(&[("featured", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_sort {
        req_builder = req_builder.query(&[("sort", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_order {
        req_builder = req_builder.query(&[("order", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_search {
        req_builder = req_builder.query(&[("search", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_tag {
        req_builder = req_builder.query(&[("tag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_notag {
        req_builder = req_builder.query(&[("notag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_release_status {
        req_builder = req_builder.query(&[("releaseStatus", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_max_unity_version {
        req_builder = req_builder.query(&[("maxUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_min_unity_version {
        req_builder = req_builder.query(&[("minUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_platform {
        req_builder = req_builder.query(&[("platform", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_user_id {
        req_builder = req_builder.query(&[("userId", &param_value.to_string())]);
    }
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_favorited_worlds returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `Vec&lt;models::FavoritedWorld&gt;`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `Vec&lt;models::FavoritedWorld&gt;`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_favorited_worlds returned: {content}");
        }
        let entity: Option<GetFavoritedWorldsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Search and list recently visited worlds by query filters.
pub async fn get_recent_worlds(
    configuration: &configuration::Configuration,
    featured: Option<bool>,
    sort: Option<models::SortOption>,
    n: Option<i32>,
    order: Option<models::OrderOption>,
    offset: Option<i32>,
    search: Option<&str>,
    tag: Option<&str>,
    notag: Option<&str>,
    release_status: Option<models::ReleaseStatus>,
    max_unity_version: Option<&str>,
    min_unity_version: Option<&str>,
    platform: Option<&str>,
    user_id: Option<&str>,
) -> Result<Vec<models::World>, Error<GetRecentWorldsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_featured = featured;
    let p_query_sort = sort;
    let p_query_n = n;
    let p_query_order = order;
    let p_query_offset = offset;
    let p_query_search = search;
    let p_query_tag = tag;
    let p_query_notag = notag;
    let p_query_release_status = release_status;
    let p_query_max_unity_version = max_unity_version;
    let p_query_min_unity_version = min_unity_version;
    let p_query_platform = platform;
    let p_query_user_id = user_id;

    let uri_str = format!("{}/worlds/recent", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_featured {
        req_builder = req_builder.query(&[("featured", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_sort {
        req_builder = req_builder.query(&[("sort", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_order {
        req_builder = req_builder.query(&[("order", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_search {
        req_builder = req_builder.query(&[("search", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_tag {
        req_builder = req_builder.query(&[("tag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_notag {
        req_builder = req_builder.query(&[("notag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_release_status {
        req_builder = req_builder.query(&[("releaseStatus", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_max_unity_version {
        req_builder = req_builder.query(&[("maxUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_min_unity_version {
        req_builder = req_builder.query(&[("minUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_platform {
        req_builder = req_builder.query(&[("platform", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_user_id {
        req_builder = req_builder.query(&[("userId", &param_value.to_string())]);
    }
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_recent_worlds returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `Vec&lt;models::World&gt;`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `Vec&lt;models::World&gt;`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_recent_worlds returned: {content}");
        }
        let entity: Option<GetRecentWorldsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get information about a specific World. Works unauthenticated but when so will always return `0` for certain fields.
pub async fn get_world(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<models::World, Error<GetWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::World`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::World`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world returned: {content}");
        }
        let entity: Option<GetWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Returns the report totals for a version of a world the caller owns.
pub async fn get_world_feedback(
    configuration: &configuration::Configuration,
    world_id: &str,
    version_id: i32,
) -> Result<models::WorldFeedback, Error<GetWorldFeedbackError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_path_version_id = version_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/{versionId}/feedback",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id),
        versionId = p_path_version_id
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_feedback returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldFeedback`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldFeedback`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_feedback returned: {content}");
        }
        let entity: Option<GetWorldFeedbackError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Returns a worlds instance.
pub async fn get_world_instance(
    configuration: &configuration::Configuration,
    world_id: &str,
    instance_id: &str,
) -> Result<models::Instance, Error<GetWorldInstanceError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_path_instance_id = instance_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/{instanceId}",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id),
        instanceId = crate::apis::urlencode(p_path_instance_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_instance returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::Instance`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::Instance`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_instance returned: {content}");
        }
        let entity: Option<GetWorldInstanceError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Return a worlds custom metadata. This is currently believed to be unused. Metadata can be set with `updateWorld` and can be any arbitrary object.
pub async fn get_world_metadata(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<models::WorldMetadata, Error<GetWorldMetadataError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/metadata",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_metadata returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldMetadata`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldMetadata`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_metadata returned: {content}");
        }
        let entity: Option<GetWorldMetadataError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Returns a worlds publish status.
pub async fn get_world_publish_status(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<models::WorldPublishStatus, Error<GetWorldPublishStatusError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/publish",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_publish_status returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldPublishStatus`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldPublishStatus`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_publish_status returned: {content}");
        }
        let entity: Option<GetWorldPublishStatusError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Returns the rating the current user has given a world. `value` is `null` for a world they have not rated, and for a world ID no world carries.
pub async fn get_world_rating(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<models::WorldRating, Error<GetWorldRatingError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/rating",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_rating returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldRating`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldRating`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_world_rating returned: {content}");
        }
        let entity: Option<GetWorldRatingError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Publish a world. You can only publish one world per week.
pub async fn publish_world(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<(), Error<PublishWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/publish",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("publish_world returned: {content}");
        }
        let entity: Option<PublishWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Remove tags from the world's profile.  The path is `deleteTags`, not `removeTags` as the user equivalent uses.
pub async fn remove_world_tags(
    configuration: &configuration::Configuration,
    world_id: &str,
    change_world_tags_request: models::ChangeWorldTagsRequest,
) -> Result<models::World, Error<RemoveWorldTagsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_body_change_world_tags_request = change_world_tags_request;

    let uri_str = format!(
        "{}/worlds/{worldId}/deleteTags",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_change_world_tags_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("remove_world_tags returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::World`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::World`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("remove_world_tags returned: {content}");
        }
        let entity: Option<RemoveWorldTagsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Search and list any worlds by query filters.
pub async fn search_worlds(
    configuration: &configuration::Configuration,
    featured: Option<bool>,
    sort: Option<models::SortOption>,
    user: Option<models::SearchWorldsUser>,
    user_id: Option<&str>,
    n: Option<i32>,
    order: Option<models::OrderOption>,
    offset: Option<i32>,
    search: Option<&str>,
    tag: Option<&str>,
    notag: Option<&str>,
    release_status: Option<models::ReleaseStatus>,
    max_unity_version: Option<&str>,
    min_unity_version: Option<&str>,
    platform: Option<&str>,
    noplatform: Option<&str>,
    fuzzy: Option<bool>,
    avatar_specific: Option<bool>,
) -> Result<Vec<models::LimitedWorld>, Error<SearchWorldsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_featured = featured;
    let p_query_sort = sort;
    let p_query_user = user;
    let p_query_user_id = user_id;
    let p_query_n = n;
    let p_query_order = order;
    let p_query_offset = offset;
    let p_query_search = search;
    let p_query_tag = tag;
    let p_query_notag = notag;
    let p_query_release_status = release_status;
    let p_query_max_unity_version = max_unity_version;
    let p_query_min_unity_version = min_unity_version;
    let p_query_platform = platform;
    let p_query_noplatform = noplatform;
    let p_query_fuzzy = fuzzy;
    let p_query_avatar_specific = avatar_specific;

    let uri_str = format!("{}/worlds", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_featured {
        req_builder = req_builder.query(&[("featured", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_sort {
        req_builder = req_builder.query(&[("sort", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_user {
        req_builder = req_builder.query(&[("user", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_user_id {
        req_builder = req_builder.query(&[("userId", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_order {
        req_builder = req_builder.query(&[("order", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_search {
        req_builder = req_builder.query(&[("search", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_tag {
        req_builder = req_builder.query(&[("tag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_notag {
        req_builder = req_builder.query(&[("notag", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_release_status {
        req_builder = req_builder.query(&[("releaseStatus", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_max_unity_version {
        req_builder = req_builder.query(&[("maxUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_min_unity_version {
        req_builder = req_builder.query(&[("minUnityVersion", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_platform {
        req_builder = req_builder.query(&[("platform", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_noplatform {
        req_builder = req_builder.query(&[("noplatform", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_fuzzy {
        req_builder = req_builder.query(&[("fuzzy", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_avatar_specific {
        req_builder = req_builder.query(&[("avatarSpecific", &param_value.to_string())]);
    }
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("search_worlds returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `Vec&lt;models::LimitedWorld&gt;`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `Vec&lt;models::LimitedWorld&gt;`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("search_worlds returned: {content}");
        }
        let entity: Option<SearchWorldsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Rates a world as the current user, replacing any rating they gave it before.
pub async fn set_world_rating(
    configuration: &configuration::Configuration,
    world_id: &str,
    set_world_rating_request: models::SetWorldRatingRequest,
) -> Result<models::WorldRating, Error<SetWorldRatingError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_body_set_world_rating_request = set_world_rating_request;

    let uri_str = format!(
        "{}/worlds/{worldId}/rating",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_set_world_rating_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("set_world_rating returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::WorldRating`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::WorldRating`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("set_world_rating returned: {content}");
        }
        let entity: Option<SetWorldRatingError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Unpublish a world.
pub async fn unpublish_world(
    configuration: &configuration::Configuration,
    world_id: &str,
) -> Result<(), Error<UnpublishWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;

    let uri_str = format!(
        "{}/worlds/{worldId}/publish",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(())
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("unpublish_world returned: {content}");
        }
        let entity: Option<UnpublishWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Update information about a specific World.
pub async fn update_world(
    configuration: &configuration::Configuration,
    world_id: &str,
    update_world_request: Option<models::UpdateWorldRequest>,
) -> Result<models::World, Error<UpdateWorldError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_world_id = world_id;
    let p_body_update_world_request = update_world_request;

    let uri_str = format!(
        "{}/worlds/{worldId}",
        configuration.base_path,
        worldId = crate::apis::urlencode(p_path_world_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_update_world_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("update_world returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::World`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::World`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("update_world returned: {content}");
        }
        let entity: Option<UpdateWorldError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}
