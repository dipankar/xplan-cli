//! Risk profile models

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::common::*;

/// Risk profile entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskProfile {
    /// Client ID
    pub client_id: String,

    /// Risk profile level
    pub profile: RiskProfileLevel,

    /// Previous risk profile (if changed)
    pub previous_profile: Option<RiskProfileLevel>,

    /// Assessment date
    pub assessment_date: Option<NaiveDate>,

    /// Next review date
    pub review_date: Option<NaiveDate>,

    /// Assessment method
    pub assessment_method: Option<String>,

    /// Score from questionnaire (if applicable)
    pub questionnaire_score: Option<u32>,

    /// Investment time horizon in years
    pub time_horizon: Option<u32>,

    /// Risk capacity score
    pub capacity_score: Option<u32>,

    /// Risk tolerance score
    pub tolerance_score: Option<u32>,

    /// Notes
    pub notes: Option<String>,

    /// Who assessed the profile
    pub assessed_by: Option<String>,

    /// Client acknowledged the profile
    pub client_acknowledged: bool,

    /// Acknowledgement date
    pub acknowledgement_date: Option<DateTime<Utc>>,

    /// Audit info
    #[serde(default)]
    pub audit: AuditInfo,
}

/// Risk profile levels
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum RiskProfileLevel {
    Defensive,
    Conservative,
    Moderate,
    Balanced,
    Growth,
    HighGrowth,
    Aggressive,
}

impl std::fmt::Display for RiskProfileLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskProfileLevel::Defensive => write!(f, "Defensive"),
            RiskProfileLevel::Conservative => write!(f, "Conservative"),
            RiskProfileLevel::Moderate => write!(f, "Moderate"),
            RiskProfileLevel::Balanced => write!(f, "Balanced"),
            RiskProfileLevel::Growth => write!(f, "Growth"),
            RiskProfileLevel::HighGrowth => write!(f, "High Growth"),
            RiskProfileLevel::Aggressive => write!(f, "Aggressive"),
        }
    }
}

impl RiskProfileLevel {
    /// Get typical asset allocation for this risk profile
    pub fn typical_allocation(&self) -> RiskProfileAllocation {
        match self {
            RiskProfileLevel::Defensive => RiskProfileAllocation {
                growth_assets: Percentage::new(15.0),
                defensive_assets: Percentage::new(85.0),
            },
            RiskProfileLevel::Conservative => RiskProfileAllocation {
                growth_assets: Percentage::new(30.0),
                defensive_assets: Percentage::new(70.0),
            },
            RiskProfileLevel::Moderate => RiskProfileAllocation {
                growth_assets: Percentage::new(50.0),
                defensive_assets: Percentage::new(50.0),
            },
            RiskProfileLevel::Balanced => RiskProfileAllocation {
                growth_assets: Percentage::new(60.0),
                defensive_assets: Percentage::new(40.0),
            },
            RiskProfileLevel::Growth => RiskProfileAllocation {
                growth_assets: Percentage::new(75.0),
                defensive_assets: Percentage::new(25.0),
            },
            RiskProfileLevel::HighGrowth => RiskProfileAllocation {
                growth_assets: Percentage::new(85.0),
                defensive_assets: Percentage::new(15.0),
            },
            RiskProfileLevel::Aggressive => RiskProfileAllocation {
                growth_assets: Percentage::new(95.0),
                defensive_assets: Percentage::new(5.0),
            },
        }
    }

    /// Parse from string (case-insensitive)
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "defensive" | "very conservative" => Some(Self::Defensive),
            "conservative" | "cautious" => Some(Self::Conservative),
            "moderate" | "moderately conservative" => Some(Self::Moderate),
            "balanced" => Some(Self::Balanced),
            "growth" | "moderately aggressive" => Some(Self::Growth),
            "high growth" | "high-growth" | "highgrowth" => Some(Self::HighGrowth),
            "aggressive" | "very aggressive" => Some(Self::Aggressive),
            _ => None,
        }
    }
}

/// Asset allocation for a risk profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskProfileAllocation {
    pub growth_assets: Percentage,
    pub defensive_assets: Percentage,
}

/// Update risk profile request
#[derive(Debug, Clone, Serialize)]
pub struct UpdateRiskProfileRequest {
    pub profile: RiskProfileLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_horizon: Option<u32>,
}

/// Risk profile summary for joint/group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskProfileSummary {
    pub client_id: String,
    pub client_name: String,
    pub profile: RiskProfileLevel,
    pub assessment_date: Option<NaiveDate>,
    pub review_due: bool,
}
