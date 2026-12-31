use super::{configuration, ContentType, Error};
use crate::{apis::ResponseContent, models};
use reqwest;
use serde::{de::Error as _, Deserialize, Serialize};

/// struct for typed errors of method [`create_group_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateGroupCalendarEventError {
    Status400(models::Error),
    Status401(models::Error),
    Status403(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_group_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteGroupCalendarEventError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`discover_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DiscoverCalendarEventsError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`follow_group_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FollowGroupCalendarEventError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetCalendarEventsError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_featured_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFeaturedCalendarEventsError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_followed_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFollowedCalendarEventsError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_group_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGroupCalendarEventError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_group_calendar_event_ics`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGroupCalendarEventIcsError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_group_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGroupCalendarEventsError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_group_next_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGroupNextCalendarEventError {
    Status401(models::Error),
    Status404(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`search_calendar_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchCalendarEventsError {
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`update_group_calendar_event`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateGroupCalendarEventError {
    Status400(models::Error),
    Status401(models::Error),
    UnknownValue(serde_json::Value),
}

/// Creates an event for a group on the calendar
pub async fn create_group_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
    create_calendar_event_request: models::CreateCalendarEventRequest,
) -> Result<models::CalendarEvent, Error<CreateGroupCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_body_create_calendar_event_request = create_calendar_event_request;

    let uri_str = format!(
        "{}/calendar/{groupId}/event",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_create_calendar_event_request);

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
            log::debug!("create_group_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEvent`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEvent`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("create_group_calendar_event returned: {content}");
        }
        let entity: Option<CreateGroupCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Delete a group calendar event
pub async fn delete_group_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
    calendar_id: &str,
) -> Result<models::Success, Error<DeleteGroupCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_path_calendar_id = calendar_id;

    let uri_str = format!(
        "{}/calendar/{groupId}/{calendarId}",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id),
        calendarId = crate::apis::urlencode(p_path_calendar_id)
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
            log::debug!("delete_group_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::Success`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::Success`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("delete_group_calendar_event returned: {content}");
        }
        let entity: Option<DeleteGroupCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of calendar events Initially, call without a `nextCursor` parameter For every successive call, use the `nextCursor` property returned in the previous call & the `number` of entries desired for this call The `nextCursor` internally keeps track of the `offset` of the results, the initial request parameters, and accounts for discrepancies that might arise from time elapsed between calls
pub async fn discover_calendar_events(
    configuration: &configuration::Configuration,
    scope: Option<models::CalendarEventDiscoveryScope>,
    categories: Option<&str>,
    tags: Option<&str>,
    featured_results: Option<models::CalendarEventDiscoveryInclusion>,
    non_featured_results: Option<models::CalendarEventDiscoveryInclusion>,
    personalized_results: Option<models::CalendarEventDiscoveryInclusion>,
    minimum_interest_count: Option<i32>,
    minimum_remaining_minutes: Option<i32>,
    upcoming_offset_minutes: Option<i32>,
    n: Option<i32>,
    next_cursor: Option<&str>,
    require_linked_instance: Option<bool>,
    upcoming_sort: Option<models::CalendarEventDiscoverySort>,
) -> Result<models::CalendarEventDiscovery, Error<DiscoverCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_scope = scope;
    let p_query_categories = categories;
    let p_query_tags = tags;
    let p_query_featured_results = featured_results;
    let p_query_non_featured_results = non_featured_results;
    let p_query_personalized_results = personalized_results;
    let p_query_minimum_interest_count = minimum_interest_count;
    let p_query_minimum_remaining_minutes = minimum_remaining_minutes;
    let p_query_upcoming_offset_minutes = upcoming_offset_minutes;
    let p_query_n = n;
    let p_query_next_cursor = next_cursor;
    let p_query_require_linked_instance = require_linked_instance;
    let p_query_upcoming_sort = upcoming_sort;

    let uri_str = format!("{}/calendar/discover", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_scope {
        req_builder = req_builder.query(&[("scope", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_categories {
        req_builder = req_builder.query(&[("categories", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_tags {
        req_builder = req_builder.query(&[("tags", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_featured_results {
        req_builder = req_builder.query(&[("featuredResults", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_non_featured_results {
        req_builder = req_builder.query(&[("nonFeaturedResults", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_personalized_results {
        req_builder = req_builder.query(&[("personalizedResults", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_minimum_interest_count {
        req_builder = req_builder.query(&[("minimumInterestCount", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_minimum_remaining_minutes {
        req_builder = req_builder.query(&[("minimumRemainingMinutes", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_upcoming_offset_minutes {
        req_builder = req_builder.query(&[("upcomingOffsetMinutes", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_next_cursor {
        req_builder = req_builder.query(&[("nextCursor", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_require_linked_instance {
        req_builder = req_builder.query(&[("requireLinkedInstance", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_upcoming_sort {
        req_builder = req_builder.query(&[("upcomingSort", &param_value.to_string())]);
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
            log::debug!("discover_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEventDiscovery`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEventDiscovery`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("discover_calendar_events returned: {content}");
        }
        let entity: Option<DiscoverCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Follow or unfollow an event on a group's calendar
pub async fn follow_group_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
    calendar_id: &str,
    follow_calendar_event_request: models::FollowCalendarEventRequest,
) -> Result<models::CalendarEvent, Error<FollowGroupCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_path_calendar_id = calendar_id;
    let p_body_follow_calendar_event_request = follow_calendar_event_request;

    let uri_str = format!(
        "{}/calendar/{groupId}/{calendarId}/follow",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id),
        calendarId = crate::apis::urlencode(p_path_calendar_id)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_follow_calendar_event_request);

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
            log::debug!("follow_group_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEvent`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEvent`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("follow_group_calendar_event returned: {content}");
        }
        let entity: Option<FollowGroupCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of a user's calendar events for the month in ?date
pub async fn get_calendar_events(
    configuration: &configuration::Configuration,
    date: Option<chrono::DateTime<chrono::FixedOffset>>,
    n: Option<i32>,
    offset: Option<i32>,
) -> Result<models::PaginatedCalendarEventList, Error<GetCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_date = date;
    let p_query_n = n;
    let p_query_offset = offset;

    let uri_str = format!("{}/calendar", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_date {
        req_builder = req_builder.query(&[("date", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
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
            log::debug!("get_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::PaginatedCalendarEventList`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::PaginatedCalendarEventList`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_calendar_events returned: {content}");
        }
        let entity: Option<GetCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of a featured calendar events for the month in ?date
pub async fn get_featured_calendar_events(
    configuration: &configuration::Configuration,
    date: Option<chrono::DateTime<chrono::FixedOffset>>,
    n: Option<i32>,
    offset: Option<i32>,
) -> Result<models::PaginatedCalendarEventList, Error<GetFeaturedCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_date = date;
    let p_query_n = n;
    let p_query_offset = offset;

    let uri_str = format!("{}/calendar/featured", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_date {
        req_builder = req_builder.query(&[("date", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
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
            log::debug!("get_featured_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::PaginatedCalendarEventList`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::PaginatedCalendarEventList`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_featured_calendar_events returned: {content}");
        }
        let entity: Option<GetFeaturedCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of a followed calendar events for the month in ?date
pub async fn get_followed_calendar_events(
    configuration: &configuration::Configuration,
    date: Option<chrono::DateTime<chrono::FixedOffset>>,
    n: Option<i32>,
    offset: Option<i32>,
) -> Result<models::PaginatedCalendarEventList, Error<GetFollowedCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_date = date;
    let p_query_n = n;
    let p_query_offset = offset;

    let uri_str = format!("{}/calendar/following", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_date {
        req_builder = req_builder.query(&[("date", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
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
            log::debug!("get_followed_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::PaginatedCalendarEventList`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::PaginatedCalendarEventList`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_followed_calendar_events returned: {content}");
        }
        let entity: Option<GetFollowedCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a group calendar event
pub async fn get_group_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
    calendar_id: &str,
) -> Result<models::CalendarEvent, Error<GetGroupCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_path_calendar_id = calendar_id;

    let uri_str = format!(
        "{}/calendar/{groupId}/{calendarId}",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id),
        calendarId = crate::apis::urlencode(p_path_calendar_id)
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
            log::debug!("get_group_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEvent`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEvent`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_group_calendar_event returned: {content}");
        }
        let entity: Option<GetGroupCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Returns the specified calendar in iCalendar (ICS) format.
pub async fn get_group_calendar_event_ics(
    configuration: &configuration::Configuration,
    group_id: &str,
    calendar_id: &str,
) -> Result<reqwest::Response, Error<GetGroupCalendarEventIcsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_path_calendar_id = calendar_id;

    let uri_str = format!(
        "{}/calendar/{groupId}/{calendarId}.ics",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id),
        calendarId = crate::apis::urlencode(p_path_calendar_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();

    if !status.is_client_error() && !status.is_server_error() {
        Ok(resp)
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_group_calendar_event_ics returned: {content}");
        }
        let entity: Option<GetGroupCalendarEventIcsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of a group's calendar events
pub async fn get_group_calendar_events(
    configuration: &configuration::Configuration,
    group_id: &str,
    date: Option<chrono::DateTime<chrono::FixedOffset>>,
    n: Option<i32>,
    offset: Option<i32>,
    limit: Option<i32>,
    after: Option<chrono::DateTime<chrono::FixedOffset>>,
    next_cursor: Option<&str>,
    sort: Option<&str>,
) -> Result<models::PaginatedCalendarEventList, Error<GetGroupCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_query_date = date;
    let p_query_n = n;
    let p_query_offset = offset;
    let p_query_limit = limit;
    let p_query_after = after;
    let p_query_next_cursor = next_cursor;
    let p_query_sort = sort;

    let uri_str = format!(
        "{}/calendar/{groupId}",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_date {
        req_builder = req_builder.query(&[("date", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_limit {
        req_builder = req_builder.query(&[("limit", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_after {
        req_builder = req_builder.query(&[("after", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_next_cursor {
        req_builder = req_builder.query(&[("nextCursor", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_sort {
        req_builder = req_builder.query(&[("sort", &param_value.to_string())]);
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
            log::debug!("get_group_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::PaginatedCalendarEventList`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::PaginatedCalendarEventList`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_group_calendar_events returned: {content}");
        }
        let entity: Option<GetGroupCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Return the closest future calendar event scheduled for a group. A group with no future scheduled events answers 404.
pub async fn get_group_next_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
) -> Result<models::CalendarEvent, Error<GetGroupNextCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;

    let uri_str = format!(
        "{}/calendar/{groupId}/next",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id)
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
            log::debug!("get_group_next_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEvent`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEvent`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("get_group_next_calendar_event returned: {content}");
        }
        let entity: Option<GetGroupNextCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Get a list of calendar events by search terms
pub async fn search_calendar_events(
    configuration: &configuration::Configuration,
    search_term: &str,
    utc_offset: Option<i32>,
    n: Option<i32>,
    offset: Option<i32>,
    is_internal_variant: Option<bool>,
) -> Result<models::PaginatedCalendarEventList, Error<SearchCalendarEventsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_search_term = search_term;
    let p_query_utc_offset = utc_offset;
    let p_query_n = n;
    let p_query_offset = offset;
    let p_query_is_internal_variant = is_internal_variant;

    let uri_str = format!("{}/calendar/search", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    req_builder = req_builder.query(&[("searchTerm", &p_query_search_term.to_string())]);
    if let Some(ref param_value) = p_query_utc_offset {
        req_builder = req_builder.query(&[("utcOffset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_n {
        req_builder = req_builder.query(&[("n", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_offset {
        req_builder = req_builder.query(&[("offset", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_is_internal_variant {
        req_builder = req_builder.query(&[("isInternalVariant", &param_value.to_string())]);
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
            log::debug!("search_calendar_events returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::PaginatedCalendarEventList`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::PaginatedCalendarEventList`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("search_calendar_events returned: {content}");
        }
        let entity: Option<SearchCalendarEventsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

/// Updates an event for a group on the calendar
pub async fn update_group_calendar_event(
    configuration: &configuration::Configuration,
    group_id: &str,
    calendar_id: &str,
    update_calendar_event_request: models::UpdateCalendarEventRequest,
) -> Result<models::CalendarEvent, Error<UpdateGroupCalendarEventError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_group_id = group_id;
    let p_path_calendar_id = calendar_id;
    let p_body_update_calendar_event_request = update_calendar_event_request;

    let uri_str = format!(
        "{}/calendar/{groupId}/{calendarId}/event",
        configuration.base_path,
        groupId = crate::apis::urlencode(p_path_group_id),
        calendarId = crate::apis::urlencode(p_path_calendar_id)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    req_builder = req_builder.json(&p_body_update_calendar_event_request);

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
            log::debug!("update_group_calendar_event returned: {content}");
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => return Err(Error::from(serde_json::Error::custom("Received `text/plain` content type response that cannot be converted to `models::CalendarEvent`"))),
            ContentType::Unsupported(unknown_type) => return Err(Error::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to `models::CalendarEvent`")))),
        }
    } else {
        let content = resp.text().await?;
        if configuration.debug {
            log::debug!("update_group_calendar_event returned: {content}");
        }
        let entity: Option<UpdateGroupCalendarEventError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}
