use base64::Engine;
use chrono::NaiveDate;
use reqwest::blocking::Client;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

const BASE_URL: &str = "https://www.recurse.com";
const API_VERSION: &str = "v1";

#[derive(Debug, Error)]
pub enum RcApiError {
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    #[error("Authentication failed")]
    AuthenticationFailed,

    #[error("Resource not found")]
    NotFound,

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("API error: {0}")]
    ApiError(String),
}

pub type Result<T> = std::result::Result<T, RcApiError>;

// ============================================================================
// Core Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Location {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub short_name: Option<String>,
    #[serde(rename = "type", default)]
    pub location_type: Option<String>,
    #[serde(default)]
    pub ascii_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Batch {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub short_name: Option<String>,
    #[serde(default)]
    pub alt_name: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Company {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Stint {
    pub id: u32,
    #[serde(rename = "type")]
    pub stint_type: String,
    #[serde(default)]
    pub title: Option<String>,
    pub for_half_batch: bool,
    pub in_progress: bool,
    pub start_date: String,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub batch: Option<Batch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: u32,
    pub first_name: String,
    pub last_name: String,
    pub name: String,
    pub name_hl: String,
    pub email: String,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub employer_role: Option<String>,
    #[serde(default)]
    pub twitter: Option<String>,
    #[serde(default)]
    pub pronouns: Option<String>,
    #[serde(default)]
    pub unformatted_phone_number: Option<String>,
    #[serde(default)]
    pub zoom_url: Option<String>,
    #[serde(default)]
    pub zulip_id: Option<u32>,
    #[serde(default)]
    pub personal_site_url: Option<String>,
    #[serde(default)]
    pub blog_url: Option<String>,
    #[serde(default)]
    pub cluster_username: Option<String>,
    #[serde(default)]
    pub linkedin: Option<String>,
    pub image_path: String,
    #[serde(default)]
    pub phone_number: Option<String>,
    pub slug: String,
    #[serde(default)]
    pub joy_of_computing_username: Option<String>,

    // Profile fields with rendered HTML and highlights
    #[serde(default)]
    pub bio_rendered: Option<String>,
    #[serde(default)]
    pub bio_match: Option<bool>,
    #[serde(default)]
    pub bio_hl: Option<String>,
    #[serde(default)]
    pub bio_truncated: Option<String>,

    #[serde(default)]
    pub before_rc_rendered: Option<String>,
    #[serde(default)]
    pub before_rc_match: Option<bool>,
    #[serde(default)]
    pub before_rc_hl: Option<String>,
    #[serde(default)]
    pub before_rc_truncated: Option<String>,

    #[serde(default)]
    pub during_rc_rendered: Option<String>,
    #[serde(default)]
    pub during_rc_match: Option<bool>,
    #[serde(default)]
    pub during_rc_hl: Option<String>,
    #[serde(default)]
    pub during_rc_truncated: Option<String>,

    #[serde(default)]
    pub interests_rendered: Option<String>,
    #[serde(default)]
    pub interests_match: Option<bool>,
    #[serde(default)]
    pub interests_hl: Option<String>,
    #[serde(default)]
    pub interests_truncated: Option<String>,

    #[serde(default)]
    pub zulip_intro_rendered: Option<String>,
    #[serde(default)]
    pub zulip_intro_match: Option<bool>,
    #[serde(default)]
    pub zulip_intro_hl: Option<String>,
    #[serde(default)]
    pub zulip_intro_truncated: Option<String>,

    #[serde(default)]
    pub employer_info_rendered: Option<String>,
    #[serde(default)]
    pub employer_info_match: Option<bool>,
    #[serde(default)]
    pub employer_info_hl: Option<String>,
    #[serde(default)]
    pub employer_info_truncated: Option<String>,

    #[serde(default)]
    pub github_rendered: Option<String>,
    #[serde(default)]
    pub github_match: Option<bool>,
    #[serde(default)]
    pub github_hl: Option<String>,
    #[serde(default)]
    pub github_truncated: Option<String>,

    #[serde(default)]
    pub phone_number_rendered: Option<String>,
    #[serde(default)]
    pub phone_number_match: Option<bool>,
    #[serde(default)]
    pub phone_number_hl: Option<String>,
    #[serde(default)]
    pub phone_number_truncated: Option<String>,

    #[serde(default)]
    pub email_rendered: Option<String>,
    #[serde(default)]
    pub email_match: Option<bool>,
    #[serde(default)]
    pub email_hl: Option<String>,
    #[serde(default)]
    pub email_truncated: Option<String>,

    #[serde(default)]
    pub results_count: Option<u32>,

    #[serde(default)]
    pub current_location: Option<Location>,
    #[serde(default)]
    pub stints: Vec<Stint>,
    #[serde(default)]
    pub company: Option<Company>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PersonInfo {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HubVisit {
    pub person: PersonInfo,
    pub date: String,
    #[serde(default)]
    pub app_data: serde_json::Value,
    #[serde(default)]
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub created_by_app: Option<String>,
    #[serde(default)]
    pub updated_by_app: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Token {
    pub id: u32,
    pub token: String,
    pub description: String,
    #[serde(default)]
    pub last_used_at: Option<String>,
}

// Deprecated People API types
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Person {
    pub id: u32,
    pub first_name: String,
    #[serde(default)]
    pub middle_name: Option<String>,
    pub last_name: String,
    pub email: String,
    #[serde(default)]
    pub twitter: Option<String>,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub batch_id: Option<u32>,
    #[serde(default)]
    pub phone_number: Option<String>,
    pub has_photo: bool,
    #[serde(default)]
    pub interests: Option<String>,
    #[serde(default)]
    pub before_rc: Option<String>,
    #[serde(default)]
    pub during_rc: Option<String>,
    pub is_faculty: bool,
    pub is_hacker_schooler: bool,
    #[serde(default)]
    pub job: Option<String>,
    pub image: String,
    #[serde(default)]
    pub batch: Option<Batch>,
    #[serde(default)]
    pub pseudonym: Option<String>,
    #[serde(default)]
    pub current_location: Option<Location>,
    #[serde(default)]
    pub stints: Vec<DeprecatedStint>,
    #[serde(default)]
    pub batches: Vec<Batch>,
    #[serde(default)]
    pub projects: Vec<serde_json::Value>,
    #[serde(default)]
    pub links: Vec<serde_json::Value>,
    #[serde(default)]
    pub skills: Vec<serde_json::Value>,
    #[serde(default)]
    pub bio: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeprecatedStint {
    #[serde(default)]
    pub batch_id: Option<u32>,
    pub start_date: String,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(rename = "type")]
    pub stint_type: String,
}

// ============================================================================
// Query Parameters
// ============================================================================

#[derive(Debug, Default, Clone)]
pub struct ProfileSearchParams {
    pub query: Option<String>,
    pub batch_id: Option<u32>,
    pub location_id: Option<u32>,
    pub role: Option<String>,
    pub scope: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Default, Clone)]
pub struct LocationSearchParams {
    pub query: String,
    pub limit: Option<u32>,
}

#[derive(Debug, Default, Clone)]
pub struct HubVisitQueryParams {
    pub date: Option<NaiveDate>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub person_id: Option<u32>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

#[derive(Debug, Default, Clone)]
pub struct HubVisitUpdate {
    pub notes: Option<String>,
    pub app_data: Option<serde_json::Value>,
}

// ============================================================================
// Authentication
// ============================================================================

#[derive(Debug, Clone)]
pub enum Authentication {
    Bearer(String),
    Basic { email: String, password: String },
}

impl Authentication {
    fn to_header_value(&self) -> String {
        match self {
            Authentication::Bearer(token) => format!("Bearer {}", token),
            Authentication::Basic { email, password } => {
                let credentials = format!("{}:{}", email, password);
                let encoded = base64::engine::general_purpose::STANDARD.encode(credentials);
                format!("Basic {}", encoded)
            }
        }
    }
}

// ============================================================================
// Client
// ============================================================================

pub struct RcApiClient {
    client: Client,
    auth: Authentication,
    base_url: String,
}

impl RcApiClient {
    /// Create a new API client with bearer token authentication
    pub fn new(access_token: String) -> Result<Self> {
        Self::with_auth(Authentication::Bearer(access_token))
    }

    /// Create a new API client with basic authentication
    pub fn with_basic_auth(email: String, password: String) -> Result<Self> {
        Self::with_auth(Authentication::Basic { email, password })
    }

    /// Create a new API client with custom authentication
    pub fn with_auth(auth: Authentication) -> Result<Self> {
        let client = Client::builder().user_agent("rc-vcf/0.1.0").build()?;

        Ok(Self {
            client,
            auth,
            base_url: BASE_URL.to_string(),
        })
    }

    /// Set a custom base URL (useful for testing)
    pub fn with_base_url(mut self, base_url: String) -> Self {
        self.base_url = base_url;
        self
    }

    fn build_url(&self, path: &str) -> String {
        format!("{}/api/{}{}", self.base_url, API_VERSION, path)
    }

    fn auth_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&self.auth.to_header_value()).unwrap(),
        );
        headers
    }

    // ========================================================================
    // Profiles API
    // ========================================================================

    /// Search for profiles
    pub fn search_profiles(&self, params: ProfileSearchParams) -> Result<Vec<Profile>> {
        let url = self.build_url("/profiles");
        let mut query_params = Vec::new();

        if let Some(q) = params.query {
            query_params.push(("query", q));
        }
        if let Some(bid) = params.batch_id {
            query_params.push(("batch_id", bid.to_string()));
        }
        if let Some(lid) = params.location_id {
            query_params.push(("location_id", lid.to_string()));
        }
        if let Some(role) = params.role {
            query_params.push(("role", role));
        }
        if let Some(scope) = params.scope {
            query_params.push(("scope", scope));
        }
        if let Some(limit) = params.limit {
            query_params.push(("limit", limit.to_string()));
        }
        if let Some(offset) = params.offset {
            query_params.push(("offset", offset.to_string()));
        }

        let response = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .query(&query_params)
            .send()?;

        Self::handle_response(response)
    }

    /// Get a profile by person ID
    pub fn get_profile_by_id(&self, person_id: u32) -> Result<Profile> {
        let url = self.build_url(&format!("/profiles/{}", person_id));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get a profile by email
    pub fn get_profile_by_email(&self, email: &str) -> Result<Profile> {
        let url = self.build_url(&format!("/profiles/{}", urlencoding::encode(email)));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get the current user's profile
    pub fn get_my_profile(&self) -> Result<Profile> {
        let url = self.build_url("/profiles/me");
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // Tokens API
    // ========================================================================

    /// Create a personal access token (requires basic auth)
    pub fn create_token(&self, description: &str) -> Result<Token> {
        let url = self.build_url("/tokens");
        let params = [("description", description)];

        let response = self
            .client
            .post(&url)
            .headers(self.auth_headers())
            .form(&params)
            .send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // Batches API
    // ========================================================================

    /// List all batches
    pub fn list_batches(&self) -> Result<Vec<Batch>> {
        let url = self.build_url("/batches");
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get a batch by ID
    pub fn get_batch(&self, batch_id: u32) -> Result<Batch> {
        let url = self.build_url(&format!("/batches/{}", batch_id));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get people in a batch (deprecated - use search_profiles instead)
    #[deprecated(note = "Use search_profiles with batch_id parameter instead")]
    pub fn get_batch_people(&self, batch_id: u32) -> Result<Vec<Person>> {
        let url = self.build_url(&format!("/batches/{}/people", batch_id));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // Locations API
    // ========================================================================

    /// Search for locations
    pub fn search_locations(&self, params: LocationSearchParams) -> Result<Vec<Location>> {
        let url = self.build_url("/locations");
        let mut query_params = vec![("query", params.query)];

        if let Some(limit) = params.limit {
            query_params.push(("limit", limit.to_string()));
        }

        let response = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .query(&query_params)
            .send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // Hub Visits API
    // ========================================================================

    /// Get hub visits
    pub fn get_hub_visits(&self, params: HubVisitQueryParams) -> Result<Vec<HubVisit>> {
        let url = self.build_url("/hub_visits");
        let mut query_params = Vec::new();

        if let Some(date) = params.date {
            query_params.push(("date", date.to_string()));
        }
        if let Some(start_date) = params.start_date {
            query_params.push(("start_date", start_date.to_string()));
        }
        if let Some(end_date) = params.end_date {
            query_params.push(("end_date", end_date.to_string()));
        }
        if let Some(person_id) = params.person_id {
            query_params.push(("person_id", person_id.to_string()));
        }
        if let Some(page) = params.page {
            query_params.push(("page", page.to_string()));
        }
        if let Some(per_page) = params.per_page {
            query_params.push(("per_page", per_page.to_string()));
        }

        let response = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .query(&query_params)
            .send()?;

        Self::handle_response(response)
    }

    /// Get a specific hub visit
    pub fn get_hub_visit(&self, person_id: u32, date: NaiveDate) -> Result<HubVisit> {
        let url = self.build_url(&format!("/hub_visits/{}/{}", person_id, date));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Update or create a hub visit
    pub fn update_hub_visit(
        &self,
        person_id: u32,
        date: NaiveDate,
        update: HubVisitUpdate,
    ) -> Result<HubVisit> {
        let url = self.build_url(&format!("/hub_visits/{}/{}", person_id, date));
        let mut form = HashMap::new();

        if let Some(notes) = update.notes {
            form.insert("notes", notes);
        }
        if let Some(app_data) = update.app_data {
            form.insert("app_data", app_data.to_string());
        }

        let response = self
            .client
            .patch(&url)
            .headers(self.auth_headers())
            .form(&form)
            .send()?;

        Self::handle_response(response)
    }

    /// Delete a hub visit
    pub fn delete_hub_visit(&self, person_id: u32, date: NaiveDate) -> Result<()> {
        let url = self.build_url(&format!("/hub_visits/{}/{}", person_id, date));
        let response = self
            .client
            .delete(&url)
            .headers(self.auth_headers())
            .send()?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(Self::error_from_status(response.status()))
        }
    }

    /// Replace notes on a hub visit
    pub fn replace_hub_visit_notes(
        &self,
        person_id: u32,
        date: NaiveDate,
        notes: &str,
    ) -> Result<HubVisit> {
        let url = self.build_url(&format!("/hub_visits/{}/{}/notes", person_id, date));
        let params = [("notes", notes)];

        let response = self
            .client
            .patch(&url)
            .headers(self.auth_headers())
            .form(&params)
            .send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // People API (Deprecated)
    // ========================================================================

    /// Get a person by ID (deprecated - use get_profile_by_id instead)
    #[deprecated(note = "Use get_profile_by_id instead")]
    pub fn get_person_by_id(&self, person_id: u32) -> Result<Person> {
        let url = self.build_url(&format!("/people/{}", person_id));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get a person by email (deprecated - use get_profile_by_email instead)
    #[deprecated(note = "Use get_profile_by_email instead")]
    pub fn get_person_by_email(&self, email: &str) -> Result<Person> {
        let url = self.build_url(&format!("/people/{}", urlencoding::encode(email)));
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Get the current user (deprecated - use get_my_profile instead)
    #[deprecated(note = "Use get_my_profile instead")]
    pub fn get_me(&self) -> Result<Person> {
        let url = self.build_url("/people/me");
        let response = self.client.get(&url).headers(self.auth_headers()).send()?;

        Self::handle_response(response)
    }

    /// Search for people (deprecated - use search_profiles instead)
    #[deprecated(note = "Use search_profiles instead")]
    pub fn search_people(&self, query: &str) -> Result<Vec<Person>> {
        let url = self.build_url("/people/search");
        let params = [("q", query)];

        let response = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .query(&params)
            .send()?;

        Self::handle_response(response)
    }

    // ========================================================================
    // Response Handling
    // ========================================================================

    fn handle_response<T: for<'de> Deserialize<'de>>(
        response: reqwest::blocking::Response,
    ) -> Result<T> {
        let status = response.status();

        if status.is_success() {
            // Get the response text first for better error messages
            let text = response.text()?;

            // Try to deserialize, providing helpful error message on failure
            serde_json::from_str(&text).map_err(|e| {
                eprintln!("Failed to deserialize response. Error: {}", e);
                eprintln!("Response body:\n{}", text);
                RcApiError::ApiError(format!("JSON deserialization failed: {}", e))
            })
        } else {
            Err(Self::error_from_status(status))
        }
    }

    fn error_from_status(status: reqwest::StatusCode) -> RcApiError {
        match status.as_u16() {
            401 => RcApiError::AuthenticationFailed,
            404 => RcApiError::NotFound,
            400 => RcApiError::BadRequest("Bad request".to_string()),
            _ => RcApiError::ApiError(format!("HTTP {}", status)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bearer_auth_header() {
        let auth = Authentication::Bearer("test_token".to_string());
        assert_eq!(auth.to_header_value(), "Bearer test_token");
    }

    #[test]
    fn test_basic_auth_header() {
        let auth = Authentication::Basic {
            email: "test@example.com".to_string(),
            password: "password".to_string(),
        };
        let header = auth.to_header_value();
        assert!(header.starts_with("Basic "));
    }

    #[test]
    fn test_url_building() {
        let client = RcApiClient::new("test_token".to_string()).unwrap();
        assert_eq!(
            client.build_url("/profiles"),
            "https://www.recurse.com/api/v1/profiles"
        );
    }
}
