//! Clients API endpoint

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::{ApiError, Pagination};

/// Clients endpoint
pub struct ClientsEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> ClientsEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// List all clients
    pub async fn list(
        &self,
        pagination: Option<Pagination>,
    ) -> Result<Vec<ClientSummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.clients().list());
        }

        let mut request = self.client.get("entity/client-v4").await?;

        if let Some(p) = pagination {
            if let Some(limit) = p.limit {
                request = request.query(&[("limit", limit.to_string())]);
            }
            if let Some(bookmark) = p.bookmark {
                request = request.query(&[("bookmark", bookmark)]);
            }
        }

        let response = self.client.execute(request).await?;
        let data: Vec<ClientSummary> = response.json().await?;
        Ok(data)
    }

    /// Get a single client by ID
    pub async fn get(&self, id: &str) -> Result<Client, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock
                .clients()
                .get(id)
                .ok_or_else(|| ApiError::NotFound(format!("Client {} not found", id)));
        }

        let request = self.client.get(&format!("entity/client-v4/{}", id)).await?;
        let response = self.client.execute(request).await?;
        let client: Client = response.json().await?;
        Ok(client)
    }

    /// Search clients
    pub async fn search(&self, filter: ClientFilter) -> Result<Vec<ClientSummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.clients().search(&filter));
        }

        let mut request = self.client.get("entity/client-v4/search").await?;

        if let Some(query) = &filter.query {
            request = request.query(&[("q", query)]);
        }
        if let Some(status) = &filter.status {
            request = request.query(&[("status", format!("{:?}", status).to_lowercase())]);
        }
        if let Some(adviser_id) = &filter.adviser_id {
            request = request.query(&[("adviser_id", adviser_id)]);
        }
        if filter.include_archived {
            request = request.query(&[("include_archived", "true")]);
        }
        if filter.include_prospects {
            request = request.query(&[("include_prospects", "true")]);
        }

        let response = self.client.execute(request).await?;
        let data: Vec<ClientSummary> = response.json().await?;
        Ok(data)
    }

    /// Create a new client
    pub async fn create(&self, req: CreateClientRequest) -> Result<Client, ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Create not supported in mock mode".into()));
        }

        let request = self.client.post("entity/client-v4").await?.json(&req);
        let response = self.client.execute(request).await?;
        let client: Client = response.json().await?;
        Ok(client)
    }

    /// Update a client
    pub async fn update(&self, id: &str, req: UpdateClientRequest) -> Result<Client, ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Update not supported in mock mode".into()));
        }

        let request = self
            .client
            .patch(&format!("entity/client-v4/{}", id))
            .await?
            .json(&req);
        let response = self.client.execute(request).await?;
        let client: Client = response.json().await?;
        Ok(client)
    }
}
