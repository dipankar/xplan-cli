//! Superannuation (pension) models

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::common::*;

/// Superannuation fund entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuperannuationFund {
    /// Unique identifier
    pub id: String,

    /// Fund name
    pub name: String,

    /// Owner client ID
    pub client_id: String,

    /// Fund type
    pub fund_type: SuperFundType,

    /// ABN of the fund
    pub abn: Option<String>,

    /// USI (Unique Superannuation Identifier)
    pub usi: Option<String>,

    /// Member number
    pub member_number: Option<String>,

    /// Total balance
    pub balance: Money,

    /// Taxed component
    pub taxed_component: Option<Money>,

    /// Untaxed component
    pub untaxed_component: Option<Money>,

    /// Tax-free component
    pub tax_free_component: Option<Money>,

    /// Preservation status
    pub preservation_status: PreservationStatus,

    /// Investment options
    #[serde(default)]
    pub investment_options: Vec<InvestmentOption>,

    /// Insurance within super
    #[serde(default)]
    pub insurance: Vec<SuperInsurance>,

    /// Status
    pub status: EntityStatus,

    /// Audit info
    #[serde(default)]
    pub audit: AuditInfo,

    /// Bookmark
    pub bookmark: Option<String>,
}

/// Super fund type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SuperFundType {
    Accumulation,
    Pension,
    Smsf,
    Defined,
    Wrap,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for SuperFundType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SuperFundType::Accumulation => write!(f, "Accumulation"),
            SuperFundType::Pension => write!(f, "Pension"),
            SuperFundType::Smsf => write!(f, "SMSF"),
            SuperFundType::Defined => write!(f, "Defined Benefit"),
            SuperFundType::Wrap => write!(f, "Wrap"),
            SuperFundType::Other => write!(f, "Other"),
        }
    }
}

/// Preservation status
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PreservationStatus {
    #[default]
    Preserved,
    Restricted,
    Unrestricted,
}

impl std::fmt::Display for PreservationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PreservationStatus::Preserved => write!(f, "Preserved"),
            PreservationStatus::Restricted => write!(f, "Restricted Non-Preserved"),
            PreservationStatus::Unrestricted => write!(f, "Unrestricted Non-Preserved"),
        }
    }
}

/// Investment option within super
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentOption {
    pub id: String,
    pub name: String,
    pub balance: Money,
    pub weight: Percentage,
    pub risk_level: Option<String>,
}

/// Insurance within super
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuperInsurance {
    pub id: String,
    pub insurance_type: String,
    pub sum_insured: Money,
    pub premium: Money,
    pub premium_frequency: PremiumFrequency,
}

use super::insurance::PremiumFrequency;

/// Contribution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contribution {
    pub id: String,
    pub fund_id: String,
    pub contribution_type: ContributionType,
    pub amount: Money,
    pub date: NaiveDate,
    pub financial_year: String,
    pub employer_name: Option<String>,
    pub description: Option<String>,
}

/// Contribution type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ContributionType {
    EmployerSg,
    SalarySacrifice,
    Personal,
    Spouse,
    Government,
    Rollover,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for ContributionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContributionType::EmployerSg => write!(f, "Employer SG"),
            ContributionType::SalarySacrifice => write!(f, "Salary Sacrifice"),
            ContributionType::Personal => write!(f, "Personal"),
            ContributionType::Spouse => write!(f, "Spouse"),
            ContributionType::Government => write!(f, "Government Co-contribution"),
            ContributionType::Rollover => write!(f, "Rollover"),
            ContributionType::Other => write!(f, "Other"),
        }
    }
}

/// Super fund summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuperannuationSummary {
    pub id: String,
    pub name: String,
    pub client_id: String,
    pub fund_type: SuperFundType,
    pub balance: Money,
    pub status: EntityStatus,
    pub bookmark: Option<String>,
}

impl From<SuperannuationFund> for SuperannuationSummary {
    fn from(fund: SuperannuationFund) -> Self {
        Self {
            id: fund.id,
            name: fund.name,
            client_id: fund.client_id,
            fund_type: fund.fund_type,
            balance: fund.balance,
            status: fund.status,
            bookmark: fund.bookmark,
        }
    }
}

/// Contribution caps and limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributionCaps {
    pub financial_year: String,
    pub concessional_cap: Money,
    pub non_concessional_cap: Money,
    pub concessional_used: Money,
    pub non_concessional_used: Money,
    pub concessional_remaining: Money,
    pub non_concessional_remaining: Money,
    pub bring_forward_available: bool,
    pub bring_forward_amount: Option<Money>,
}
