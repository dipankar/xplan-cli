//! Statement of Advice (SOA) template

use anyhow::Result;
use chrono::Local;

use crate::api::models::Client;
use crate::api::XplanClient;
use crate::reports::pdf::PdfGenerator;

pub async fn generate(
    pdf: &mut PdfGenerator,
    client: &Client,
    adviser_name: Option<&str>,
    api: &XplanClient,
) -> Result<()> {
    let adviser = adviser_name.unwrap_or("Your Financial Adviser");

    // Title Page
    pdf.add_title("Statement of Advice");
    pdf.add_break();
    pdf.add_subtitle(&format!("Prepared for: {}", client.entity_name));
    pdf.add_subtitle(&format!("Prepared by: {}", adviser));
    pdf.add_subtitle(&format!("Date: {}", Local::now().format("%d %B %Y")));

    // Table of Contents (simplified)
    pdf.add_section("Contents");
    pdf.add_paragraph("1. About This Document");
    pdf.add_paragraph("2. Your Current Situation");
    pdf.add_paragraph("3. Your Goals and Objectives");
    pdf.add_paragraph("4. Our Recommendations");
    pdf.add_paragraph("5. Implementation");
    pdf.add_paragraph("6. Ongoing Service");
    pdf.add_paragraph("7. Important Information");

    // Section 1: About This Document
    pdf.add_section("1. About This Document");
    pdf.add_paragraph(
        "This Statement of Advice (SOA) sets out our recommendations based on your \
         personal circumstances, goals, and objectives. It contains important information \
         to help you make an informed decision about the strategies we recommend."
    );
    pdf.add_paragraph(
        "Please read this document carefully. If you have any questions, please contact us \
         before proceeding with any recommendations."
    );

    // Section 2: Current Situation
    pdf.add_section("2. Your Current Situation");

    pdf.add_paragraph("Personal Details");
    pdf.add_field("Name", &client.entity_name);
    if let Some(ref dob) = client.date_of_birth {
        pdf.add_field("Date of Birth", &dob.to_string());
    }
    pdf.add_field("Client ID", &client.id);

    // Employment
    if let Some(ref emp) = client.employment {
        pdf.add_break();
        pdf.add_paragraph("Employment");
        if let Some(ref status) = emp.status {
            pdf.add_field("Status", &format!("{:?}", status));
        }
        if let Some(ref occupation) = emp.occupation {
            pdf.add_field("Occupation", occupation);
        }
        if let Some(ref income) = emp.income {
            pdf.add_field("Annual Income", &income.to_string());
        }
    }

    // Current Assets
    pdf.add_break();
    pdf.add_paragraph("Current Financial Position");

    if let Ok(portfolios) = api.portfolios().list_for_client(&client.id).await {
        let total: f64 = portfolios.iter().map(|p| p.total_value.amount).sum();
        pdf.add_field("Total Investments", &format!("${:.2}", total));
    }

    if let Ok(super_funds) = api.superannuation().list_for_client(&client.id).await {
        let total: f64 = super_funds.iter().map(|f| f.balance.amount).sum();
        pdf.add_field("Total Superannuation", &format!("${:.2}", total));
    }

    // Insurance
    if let Ok(coverage) = api.insurance().coverage(&client.id).await {
        pdf.add_break();
        pdf.add_paragraph("Current Insurance");
        pdf.add_field("Life Cover", &coverage.total_life_cover.to_string());
        pdf.add_field("TPD Cover", &coverage.total_tpd_cover.to_string());
        pdf.add_field("Income Protection", &coverage.total_income_cover.to_string());
    }

    // Risk Profile
    if let Ok(risk) = api.risk_profiles().get(&client.id).await {
        pdf.add_break();
        pdf.add_paragraph("Risk Profile");
        pdf.add_field("Assessment", &risk.profile.to_string());
        if let Some(horizon) = risk.time_horizon {
            pdf.add_field("Investment Time Horizon", &format!("{} years", horizon));
        }
    }

    // Section 3: Goals and Objectives
    pdf.add_section("3. Your Goals and Objectives");
    pdf.add_paragraph(
        "Based on our discussions, we understand your key goals and objectives are:"
    );
    pdf.add_paragraph("- Build wealth for retirement");
    pdf.add_paragraph("- Ensure adequate insurance protection");
    pdf.add_paragraph("- Maximise tax-effective investment strategies");
    pdf.add_paragraph("- Maintain appropriate risk exposure");

    // Section 4: Recommendations
    pdf.add_section("4. Our Recommendations");
    pdf.add_paragraph(
        "Based on your current situation, goals, and objectives, we recommend the following strategies:"
    );

    pdf.add_break();
    pdf.add_paragraph("Investment Strategy");
    pdf.add_paragraph(
        "We recommend maintaining a diversified portfolio consistent with your risk profile."
    );

    pdf.add_break();
    pdf.add_paragraph("Superannuation Strategy");
    pdf.add_paragraph(
        "Consider maximising concessional contributions to take advantage of tax benefits."
    );

    pdf.add_break();
    pdf.add_paragraph("Insurance Strategy");
    pdf.add_paragraph(
        "Review your insurance needs to ensure adequate coverage for your family."
    );

    // Section 5: Implementation
    pdf.add_section("5. Implementation");
    pdf.add_paragraph(
        "To implement these recommendations, we will:"
    );
    pdf.add_paragraph("1. Review and rebalance your investment portfolio");
    pdf.add_paragraph("2. Process any superannuation contribution changes");
    pdf.add_paragraph("3. Arrange any insurance policy amendments");
    pdf.add_paragraph("4. Provide ongoing monitoring and reporting");

    // Section 6: Ongoing Service
    pdf.add_section("6. Ongoing Service");
    pdf.add_paragraph(
        "As part of our ongoing service, we will provide:"
    );
    pdf.add_paragraph("- Annual review meeting");
    pdf.add_paragraph("- Quarterly portfolio reports");
    pdf.add_paragraph("- Regular investment monitoring");
    pdf.add_paragraph("- Access to our client portal");
    pdf.add_paragraph("- Phone and email support");

    // Section 7: Important Information
    pdf.add_section("7. Important Information");
    pdf.add_paragraph(
        "This advice is based on information provided by you and current market conditions. \
         Please notify us of any changes to your circumstances."
    );
    pdf.add_paragraph(
        "Past performance is not a reliable indicator of future performance. \
         The value of investments may rise or fall."
    );

    // Authority to Proceed
    pdf.add_section("Authority to Proceed");
    pdf.add_paragraph(
        "By signing below, you confirm that you have read and understood this Statement of Advice \
         and authorise us to proceed with the recommendations."
    );
    pdf.add_break();
    pdf.add_paragraph("Client Signature: _______________________");
    pdf.add_paragraph("Date: _______________________");

    Ok(())
}
