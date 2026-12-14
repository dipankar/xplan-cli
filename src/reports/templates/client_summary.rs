//! Client summary report template

use anyhow::Result;
use chrono::Local;

use crate::api::models::Client;
use crate::api::XplanClient;
use crate::reports::pdf::PdfGenerator;

pub async fn generate(pdf: &mut PdfGenerator, client: &Client, api: &XplanClient) -> Result<()> {
    // Title
    pdf.add_title("Client Summary Report");
    pdf.add_subtitle(&format!("Generated: {}", Local::now().format("%d %B %Y")));

    // Client Details
    pdf.add_section("Client Information");
    pdf.add_field("Name", &client.entity_name);
    pdf.add_field("Client ID", &client.id);
    pdf.add_field("Status", &client.status.to_string());

    if let Some(ref dob) = client.date_of_birth {
        pdf.add_field("Date of Birth", &dob.to_string());
    }

    if let Some(ref email) = client.contact.email {
        pdf.add_field("Email", email);
    }

    if let Some(ref phone) = client.contact.phone_mobile {
        pdf.add_field("Mobile", phone);
    }

    if let Some(ref addr) = client.residential_address {
        pdf.add_field("Address", &addr.format_single_line());
    }

    // Employment
    if let Some(ref emp) = client.employment {
        pdf.add_section("Employment");
        if let Some(ref status) = emp.status {
            pdf.add_field("Status", &format!("{:?}", status));
        }
        if let Some(ref occupation) = emp.occupation {
            pdf.add_field("Occupation", occupation);
        }
        if let Some(ref employer) = emp.employer {
            pdf.add_field("Employer", employer);
        }
        if let Some(ref income) = emp.income {
            pdf.add_field("Income", &income.to_string());
        }
    }

    // Portfolio Summary
    if let Ok(portfolios) = api.portfolios().list_for_client(&client.id).await {
        if !portfolios.is_empty() {
            pdf.add_section("Portfolio Summary");

            let total: f64 = portfolios.iter().map(|p| p.total_value.amount).sum();
            pdf.add_field("Total Portfolio Value", &format!("${:.2}", total));
            pdf.add_field("Number of Portfolios", &portfolios.len().to_string());

            pdf.add_break();

            for p in &portfolios {
                pdf.add_field(&p.name, &p.total_value.to_string());
            }
        }
    }

    // Insurance Summary
    if let Ok(coverage) = api.insurance().coverage(&client.id).await {
        pdf.add_section("Insurance Summary");
        pdf.add_field("Life Cover", &coverage.total_life_cover.to_string());
        pdf.add_field("TPD Cover", &coverage.total_tpd_cover.to_string());
        pdf.add_field(
            "Income Protection",
            &coverage.total_income_cover.to_string(),
        );
        pdf.add_field("Trauma Cover", &coverage.total_trauma_cover.to_string());
        pdf.add_field("Annual Premium", &coverage.total_annual_premium.to_string());
    }

    // Superannuation Summary
    if let Ok(funds) = api.superannuation().list_for_client(&client.id).await {
        if !funds.is_empty() {
            pdf.add_section("Superannuation Summary");

            let total: f64 = funds.iter().map(|f| f.balance.amount).sum();
            pdf.add_field("Total Super Balance", &format!("${:.2}", total));

            for fund in &funds {
                pdf.add_field(&fund.name, &fund.balance.to_string());
            }
        }
    }

    // Risk Profile
    if let Ok(risk) = api.risk_profiles().get(&client.id).await {
        pdf.add_section("Risk Profile");
        pdf.add_field("Profile", &risk.profile.to_string());
        if let Some(ref date) = risk.assessment_date {
            pdf.add_field("Assessment Date", &date.to_string());
        }
        if let Some(ref date) = risk.review_date {
            pdf.add_field("Next Review", &date.to_string());
        }
    }

    Ok(())
}
