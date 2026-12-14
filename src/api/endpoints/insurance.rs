//! Insurance API endpoint

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::ApiError;

/// Insurance endpoint
pub struct InsuranceEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> InsuranceEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// List insurance policies for a client
    pub async fn list_for_client(
        &self,
        client_id: &str,
    ) -> Result<Vec<InsurancePolicySummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.insurance().list_for_client(client_id));
        }

        let request = self
            .client
            .get(&format!("entity/client-v4/{}/insurance", client_id))
            .await?;
        let response = self.client.execute(request).await?;
        let data: Vec<InsurancePolicySummary> = response.json().await?;
        Ok(data)
    }

    /// Get a single insurance policy by ID
    pub async fn get(&self, id: &str) -> Result<InsurancePolicy, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock
                .insurance()
                .get(id)
                .ok_or_else(|| ApiError::NotFound(format!("Policy {} not found", id)));
        }

        let request = self.client.get(&format!("insurance/{}", id)).await?;
        let response = self.client.execute(request).await?;
        let policy: InsurancePolicy = response.json().await?;
        Ok(policy)
    }

    /// Get insurance coverage summary for a client
    pub async fn coverage(&self, client_id: &str) -> Result<InsuranceCoverage, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.insurance().coverage(client_id));
        }

        let request = self
            .client
            .get(&format!(
                "entity/client-v4/{}/insurance/coverage",
                client_id
            ))
            .await?;
        let response = self.client.execute(request).await?;
        let coverage: InsuranceCoverage = response.json().await?;
        Ok(coverage)
    }

    /// List policies by type
    pub async fn list_by_type(
        &self,
        policy_type: InsurancePolicyType,
    ) -> Result<Vec<InsurancePolicySummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.insurance().list_by_type(policy_type));
        }

        let type_str = format!("{:?}", policy_type).to_lowercase();
        let request = self
            .client
            .get(&format!("insurance?type={}", type_str))
            .await?;
        let response = self.client.execute(request).await?;
        let data: Vec<InsurancePolicySummary> = response.json().await?;
        Ok(data)
    }
}
