//! Documents API endpoint

use crate::api::client::XplanClient;
use crate::api::models::*;
use crate::api::{ApiError, Pagination};

/// Documents endpoint
pub struct DocumentsEndpoint<'a> {
    client: &'a XplanClient,
}

impl<'a> DocumentsEndpoint<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// List documents for a client
    pub async fn list(
        &self,
        filter: DocumentFilter,
        pagination: Option<Pagination>,
    ) -> Result<Vec<DocumentSummary>, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return Ok(mock.documents().list(&filter));
        }

        let mut request = self.client.get("docnote").await?;

        if let Some(client_id) = &filter.client_id {
            request = request.query(&[("client_id", client_id)]);
        }
        if let Some(doc_type) = &filter.document_type {
            let type_str = format!("{:?}", doc_type).to_lowercase();
            request = request.query(&[("type", type_str)]);
        }
        if let Some(category) = &filter.category {
            request = request.query(&[("category", category)]);
        }
        if let Some(search) = &filter.search {
            request = request.query(&[("search", search)]);
        }
        if let Some(p) = pagination {
            if let Some(limit) = p.limit {
                request = request.query(&[("limit", limit.to_string())]);
            }
        }

        let response = self.client.execute(request).await?;
        let documents: Vec<DocumentSummary> = response.json().await?;
        Ok(documents)
    }

    /// Get a single document by ID
    pub async fn get(&self, id: &str) -> Result<Document, ApiError> {
        if let Some(mock) = self.client.mock_client() {
            return mock
                .documents()
                .get(id)
                .ok_or_else(|| ApiError::NotFound(format!("Document {} not found", id)));
        }

        let request = self.client.get(&format!("docnote/{}", id)).await?;
        let response = self.client.execute(request).await?;
        let document: Document = response.json().await?;
        Ok(document)
    }

    /// Download document content
    pub async fn download(&self, id: &str) -> Result<DocumentContent, ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Download not supported in mock mode".into()));
        }

        let request = self.client.get(&format!("docnote/{}/download", id)).await?;
        let response = self.client.execute(request).await?;

        let file_name = response
            .headers()
            .get("Content-Disposition")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| {
                v.split("filename=")
                    .nth(1)
                    .map(|s| s.trim_matches('"').to_string())
            })
            .unwrap_or_else(|| format!("{}.pdf", id));

        let mime_type = response
            .headers()
            .get("Content-Type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();

        let data = response.bytes().await?.to_vec();

        Ok(DocumentContent {
            id: id.to_string(),
            file_name,
            mime_type,
            data,
        })
    }

    /// Upload a document
    pub async fn upload(&self, req: UploadDocumentRequest) -> Result<Document, ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Upload not supported in mock mode".into()));
        }

        // Read file content
        let file_content = std::fs::read(&req.file_path)
            .map_err(|e| ApiError::Server(format!("Failed to read file: {}", e)))?;

        let file_name = req
            .file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document")
            .to_string();

        let mime_type = mime_guess::from_path(&req.file_path)
            .first_or_octet_stream()
            .to_string();

        // Create multipart form
        let file_part = reqwest::multipart::Part::bytes(file_content)
            .file_name(file_name)
            .mime_str(&mime_type)
            .map_err(|e| ApiError::Server(e.to_string()))?;

        let form = reqwest::multipart::Form::new()
            .text("client_id", req.client_id)
            .text("name", req.name)
            .text(
                "document_type",
                format!("{:?}", req.document_type).to_lowercase(),
            )
            .part("file", file_part);

        let form = if let Some(desc) = req.description {
            form.text("description", desc)
        } else {
            form
        };

        let form = if let Some(cat) = req.category {
            form.text("category", cat)
        } else {
            form
        };

        let request = self.client.post("docnote").await?.multipart(form);
        let response = self.client.execute(request).await?;
        let document: Document = response.json().await?;
        Ok(document)
    }

    /// Delete a document
    pub async fn delete(&self, id: &str) -> Result<(), ApiError> {
        if self.client.is_mock() {
            return Err(ApiError::Mock("Delete not supported in mock mode".into()));
        }

        let request = self.client.delete(&format!("docnote/{}", id)).await?;
        self.client.execute(request).await?;
        Ok(())
    }
}
