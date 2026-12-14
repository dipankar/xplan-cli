//! Superannuation API endpoint

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::ApiError;

/// Superannuation endpoint
pub struct SuperannuationEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> SuperannuationEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// List super funds for a client
    pub async fn list_for_client(
        &self,
        client_id: &str,
    ) -> Result<Vec<SuperannuationSummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.superannuation().list_for_client(client_id));
        }

        let request = self
            .client
            .get(&format!("entity/client-v4/{}/superannuation", client_id))
            .await?;
        let response = self.client.execute(request).await?;
        let data: Vec<SuperannuationSummary> = response.json().await?;
        Ok(data)
    }

    /// Get a single super fund by ID
    pub async fn get(&self, id: &str) -> Result<SuperannuationFund, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock
                .superannuation()
                .get(id)
                .ok_or_else(|| ApiError::NotFound(format!("Fund {} not found", id)));
        }

        let request = self.client.get(&format!("superannuation/{}", id)).await?;
        let response = self.client.execute(request).await?;
        let fund: SuperannuationFund = response.json().await?;
        Ok(fund)
    }

    /// Get contributions for a fund
    pub async fn contributions(
        &self,
        fund_id: &str,
        financial_year: Option<&str>,
    ) -> Result<Vec<Contribution>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.superannuation().contributions(fund_id));
        }

        let mut request = self
            .client
            .get(&format!("superannuation/{}/contributions", fund_id))
            .await?;

        if let Some(year) = financial_year {
            request = request.query(&[("financial_year", year)]);
        }

        let response = self.client.execute(request).await?;
        let contributions: Vec<Contribution> = response.json().await?;
        Ok(contributions)
    }

    /// Get contribution caps for a client
    pub async fn contribution_caps(
        &self,
        client_id: &str,
        financial_year: Option<&str>,
    ) -> Result<ContributionCaps, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.superannuation().contribution_caps(client_id));
        }

        let mut request = self
            .client
            .get(&format!("entity/client-v4/{}/contribution-caps", client_id))
            .await?;

        if let Some(year) = financial_year {
            request = request.query(&[("financial_year", year)]);
        }

        let response = self.client.execute(request).await?;
        let caps: ContributionCaps = response.json().await?;
        Ok(caps)
    }

    /// Get investment options for a fund
    pub async fn investment_options(
        &self,
        fund_id: &str,
    ) -> Result<Vec<InvestmentOption>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.superannuation().investment_options(fund_id));
        }

        let request = self
            .client
            .get(&format!("superannuation/{}/investment-options", fund_id))
            .await?;
        let response = self.client.execute(request).await?;
        let options: Vec<InvestmentOption> = response.json().await?;
        Ok(options)
    }
}
