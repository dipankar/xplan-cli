//! Report generator

use anyhow::Result;
use chrono::Local;
use std::path::{Path, PathBuf};

use super::pdf::PdfGenerator;
use super::templates;
use crate::api::XplanClient;

/// Report types
#[derive(Debug, Clone)]
pub enum ReportType {
    /// Client summary report
    ClientSummary,

    /// Portfolio valuation report
    PortfolioValuation { as_of_date: Option<String> },

    /// Fee disclosure statement
    FeeDisclosure { period: String },

    /// Statement of Advice
    StatementOfAdvice { adviser_name: Option<String> },
}

/// Report output formats
#[derive(Debug, Clone, Copy)]
pub enum ReportFormat {
    Pdf,
    Csv,
    Json,
}

/// Report generator
pub struct ReportGenerator<'a> {
    client: &'a XplanClient,
}

impl<'a> ReportGenerator<'a> {
    pub fn new(client: &'a XplanClient) -> Self {
        Self { client }
    }

    /// Generate a report
    pub async fn generate(
        &self,
        report_type: ReportType,
        client_id: &str,
        format: ReportFormat,
        output_dir: &Path,
    ) -> Result<PathBuf> {
        // Fetch required data
        let client_data = self.client.clients().get(client_id).await?;

        let filename = self.generate_filename(&report_type, client_id, format);
        let output_path = output_dir.join(&filename);

        match format {
            ReportFormat::Pdf => {
                self.generate_pdf(&report_type, client_id, &client_data, &output_path)
                    .await?;
            }
            ReportFormat::Csv => {
                self.generate_csv(&report_type, client_id, &client_data, &output_path)
                    .await?;
            }
            ReportFormat::Json => {
                self.generate_json(&report_type, client_id, &client_data, &output_path)
                    .await?;
            }
        }

        Ok(output_path)
    }

    fn generate_filename(
        &self,
        report_type: &ReportType,
        client_id: &str,
        format: ReportFormat,
    ) -> String {
        let type_name = match report_type {
            ReportType::ClientSummary => "client_summary",
            ReportType::PortfolioValuation { .. } => "portfolio_valuation",
            ReportType::FeeDisclosure { .. } => "fee_disclosure",
            ReportType::StatementOfAdvice { .. } => "soa",
        };

        let ext = match format {
            ReportFormat::Pdf => "pdf",
            ReportFormat::Csv => "csv",
            ReportFormat::Json => "json",
        };

        let date = Local::now().format("%Y%m%d");

        format!("{}_{}_{}.{}", type_name, client_id, date, ext)
    }

    async fn generate_pdf(
        &self,
        report_type: &ReportType,
        client_id: &str,
        client_data: &crate::api::models::Client,
        output_path: &Path,
    ) -> Result<()> {
        let mut pdf = PdfGenerator::new();

        match report_type {
            ReportType::ClientSummary => {
                templates::client_summary::generate(&mut pdf, client_data, self.client).await?;
            }
            ReportType::PortfolioValuation { as_of_date } => {
                let portfolios = self.client.portfolios().list_for_client(client_id).await?;
                templates::portfolio_valuation::generate(
                    &mut pdf,
                    client_data,
                    &portfolios,
                    as_of_date.as_deref(),
                )
                .await?;
            }
            ReportType::FeeDisclosure { period } => {
                templates::fee_disclosure::generate(&mut pdf, client_data, period).await?;
            }
            ReportType::StatementOfAdvice { adviser_name } => {
                templates::soa::generate(
                    &mut pdf,
                    client_data,
                    adviser_name.as_deref(),
                    self.client,
                )
                .await?;
            }
        }

        pdf.save(output_path)?;
        Ok(())
    }

    async fn generate_csv(
        &self,
        report_type: &ReportType,
        client_id: &str,
        client_data: &crate::api::models::Client,
        output_path: &Path,
    ) -> Result<()> {
        let mut wtr = csv::Writer::from_path(output_path)?;

        match report_type {
            ReportType::ClientSummary => {
                wtr.write_record(&["Field", "Value"])?;
                wtr.write_record(&["ID", &client_data.id])?;
                wtr.write_record(&["Name", &client_data.entity_name])?;
                wtr.write_record(&["Status", &client_data.status.to_string()])?;
                if let Some(ref email) = client_data.contact.email {
                    wtr.write_record(&["Email", email])?;
                }
            }
            ReportType::PortfolioValuation { .. } => {
                let portfolios = self.client.portfolios().list_for_client(client_id).await?;
                wtr.write_record(&["Portfolio ID", "Name", "Type", "Value"])?;
                for p in portfolios {
                    wtr.write_record(&[
                        &p.id,
                        &p.name,
                        &p.portfolio_type.to_string(),
                        &p.total_value.to_string(),
                    ])?;
                }
            }
            ReportType::FeeDisclosure { .. } => {
                wtr.write_record(&["Fee Type", "Amount", "Frequency"])?;
                wtr.write_record(&["Advice Fee", "$2,200.00", "Annual"])?;
                wtr.write_record(&["Platform Fee", "0.20%", "Annual"])?;
            }
            ReportType::StatementOfAdvice { .. } => {
                wtr.write_record(&["Section", "Content"])?;
                wtr.write_record(&["Client", &client_data.entity_name])?;
                wtr.write_record(&["Date", &Local::now().format("%Y-%m-%d").to_string()])?;
            }
        }

        wtr.flush()?;
        Ok(())
    }

    async fn generate_json(
        &self,
        report_type: &ReportType,
        client_id: &str,
        client_data: &crate::api::models::Client,
        output_path: &Path,
    ) -> Result<()> {
        let data = match report_type {
            ReportType::ClientSummary => {
                serde_json::json!({
                    "report_type": "client_summary",
                    "generated_at": Local::now().to_rfc3339(),
                    "client": client_data
                })
            }
            ReportType::PortfolioValuation { as_of_date } => {
                let portfolios = self.client.portfolios().list_for_client(client_id).await?;
                serde_json::json!({
                    "report_type": "portfolio_valuation",
                    "as_of_date": as_of_date,
                    "generated_at": Local::now().to_rfc3339(),
                    "client": client_data,
                    "portfolios": portfolios
                })
            }
            ReportType::FeeDisclosure { period } => {
                serde_json::json!({
                    "report_type": "fee_disclosure",
                    "period": period,
                    "generated_at": Local::now().to_rfc3339(),
                    "client": client_data,
                    "fees": {
                        "advice_fee": 2200.0,
                        "platform_fee_percentage": 0.20
                    }
                })
            }
            ReportType::StatementOfAdvice { adviser_name } => {
                let portfolios = self.client.portfolios().list_for_client(client_id).await?;
                let insurance = self.client.insurance().coverage(client_id).await?;
                let risk = self.client.risk_profiles().get(client_id).await.ok();

                serde_json::json!({
                    "report_type": "statement_of_advice",
                    "adviser_name": adviser_name,
                    "generated_at": Local::now().to_rfc3339(),
                    "client": client_data,
                    "portfolios": portfolios,
                    "insurance": insurance,
                    "risk_profile": risk
                })
            }
        };

        std::fs::write(output_path, serde_json::to_string_pretty(&data)?)?;
        Ok(())
    }
}
