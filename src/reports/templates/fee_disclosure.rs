//! Fee disclosure statement template

use anyhow::Result;
use chrono::Local;

use crate::api::models::Client;
use crate::reports::pdf::PdfGenerator;

pub async fn generate(pdf: &mut PdfGenerator, client: &Client, period: &str) -> Result<()> {
    // Title
    pdf.add_title("Fee Disclosure Statement");
    pdf.add_subtitle(&format!("Period: {}", period));
    pdf.add_subtitle(&format!("Date: {}", Local::now().format("%d %B %Y")));

    // Client Details
    pdf.add_section("Client Information");
    pdf.add_field("Name", &client.entity_name);
    pdf.add_field("Client ID", &client.id);

    // Fee Summary
    pdf.add_section("Fee Summary");

    pdf.add_paragraph("The following fees have been charged during the disclosure period:");

    pdf.add_break();

    // Example fee structure (would come from actual data)
    pdf.add_field("Ongoing Advice Fee", "$2,200.00");
    pdf.add_field("Platform Administration Fee", "0.20% p.a.");
    pdf.add_field("Investment Management Fees", "Varies by investment");

    pdf.add_break();

    // Fee Breakdown
    pdf.add_section("Detailed Fee Breakdown");

    pdf.add_paragraph("Ongoing Advice Fee");
    pdf.add_field(
        "  - Service provided",
        "Annual review, portfolio monitoring",
    );
    pdf.add_field("  - Amount", "$2,200.00 (incl. GST)");
    pdf.add_field("  - Payment method", "Deducted from platform");

    pdf.add_break();

    pdf.add_paragraph("Platform Administration Fee");
    pdf.add_field("  - Rate", "0.20% per annum");
    pdf.add_field("  - Calculation", "Based on average daily balance");
    pdf.add_field("  - Payment method", "Deducted monthly from platform");

    // Services Provided
    pdf.add_section("Services Provided");
    pdf.add_paragraph("During this period, you received the following services:");
    pdf.add_paragraph("- Annual review meeting");
    pdf.add_paragraph("- Quarterly portfolio reports");
    pdf.add_paragraph("- Ongoing monitoring of your investments");
    pdf.add_paragraph("- Access to online portal");
    pdf.add_paragraph("- Phone and email support");

    // Opt-Out Notice
    pdf.add_section("Important Information");
    pdf.add_paragraph(
        "You have the right to request that we cease deducting fees from your account. \
         If you wish to terminate our fee arrangement, please contact us in writing. \
         Any fees already deducted will not be refunded unless required by law.",
    );

    // Contact
    pdf.add_section("Contact Us");
    pdf.add_paragraph(
        "If you have any questions about this Fee Disclosure Statement, \
         please contact your financial adviser.",
    );

    Ok(())
}
