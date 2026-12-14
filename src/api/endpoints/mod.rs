//! API endpoint implementations

mod clients;
mod documents;
mod insurance;
mod portfolios;
mod risk_profiles;
mod superannuation;

pub use clients::ClientsEndpoint;
pub use documents::DocumentsEndpoint;
pub use insurance::InsuranceEndpoint;
pub use portfolios::PortfoliosEndpoint;
pub use risk_profiles::RiskProfilesEndpoint;
pub use superannuation::SuperannuationEndpoint;
