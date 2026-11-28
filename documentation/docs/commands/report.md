# report

Generate reports in IRESS Xplan.

## Overview

The `report` command generates various client reports in PDF, CSV, or JSON formats.

## Subcommands

### client-summary

Generate a client summary report.

```bash
xplan report client-summary <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--report-format <FMT>` | Output format: pdf, csv, json | pdf |
| `-o, --output <PATH>` | Output directory | Current directory |

**Examples:**

```bash
# Generate PDF (default)
xplan report client-summary CLI001

# Generate CSV
xplan report client-summary CLI001 --report-format csv

# Specify output directory
xplan report client-summary CLI001 --output ./reports/
```

### portfolio-valuation

Generate a portfolio valuation report.

```bash
xplan report portfolio-valuation <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--date <DATE>` | As-of date (YYYY-MM-DD) | Today |
| `--report-format <FMT>` | Output format: pdf, csv, json | pdf |
| `-o, --output <PATH>` | Output directory | Current directory |

**Examples:**

```bash
# Current valuation
xplan report portfolio-valuation CLI001

# Historical valuation
xplan report portfolio-valuation CLI001 --date 2024-01-31

# Generate as CSV
xplan report portfolio-valuation CLI001 --report-format csv --output ./reports/
```

### fee-disclosure

Generate a fee disclosure statement.

```bash
xplan report fee-disclosure <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--period <PERIOD>` | Period: annual, or specific year | annual |
| `--report-format <FMT>` | Output format: pdf, csv, json | pdf |
| `-o, --output <PATH>` | Output directory | Current directory |

**Examples:**

```bash
# Annual fee disclosure
xplan report fee-disclosure CLI001

# Specific year
xplan report fee-disclosure CLI001 --period 2023

# Generate as JSON
xplan report fee-disclosure CLI001 --report-format json
```

### soa

Generate a Statement of Advice.

```bash
xplan report soa <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--adviser-name <NAME>` | Adviser name for the SOA | - |
| `--report-format <FMT>` | Output format: pdf, csv, json | pdf |
| `-o, --output <PATH>` | Output directory | Current directory |

**Examples:**

```bash
# Generate SOA
xplan report soa CLI001

# With adviser name
xplan report soa CLI001 --adviser-name "Jane Smith"

# Specify output
xplan report soa CLI001 --adviser-name "Jane Smith" --output ./soa/
```

### types

List available report types and their supported formats.

```bash
xplan report types
```

## Output Examples

### Report Generation

```
Generating report...

Report Generated Successfully!
==============================
Type:     Client Summary
Client:   CLI001 (John Smith)
Format:   PDF
Size:     1.2 MB
File:     ./CLI001_client_summary_2024-03-01.pdf
```

### Report Types

```
Available Report Types
======================

┌──────────────────────┬──────────────────────────────┬──────────────────┐
│ Report Type          │ Description                  │ Formats          │
├──────────────────────┼──────────────────────────────┼──────────────────┤
│ client-summary       │ Client overview and summary  │ pdf, csv, json   │
│ portfolio-valuation  │ Portfolio holdings & values  │ pdf, csv, json   │
│ fee-disclosure       │ Fee disclosure statement     │ pdf, csv, json   │
│ soa                  │ Statement of Advice          │ pdf, csv, json   │
└──────────────────────┴──────────────────────────────┴──────────────────┘
```

### JSON Report Output

```json
{
  "report_type": "client_summary",
  "client": {
    "id": "CLI001",
    "name": "John Smith",
    "status": "active"
  },
  "generated_at": "2024-03-01T10:30:00Z",
  "summary": {
    "total_portfolio_value": 450000,
    "total_super_balance": 575000,
    "total_insurance_cover": 2000000,
    "risk_profile": "balanced"
  },
  "portfolios": [...],
  "insurance": [...],
  "super_funds": [...]
}
```

## PDF Report Features

Generated PDF reports include:

- **Header**: Company branding, report title, date
- **Client Information**: Name, contact details, adviser
- **Summary Section**: Key metrics and totals
- **Detailed Tables**: Holdings, policies, contributions
- **Charts**: Asset allocation, performance graphs
- **Footer**: Disclaimers, page numbers

## Scripting Examples

### Generate Reports for Multiple Clients

```bash
for client_id in CLI001 CLI002 CLI003; do
  xplan report client-summary "$client_id" --output ./reports/
done
```

### Generate All Report Types for Client

```bash
CLIENT_ID="CLI001"
OUTPUT_DIR="./reports/$CLIENT_ID"
mkdir -p "$OUTPUT_DIR"

xplan report client-summary "$CLIENT_ID" --output "$OUTPUT_DIR"
xplan report portfolio-valuation "$CLIENT_ID" --output "$OUTPUT_DIR"
xplan report fee-disclosure "$CLIENT_ID" --output "$OUTPUT_DIR"
xplan report soa "$CLIENT_ID" --adviser-name "Jane Adviser" --output "$OUTPUT_DIR"
```

### Export Portfolio Data as CSV

```bash
xplan report portfolio-valuation CLI001 \
  --report-format csv \
  --output ./exports/
```

### Batch Generate End-of-Year Reports

```bash
for client_id in $(xplan client list --format minimal); do
  echo "Generating reports for $client_id..."
  xplan report fee-disclosure "$client_id" \
    --period 2023 \
    --output ./eoy_reports/
done
```

### Generate and Upload Report

```bash
# Generate report
xplan report client-summary CLI001 --output /tmp/

# Upload to document management
xplan document upload \
  --client-id CLI001 \
  --file /tmp/CLI001_client_summary_*.pdf \
  --type other \
  --name "Client Summary $(date +%Y-%m-%d)"
```

## Report Customization

Reports use templates that can be customized. Default templates include:

| Template | Description |
|----------|-------------|
| `client_summary` | Client overview with all data |
| `portfolio_valuation` | Holdings and valuations |
| `fee_disclosure` | Annual fee disclosure |
| `soa` | Statement of Advice |
