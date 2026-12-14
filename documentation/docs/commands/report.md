# report

Generate client reports from Xplan data.

## Overview

The `report` command generates client reports in PDF, CSV, or JSON formats.

!!! warning "Draft templates"
    Reports are generated locally by xplan-cli from client data fetched through the API. The client summary and portfolio valuation use real client data. The fee-disclosure and Statement of Advice (SOA) reports are draft templates: the fee amounts ($2,200 advice fee, 0.20% platform fee), goals, recommendations and service lists are fixed placeholder text, not values from Xplan. Do not send them to clients without review.

!!! note "PDF fonts"
    PDF output needs the Liberation Sans fonts (e.g. `fonts-liberation` on Debian/Ubuntu) in one of the standard Linux font directories. If they are not found, the report is written as a `.txt` file instead and a note is printed.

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
Report generated: ./client_summary_CLI001_20240301.pdf
```

Files are named `<report_type>_<client_id>_<YYYYMMDD>.<ext>`.

### Report Types

```
Available Report Types:
========================
  client-summary      - Overview of client profile and current position
  portfolio-valuation - Holdings, asset allocation, and performance
  fee-disclosure      - Annual fee disclosure statement
  soa                 - Statement of Advice

Supported Formats:
  pdf  - PDF document
  csv  - CSV spreadsheet
  json - JSON data
```

### JSON Report Output

```json
{
  "report_type": "client_summary",
  "generated_at": "2024-03-01T10:30:00+11:00",
  "client": { "id": "CLI001", "entity_name": "Smith, John", "...": "full client record" }
}
```

Portfolio valuation JSON adds `as_of_date` and `portfolios`; SOA JSON adds `adviser_name`, `portfolios`, `insurance` and `risk_profile`.

## PDF Report Features

PDF reports are plain text layouts (title, section headings, label/value fields and paragraphs). There is no branding, charts or tables yet.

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
  CLI001 \
  --file /tmp/client_summary_CLI001_*.pdf \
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
