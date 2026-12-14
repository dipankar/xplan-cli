//! Risk profiles API endpoint

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::ApiError;

/// Risk profiles endpoint
pub struct RiskProfilesEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> RiskProfilesEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// Get risk profile for a client
    pub async fn get(&self, client_id: &str) -> Result<RiskProfile, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock.risk_profiles().get(client_id).ok_or_else(|| {
                ApiError::NotFound(format!("Risk profile not found for {}", client_id))
            });
        }

        let request = self
            .client
            .get(&format!("entity/client-v4/{}/risk-profile", client_id))
            .await?;
        let response = self.client.execute(request).await?;
        let profile: RiskProfile = response.json().await?;
        Ok(profile)
    }

    /// Update risk profile for a client
    pub async fn update(
        &self,
        client_id: &str,
        req: UpdateRiskProfileRequest,
    ) -> Result<RiskProfile, ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Update not supported in mock mode".into()));
        }

        let request = self
            .client
            .patch(&format!("entity/client-v4/{}/risk-profile", client_id))
            .await?
            .json(&req);
        let response = self.client.execute(request).await?;
        let profile: RiskProfile = response.json().await?;
        Ok(profile)
    }

    /// Get risk profile for a joint/group
    pub async fn get_joint(
        &self,
        client_id: &str,
        partner_id: &str,
    ) -> Result<RiskProfile, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            // For mock, just return client's profile
            return mock.risk_profiles().get(client_id).ok_or_else(|| {
                ApiError::NotFound(format!(
                    "Risk profile not found for joint {}/{}",
                    client_id, partner_id
                ))
            });
        }

        let request = self
            .client
            .get(&format!(
                "entity/client-v4/{}/joint/{}/risk-profile",
                client_id, partner_id
            ))
            .await?;
        let response = self.client.execute(request).await?;
        let profile: RiskProfile = response.json().await?;
        Ok(profile)
    }

    /// Get site-wide risk profile options
    pub async fn list_options(&self) -> Result<Vec<RiskProfileLevel>, ApiError> {
        // Return all available risk profile levels
        Ok(vec![
            RiskProfileLevel::Defensive,
            RiskProfileLevel::Conservative,
            RiskProfileLevel::Moderate,
            RiskProfileLevel::Balanced,
            RiskProfileLevel::Growth,
            RiskProfileLevel::HighGrowth,
            RiskProfileLevel::Aggressive,
        ])
    }
}
