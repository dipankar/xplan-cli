//! Document models

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::common::*;

/// Document entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    /// Unique identifier
    pub id: String,

    /// Document part ID (for attachments)
    pub doc_part_id: Option<String>,

    /// Associated client ID
    pub client_id: String,

    /// Document name/title
    pub name: String,

    /// Document type
    pub document_type: DocumentType,

    /// File name
    pub file_name: Option<String>,

    /// MIME type
    pub mime_type: Option<String>,

    /// File size in bytes
    pub file_size: Option<u64>,

    /// Description/notes
    pub description: Option<String>,

    /// Category
    pub category: Option<String>,

    /// Tags
    #[serde(default)]
    pub tags: Vec<String>,

    /// Is this document signed
    pub is_signed: bool,

    /// Signature date
    pub signed_date: Option<DateTime<Utc>>,

    /// Audit info
    #[serde(default)]
    pub audit: AuditInfo,

    /// Bookmark
    pub bookmark: Option<String>,
}

/// Document types
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DocumentType {
    Soa,
    Fsg,
    Rop,
    Invoice,
    ClientAgreement,
    IdVerification,
    BankStatement,
    TaxReturn,
    PaySlip,
    InsurancePolicy,
    SuperStatement,
    WillEstate,
    PowerOfAttorney,
    Correspondence,
    Meeting,
    FileNote,
    #[serde(other)]
    Other,
}

impl std::fmt::Display for DocumentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocumentType::Soa => write!(f, "Statement of Advice"),
            DocumentType::Fsg => write!(f, "Financial Services Guide"),
            DocumentType::Rop => write!(f, "Record of Advice"),
            DocumentType::Invoice => write!(f, "Invoice"),
            DocumentType::ClientAgreement => write!(f, "Client Agreement"),
            DocumentType::IdVerification => write!(f, "ID Verification"),
            DocumentType::BankStatement => write!(f, "Bank Statement"),
            DocumentType::TaxReturn => write!(f, "Tax Return"),
            DocumentType::PaySlip => write!(f, "Pay Slip"),
            DocumentType::InsurancePolicy => write!(f, "Insurance Policy"),
            DocumentType::SuperStatement => write!(f, "Super Statement"),
            DocumentType::WillEstate => write!(f, "Will/Estate"),
            DocumentType::PowerOfAttorney => write!(f, "Power of Attorney"),
            DocumentType::Correspondence => write!(f, "Correspondence"),
            DocumentType::Meeting => write!(f, "Meeting Notes"),
            DocumentType::FileNote => write!(f, "File Note"),
            DocumentType::Other => write!(f, "Other"),
        }
    }
}

impl DocumentType {
    /// Parse from string (case-insensitive)
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "soa" | "statement of advice" => Some(Self::Soa),
            "fsg" | "financial services guide" => Some(Self::Fsg),
            "rop" | "roa" | "record of advice" => Some(Self::Rop),
            "invoice" => Some(Self::Invoice),
            "agreement" | "client agreement" => Some(Self::ClientAgreement),
            "id" | "identification" | "id verification" => Some(Self::IdVerification),
            "bank" | "bank statement" => Some(Self::BankStatement),
            "tax" | "tax return" => Some(Self::TaxReturn),
            "pay" | "payslip" | "pay slip" => Some(Self::PaySlip),
            "insurance" | "insurance policy" => Some(Self::InsurancePolicy),
            "super" | "super statement" | "superannuation" => Some(Self::SuperStatement),
            "will" | "estate" | "will/estate" => Some(Self::WillEstate),
            "poa" | "power of attorney" => Some(Self::PowerOfAttorney),
            "correspondence" | "letter" | "email" => Some(Self::Correspondence),
            "meeting" | "meeting notes" => Some(Self::Meeting),
            "note" | "file note" => Some(Self::FileNote),
            _ => Some(Self::Other),
        }
    }
}

/// Document summary for list views
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSummary {
    pub id: String,
    pub client_id: String,
    pub name: String,
    pub document_type: DocumentType,
    pub file_name: Option<String>,
    pub file_size: Option<u64>,
    pub created_at: Option<DateTime<Utc>>,
    pub bookmark: Option<String>,
}

impl From<Document> for DocumentSummary {
    fn from(doc: Document) -> Self {
        Self {
            id: doc.id,
            client_id: doc.client_id,
            name: doc.name,
            document_type: doc.document_type,
            file_name: doc.file_name,
            file_size: doc.file_size,
            created_at: doc.audit.created_at,
            bookmark: doc.bookmark,
        }
    }
}

/// Upload document request
#[derive(Debug, Clone)]
pub struct UploadDocumentRequest {
    pub client_id: String,
    pub name: String,
    pub document_type: DocumentType,
    pub file_path: std::path::PathBuf,
    pub description: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
}

/// Document filter
#[derive(Debug, Clone, Default)]
pub struct DocumentFilter {
    pub client_id: Option<String>,
    pub document_type: Option<DocumentType>,
    pub category: Option<String>,
    pub search: Option<String>,
}

impl DocumentFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_client(client_id: impl Into<String>) -> Self {
        Self {
            client_id: Some(client_id.into()),
            ..Default::default()
        }
    }

    pub fn with_type(mut self, doc_type: DocumentType) -> Self {
        self.document_type = Some(doc_type);
        self
    }
}

/// Document content (for downloads)
#[derive(Debug)]
pub struct DocumentContent {
    pub id: String,
    pub file_name: String,
    pub mime_type: String,
    pub data: Vec<u8>,
}
