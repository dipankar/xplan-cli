//! Portfolios API endpoint

use chrono::NaiveDate;

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::{ApiError, Pagination};

/// Portfolios endpoint
pub struct PortfoliosEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> PortfoliosEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// List portfolios for a client
    pub async fn list_for_client(
        &self,
        client_id: &str,
    ) -> Result<Vec<PortfolioSummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.portfolios().list_for_client(client_id));
        }

        let request = self
            .client
            .get(&format!("entity/client-v4/{}/portfolios", client_id))
            .await?;
        let response = self.client.execute(request).await?;
        let data: Vec<PortfolioSummary> = response.json().await?;
        Ok(data)
    }

    /// Get a single portfolio by ID
    pub async fn get(&self, id: &str) -> Result<Portfolio, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock
                .portfolios()
                .get(id)
                .ok_or_else(|| ApiError::NotFound(format!("Portfolio {} not found", id)));
        }

        let request = self.client.get(&format!("portfolio/{}", id)).await?;
        let response = self.client.execute(request).await?;
        let portfolio: Portfolio = response.json().await?;
        Ok(portfolio)
    }

    /// Get holdings for a portfolio
    pub async fn holdings(
        &self,
        id: &str,
        as_of_date: Option<NaiveDate>,
    ) -> Result<Vec<Holding>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.portfolios().holdings(id));
        }

        let mut request = self
            .client
            .get(&format!("portfolio/{}/holdings", id))
            .await?;

        if let Some(date) = as_of_date {
            request = request.query(&[("as_of_date", date.to_string())]);
        }

        let response = self.client.execute(request).await?;
        let holdings: Vec<Holding> = response.json().await?;
        Ok(holdings)
    }

    /// Get transactions for a portfolio
    pub async fn transactions(
        &self,
        id: &str,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        pagination: Option<Pagination>,
    ) -> Result<Vec<Transaction>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.portfolios().transactions(id));
        }

        let mut request = self
            .client
            .get(&format!("portfolio/{}/transactions", id))
            .await?;

        if let Some(start) = start_date {
            request = request.query(&[("start_date", start.to_string())]);
        }
        if let Some(end) = end_date {
            request = request.query(&[("end_date", end.to_string())]);
        }
        if let Some(p) = pagination {
            if let Some(limit) = p.limit {
                request = request.query(&[("limit", limit.to_string())]);
            }
        }

        let response = self.client.execute(request).await?;
        let transactions: Vec<Transaction> = response.json().await?;
        Ok(transactions)
    }

    /// Get portfolio performance
    pub async fn performance(
        &self,
        id: &str,
        period: Option<&str>,
    ) -> Result<PortfolioPerformance, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock.portfolios().performance(id).ok_or_else(|| {
                ApiError::NotFound(format!("Performance data not found for {}", id))
            });
        }

        let mut request = self
            .client
            .get(&format!("portfolio/{}/performance", id))
            .await?;

        if let Some(p) = period {
            request = request.query(&[("period", p)]);
        }

        let response = self.client.execute(request).await?;
        let performance: PortfolioPerformance = response.json().await?;
        Ok(performance)
    }
}
