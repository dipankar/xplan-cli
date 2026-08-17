//! Portfolio entity models

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::common::*;

/// Portfolio entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Portfolio {
    /// Unique identifier
    pub id: String,

    /// Portfolio name
    pub name: String,

    /// Owner client ID
    pub client_id: String,

    /// Portfolio type
    pub portfolio_type: PortfolioType,

    /// Total value
    pub total_value: Money,

    /// Holdings
    #[serde(default)]
    pub holdings: Vec<Holding>,

    /// Asset allocation
    #[serde(default)]
    pub asset_allocation: Vec<AssetAllocation>,

    /// Performance data
    pub performance: Option<PortfolioPerformance>,

    /// Status
    #[serde(default)]
    pub status: EntityStatus,

    /// Audit info
    #[serde(default)]
    pub audit: AuditInfo,

    /// Bookmark for pagination
    pub bookmark: Option<String>,
}

/// Portfolio type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PortfolioType {
    Investment,
    Superannuation,
    Pension,
    Wrap,
    Platform,
    Direct,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for PortfolioType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PortfolioType::Investment => write!(f, "Investment"),
            PortfolioType::Superannuation => write!(f, "Superannuation"),
            PortfolioType::Pension => write!(f, "Pension"),
            PortfolioType::Wrap => write!(f, "Wrap"),
            PortfolioType::Platform => write!(f, "Platform"),
            PortfolioType::Direct => write!(f, "Direct"),
            PortfolioType::Other => write!(f, "Other"),
        }
    }
}

/// Individual holding in a portfolio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Holding {
    /// Holding ID
    pub id: String,

    /// Security/asset name
    pub name: String,

    /// Security code (e.g., ASX code)
    pub code: Option<String>,

    /// Asset class
    pub asset_class: AssetClass,

    /// Number of units
    pub units: f64,

    /// Current unit price
    pub unit_price: Money,

    /// Current market value
    pub market_value: Money,

    /// Cost base
    pub cost_base: Option<Money>,

    /// Unrealized gain/loss
    pub unrealized_gain: Option<Money>,

    /// Weight in portfolio
    pub weight: Percentage,

    /// Last price date
    pub price_date: Option<NaiveDate>,
}

/// Asset class
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AssetClass {
    AustralianEquities,
    InternationalEquities,
    FixedInterest,
    Property,
    Cash,
    Alternatives,
    Infrastructure,
    Commodities,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for AssetClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssetClass::AustralianEquities => write!(f, "Australian Equities"),
            AssetClass::InternationalEquities => write!(f, "International Equities"),
            AssetClass::FixedInterest => write!(f, "Fixed Interest"),
            AssetClass::Property => write!(f, "Property"),
            AssetClass::Cash => write!(f, "Cash"),
            AssetClass::Alternatives => write!(f, "Alternatives"),
            AssetClass::Infrastructure => write!(f, "Infrastructure"),
            AssetClass::Commodities => write!(f, "Commodities"),
            AssetClass::Other => write!(f, "Other"),
        }
    }
}

/// Asset allocation entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetAllocation {
    pub asset_class: AssetClass,
    pub current_weight: Percentage,
    pub target_weight: Option<Percentage>,
    pub value: Money,
}

/// Portfolio performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioPerformance {
    /// Return for current period
    pub period_return: Option<Percentage>,

    /// 1-year return
    pub return_1y: Option<Percentage>,

    /// 3-year return (annualized)
    pub return_3y: Option<Percentage>,

    /// 5-year return (annualized)
    pub return_5y: Option<Percentage>,

    /// Since inception return (annualized)
    pub return_inception: Option<Percentage>,

    /// As of date
    pub as_of_date: Option<NaiveDate>,
}

/// Portfolio summary for list views
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioSummary {
    pub id: String,
    pub name: String,
    pub client_id: String,
    pub portfolio_type: PortfolioType,
    pub total_value: Money,
    pub return_1y: Option<Percentage>,
    pub bookmark: Option<String>,
}

impl From<Portfolio> for PortfolioSummary {
    fn from(portfolio: Portfolio) -> Self {
        Self {
            id: portfolio.id,
            name: portfolio.name,
            client_id: portfolio.client_id,
            portfolio_type: portfolio.portfolio_type,
            total_value: portfolio.total_value,
            return_1y: portfolio.performance.and_then(|p| p.return_1y),
            bookmark: portfolio.bookmark,
        }
    }
}

/// Transaction in a portfolio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub portfolio_id: String,
    pub transaction_type: TransactionType,
    pub security_name: Option<String>,
    pub security_code: Option<String>,
    pub units: Option<f64>,
    pub price: Option<Money>,
    pub amount: Money,
    pub transaction_date: NaiveDate,
    pub settlement_date: Option<NaiveDate>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Buy,
    Sell,
    Dividend,
    Interest,
    Fee,
    Transfer,
    Contribution,
    Withdrawal,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for TransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionType::Buy => write!(f, "Buy"),
            TransactionType::Sell => write!(f, "Sell"),
            TransactionType::Dividend => write!(f, "Dividend"),
            TransactionType::Interest => write!(f, "Interest"),
            TransactionType::Fee => write!(f, "Fee"),
            TransactionType::Transfer => write!(f, "Transfer"),
            TransactionType::Contribution => write!(f, "Contribution"),
            TransactionType::Withdrawal => write!(f, "Withdrawal"),
            TransactionType::Other => write!(f, "Other"),
        }
    }
}
