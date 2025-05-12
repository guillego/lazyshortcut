use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use shortcut_api::{
    apis::{
        Error,
        configuration::Configuration,
        default_api::{self},
    },
    models,
};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

/// Client error types for the Shortcut API wrapper
#[derive(Debug, Error)]
pub enum ClientError {
    #[error("API error: {0}")]
    ApiError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),
}

// Custom implementation to handle API errors
impl ClientError {
    pub fn from_error<T>(err: Error<T>) -> Self
    where
        T: std::fmt::Debug,
    {
        match err {
            Error::ResponseError(e) => ClientError::ApiError(format!("Response error: {:?}", e)),
            Error::Reqwest(e) => ClientError::ConnectionError(format!("Request error: {}", e)),
            Error::Serde(e) => ClientError::ApiError(format!("Serialization error: {}", e)),
            _ => ClientError::ApiError(format!("Unknown API error: {:?}", err)),
        }
    }
}

/// Core client for interacting with the Shortcut API
#[derive(Clone)]
pub struct ShortcutClient {
    configuration: Arc<Configuration>,
    api_key: String,
    organization: Option<String>,
}

impl ShortcutClient {
    /// Create a new Shortcut client with the given API key
    pub fn new(api_key: String) -> Self {
        let mut configuration = Configuration::new();

        // Create custom headers for the client
        let mut headers = HeaderMap::new();

        // Add the Shortcut-Token header
        headers.insert(
            HeaderName::from_static("shortcut-token"),
            HeaderValue::from_str(&api_key).expect("Invalid API key format"),
        );

        // Create a custom reqwest client with better settings
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .use_rustls_tls()
            .https_only(true)
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        configuration.client = client;

        Self {
            configuration: Arc::new(configuration),
            api_key,
            organization: None,
        }
    }

    /// Set the organization context for this client
    pub fn with_organization(mut self, org: String) -> Self {
        self.organization = Some(org.clone());

        // Create a new configuration with both the token and organization headers
        let mut configuration = Configuration::new();
        let mut headers = HeaderMap::new();

        // Add the Shortcut-Token header
        headers.insert(
            HeaderName::from_static("shortcut-token"),
            HeaderValue::from_str(&self.api_key).expect("Invalid API key format"),
        );

        // Add the Shortcut-Organization header
        headers.insert(
            HeaderName::from_static("shortcut-organization"),
            HeaderValue::from_str(&org).expect("Invalid organization name format"),
        );

        // Build a new client with the headers
        configuration.client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .use_rustls_tls()
            .https_only(true)
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        self.configuration = Arc::new(configuration);
        self
    }

    /// Get the client configuration
    pub fn configuration(&self) -> Arc<Configuration> {
        self.configuration.clone()
    }

    /// Get current member info
    pub async fn get_current_member(&self) -> Result<models::MemberInfo, ClientError> {
        match default_api::get_current_member_info(&self.configuration).await {
            Ok(result) => Ok(result),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }
    /// Get a specific story by ID
    pub async fn get_story(&self, story_id: i64) -> Result<models::Story, ClientError> {
        let params = default_api::GetStoryParams {
            story_public_id: story_id,
        };

        match default_api::get_story(&self.configuration, params).await {
            Ok(story) => Ok(story),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }

    /// Search for stories
    pub async fn search_stories(
        &self,
        query: String,
        page_size: Option<i64>,
    ) -> Result<models::StorySearchResults, ClientError> {
        let params = default_api::SearchStoriesParams {
            query,
            page_size,
            detail: Some("full".to_string()),
            next: None,
            entity_types: None,
        };

        match default_api::search_stories(&self.configuration, params).await {
            Ok(results) => Ok(results),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }

    /// Get a specific epic by ID
    pub async fn get_epic(&self, epic_id: i64) -> Result<models::Epic, ClientError> {
        let params = default_api::GetEpicParams {
            epic_public_id: epic_id,
        };

        match default_api::get_epic(&self.configuration, params).await {
            Ok(epic) => Ok(epic),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }

    /// Get all stories in an iteration
    pub async fn get_iteration_stories(
        &self,
        iteration_id: i64,
    ) -> Result<Vec<models::StorySlim>, ClientError> {
        let params = default_api::ListIterationStoriesParams {
            iteration_public_id: iteration_id,
            includes_description: Some(true),
        };

        match default_api::list_iteration_stories(&self.configuration, params).await {
            Ok(stories) => Ok(stories),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }

    /// Get all members
    pub async fn list_members(&self) -> Result<Vec<models::Member>, ClientError> {
        // Using an empty params object since the API doesn't seem to need the org parameter
        // and trying to use it causes errors
        let params = default_api::ListMembersParams {
            org_public_id: None, // Don't pass organization parameter
        };

        match default_api::list_members(&self.configuration, params).await {
            Ok(members) => Ok(members),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }

    /// Get all workflows
    pub async fn list_workflows(&self) -> Result<Vec<models::Workflow>, ClientError> {
        match default_api::list_workflows(&self.configuration).await {
            Ok(workflows) => Ok(workflows),
            Err(err) => Err(ClientError::from_error(err)),
        }
    }
}

/// Configuration for initializing the Shortcut client
pub struct ShortcutConfig {
    pub api_key: String,
}

impl ShortcutConfig {
    /// Create a new configuration with the given API key
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }

    /// Build a client from this configuration
    pub fn build_client(&self) -> ShortcutClient {
        ShortcutClient::new(self.api_key.clone())
    }
}
