//! Insurance policy models

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::common::*;

/// Insurance policy entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsurancePolicy {
    /// Unique identifier
    pub id: String,

    /// Policy number
    pub policy_number: Option<String>,

    /// Owner client ID
    pub client_id: String,

    /// Policy type
    pub policy_type: InsurancePolicyType,

    /// Insurance provider
    pub provider: Option<String>,

    /// Product name
    pub product_name: Option<String>,

    /// Sum insured
    pub sum_insured: Money,

    /// Premium amount
    pub premium: Money,

    /// Premium frequency
    pub premium_frequency: PremiumFrequency,

    /// Policy start date
    pub start_date: Option<NaiveDate>,

    /// Policy end/expiry date
    pub expiry_date: Option<NaiveDate>,

    /// Status
    pub status: InsurancePolicyStatus,

    /// Beneficiaries
    #[serde(default)]
    pub beneficiaries: Vec<Beneficiary>,

    /// Notes
    pub notes: Option<String>,

    /// Audit info
    #[serde(default)]
    pub audit: AuditInfo,

    /// Bookmark
    pub bookmark: Option<String>,
}

/// Insurance policy types
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum InsurancePolicyType {
    Life,
    Tpd,
    Income,
    Trauma,
    ChildCover,
    BuySell,
    KeyPerson,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for InsurancePolicyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InsurancePolicyType::Life => write!(f, "Life"),
            InsurancePolicyType::Tpd => write!(f, "TPD"),
            InsurancePolicyType::Income => write!(f, "Income Protection"),
            InsurancePolicyType::Trauma => write!(f, "Trauma"),
            InsurancePolicyType::ChildCover => write!(f, "Child Cover"),
            InsurancePolicyType::BuySell => write!(f, "Buy/Sell"),
            InsurancePolicyType::KeyPerson => write!(f, "Key Person"),
            InsurancePolicyType::Other => write!(f, "Other"),
        }
    }
}

/// Premium payment frequency
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PremiumFrequency {
    #[default]
    Annual,
    SemiAnnual,
    Quarterly,
    Monthly,
    Fortnightly,
    Weekly,
}

impl std::fmt::Display for PremiumFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PremiumFrequency::Annual => write!(f, "Annual"),
            PremiumFrequency::SemiAnnual => write!(f, "Semi-Annual"),
            PremiumFrequency::Quarterly => write!(f, "Quarterly"),
            PremiumFrequency::Monthly => write!(f, "Monthly"),
            PremiumFrequency::Fortnightly => write!(f, "Fortnightly"),
            PremiumFrequency::Weekly => write!(f, "Weekly"),
        }
    }
}

/// Insurance policy status
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InsurancePolicyStatus {
    #[default]
    Active,
    Lapsed,
    Cancelled,
    Claimed,
    Pending,
    Expired,
}

impl std::fmt::Display for InsurancePolicyStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InsurancePolicyStatus::Active => write!(f, "Active"),
            InsurancePolicyStatus::Lapsed => write!(f, "Lapsed"),
            InsurancePolicyStatus::Cancelled => write!(f, "Cancelled"),
            InsurancePolicyStatus::Claimed => write!(f, "Claimed"),
            InsurancePolicyStatus::Pending => write!(f, "Pending"),
            InsurancePolicyStatus::Expired => write!(f, "Expired"),
        }
    }
}

/// Beneficiary of insurance policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beneficiary {
    pub name: String,
    pub relationship: Option<String>,
    pub percentage: Percentage,
    pub is_binding: bool,
}

/// Insurance policy summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsurancePolicySummary {
    pub id: String,
    pub client_id: String,
    pub policy_type: InsurancePolicyType,
    pub provider: Option<String>,
    pub sum_insured: Money,
    pub premium: Money,
    pub status: InsurancePolicyStatus,
    pub bookmark: Option<String>,
}

impl From<InsurancePolicy> for InsurancePolicySummary {
    fn from(policy: InsurancePolicy) -> Self {
        Self {
            id: policy.id,
            client_id: policy.client_id,
            policy_type: policy.policy_type,
            provider: policy.provider,
            sum_insured: policy.sum_insured,
            premium: policy.premium,
            status: policy.status,
            bookmark: policy.bookmark,
        }
    }
}

/// Insurance coverage summary for a client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsuranceCoverage {
    pub client_id: String,
    pub total_life_cover: Money,
    pub total_tpd_cover: Money,
    pub total_income_cover: Money,
    pub total_trauma_cover: Money,
    pub total_annual_premium: Money,
    pub policies: Vec<InsurancePolicySummary>,
}
