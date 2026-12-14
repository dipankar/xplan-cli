//! Portfolio valuation report template

use anyhow::Result;
use chrono::Local;

use crate::api::models::{Client, PortfolioSummary};
use crate::reports::pdf::PdfGenerator;

pub async fn generate(
    pdf: &mut PdfGenerator,
    client: &Client,
    portfolios: &[PortfolioSummary],
    as_of_date: Option<&str>,
) -> Result<()> {
    // Title
    pdf.add_title("Portfolio Valuation Report");

    let date_str = as_of_date
        .map(|d| d.to_string())
        .unwrap_or_else(|| Local::now().format("%d %B %Y").to_string());
    pdf.add_subtitle(&format!("As at: {}", date_str));

    // Client Details
    pdf.add_section("Client");
    pdf.add_field("Name", &client.entity_name);
    pdf.add_field("Client ID", &client.id);

    // Portfolio Summary
    pdf.add_section("Portfolio Summary");

    let total_value: f64 = portfolios.iter().map(|p| p.total_value.amount).sum();
    pdf.add_field("Total Portfolio Value", &format!("${:.2} AUD", total_value));
    pdf.add_field("Number of Portfolios", &portfolios.len().to_string());

    // Individual Portfolios
    for portfolio in portfolios {
        pdf.add_section(&portfolio.name);
        pdf.add_field("Portfolio ID", &portfolio.id);
        pdf.add_field("Type", &portfolio.portfolio_type.to_string());
        pdf.add_field("Current Value", &portfolio.total_value.to_string());

        if let Some(ref ret) = portfolio.return_1y {
            pdf.add_field("1 Year Return", &ret.to_string());
        }

        // Weight in total portfolio
        let weight = (portfolio.total_value.amount / total_value * 100.0).round();
        pdf.add_field("Portfolio Weight", &format!("{:.1}%", weight));
    }

    // Disclaimer
    pdf.add_section("Important Information");
    pdf.add_paragraph(
        "This valuation is based on the most recent available pricing data. \
         Past performance is not indicative of future performance. \
         The value of investments may rise or fall.",
    );

    Ok(())
}
