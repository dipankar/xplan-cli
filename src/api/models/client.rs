//! Client entity models

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::common::*;

/// Client entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    /// Unique identifier
    pub id: String,

    /// Entity name (usually "Last, First")
    pub entity_name: String,

    /// First name
    pub first_name: Option<String>,

    /// Last name
    pub last_name: Option<String>,

    /// Preferred name
    pub preferred_name: Option<String>,

    /// Date of birth
    pub date_of_birth: Option<NaiveDate>,

    /// Gender
    pub gender: Option<Gender>,

    /// Tax file number (masked)
    pub tfn: Option<String>,

    /// Status
    #[serde(default)]
    pub status: EntityStatus,

    /// Client type
    pub client_type: Option<ClientType>,

    /// Adviser ID
    pub adviser_id: Option<String>,

    /// Contact information
    #[serde(default)]
    pub contact: ContactInfo,

    /// Residential address
    pub residential_address: Option<Address>,

    /// Postal address
    pub postal_address: Option<Address>,

    /// Partner/spouse client ID
    pub partner_id: Option<String>,

    /// Employment information
    pub employment: Option<EmploymentInfo>,

    /// Client notes
    pub notes: Option<String>,

    /// Audit information
    #[serde(default)]
    pub audit: AuditInfo,

    /// API bookmark for pagination
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
}

/// Client type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ClientType {
    Individual,
    Joint,
    Company,
    Trust,
    Smsf,
    Partnership,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for ClientType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClientType::Individual => write!(f, "Individual"),
            ClientType::Joint => write!(f, "Joint"),
            ClientType::Company => write!(f, "Company"),
            ClientType::Trust => write!(f, "Trust"),
            ClientType::Smsf => write!(f, "SMSF"),
            ClientType::Partnership => write!(f, "Partnership"),
            ClientType::Other => write!(f, "Other"),
        }
    }
}

/// Employment information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmploymentInfo {
    pub status: Option<EmploymentStatus>,
    pub occupation: Option<String>,
    pub employer: Option<String>,
    pub income: Option<Money>,
    pub retirement_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EmploymentStatus {
    Employed,
    SelfEmployed,
    Unemployed,
    Retired,
    Student,
    HomeCareer,
    #[serde(other)]
    Other,
}

/// Client summary for list views
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientSummary {
    pub id: String,
    pub entity_name: String,
    pub status: EntityStatus,
    pub client_type: Option<ClientType>,
    pub adviser_id: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub bookmark: Option<String>,
}

impl From<Client> for ClientSummary {
    fn from(client: Client) -> Self {
        Self {
            id: client.id,
            entity_name: client.entity_name,
            status: client.status,
            client_type: client.client_type,
            adviser_id: client.adviser_id,
            email: client.contact.email,
            phone: client.contact.phone_mobile.or(client.contact.phone_home),
            bookmark: client.bookmark,
        }
    }
}

/// Client search filters
#[derive(Debug, Clone, Default)]
pub struct ClientFilter {
    pub query: Option<String>,
    pub status: Option<EntityStatus>,
    pub client_type: Option<ClientType>,
    pub adviser_id: Option<String>,
    pub include_archived: bool,
    pub include_prospects: bool,
}

impl ClientFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn with_status(mut self, status: EntityStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn with_adviser(mut self, adviser_id: impl Into<String>) -> Self {
        self.adviser_id = Some(adviser_id.into());
        self
    }

    pub fn include_archived(mut self) -> Self {
        self.include_archived = true;
        self
    }

    pub fn include_prospects(mut self) -> Self {
        self.include_prospects = true;
        self
    }
}

/// Create client request
#[derive(Debug, Clone, Serialize)]
pub struct CreateClientRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub adviser_id: Option<String>,
}

/// Update client request
#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateClientRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EntityStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adviser_id: Option<String>,
}
