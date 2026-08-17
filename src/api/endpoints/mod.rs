//! API endpoint implementations

mod clients;
mod portfolios;
mod insurance;
mod superannuation;
mod risk_profiles;
mod documents;

pub use clients::ClientsEndpoint;
pub use portfolios::PortfoliosEndpoint;
pub use insurance::InsuranceEndpoint;
pub use superannuation::SuperannuationEndpoint;
pub use risk_profiles::RiskProfilesEndpoint;
pub use documents::DocumentsEndpoint;
