# Report Generation

Automated report generation workflows and examples.

!!! warning "Draft templates"
    Reports are generated locally by xplan-cli from client data fetched through the API. The client summary and portfolio valuation use real client data. The fee-disclosure and Statement of Advice (SOA) reports are draft templates: the fee amounts ($2,200 advice fee, 0.20% platform fee), goals, recommendations and service lists are fixed placeholder text, not values from Xplan. Do not send them to clients without review.

!!! note "PDF fonts"
    PDF output needs the Liberation Sans fonts (e.g. `fonts-liberation` on Debian/Ubuntu) in one of the standard Linux font directories. If they are not found, the report is written as a `.txt` file instead and a note is printed.

## Single Client Reports

### Generate All Reports

```bash
#!/bin/bash
# generate_all_reports.sh - Generate all report types for a client

CLIENT_ID="$1"
OUTPUT_DIR="${2:-.}/reports/$CLIENT_ID"

mkdir -p "$OUTPUT_DIR"

echo "Generating reports for $CLIENT_ID..."

# Client Summary
echo "  - Client Summary"
xplan report client-summary "$CLIENT_ID" --output "$OUTPUT_DIR/"

# Portfolio Valuation
echo "  - Portfolio Valuation"
xplan report portfolio-valuation "$CLIENT_ID" --output "$OUTPUT_DIR/"

# Fee Disclosure
echo "  - Fee Disclosure"
xplan report fee-disclosure "$CLIENT_ID" --output "$OUTPUT_DIR/"

# Statement of Advice (with adviser name)
echo "  - Statement of Advice"
xplan report soa "$CLIENT_ID" --adviser-name "Your Adviser" --output "$OUTPUT_DIR/"

echo ""
echo "Reports saved to: $OUTPUT_DIR"
ls -la "$OUTPUT_DIR"
```

### Generate Report with Custom Date

```bash
# Portfolio valuation as of specific date
xplan report portfolio-valuation CLI001 \
  --date 2024-01-31 \
  --output ./reports/

# Fee disclosure for specific year
xplan report fee-disclosure CLI001 \
  --period 2023 \
  --output ./reports/
```

## Batch Report Generation

### End-of-Month Reports

```bash
#!/bin/bash
# eom_reports.sh - Generate end-of-month reports for all clients

MONTH="${1:-$(date -d 'last month' +%Y-%m)}"
LAST_DAY=$(date -d "$MONTH-01 +1 month -1 day" +%Y-%m-%d)
OUTPUT_DIR="./reports/eom/$MONTH"

mkdir -p "$OUTPUT_DIR"

echo "Generating End-of-Month Reports: $MONTH"
echo "Valuation Date: $LAST_DAY"
echo ""

client_count=0

for client_id in $(xplan client list --status active --format minimal); do
  echo "Processing: $client_id"

  client_dir="$OUTPUT_DIR/$client_id"
  mkdir -p "$client_dir"

  # Portfolio valuation as of month end
  xplan report portfolio-valuation "$client_id" \
    --date "$LAST_DAY" \
    --output "$client_dir/" \
    2>/dev/null

  client_count=$((client_count + 1))
done

echo ""
echo "Generated reports for $client_count clients"
echo "Output: $OUTPUT_DIR"
```

### Annual Fee Disclosures

```bash
#!/bin/bash
# annual_fee_disclosure.sh - Generate fee disclosures for all clients

YEAR="${1:-$(date -d 'last year' +%Y)}"
OUTPUT_DIR="./reports/fee_disclosure/$YEAR"

mkdir -p "$OUTPUT_DIR"

echo "Generating Fee Disclosures for $YEAR..."

for client_id in $(xplan client list --status active --format minimal); do
  echo "Processing: $client_id"
  xplan report fee-disclosure "$client_id" \
    --period "$YEAR" \
    --output "$OUTPUT_DIR/" \
    2>/dev/null || echo "  Error generating report"
done

echo ""
echo "Fee disclosures saved to: $OUTPUT_DIR"
echo "Total files: $(ls -1 "$OUTPUT_DIR" | wc -l)"
```

### Quarterly Reviews

```bash
#!/bin/bash
# quarterly_reports.sh - Generate quarterly review packages

QUARTER="${1:-Q$(( ($(date +%-m) - 1) / 3 + 1 ))}"
YEAR="${2:-$(date +%Y)}"
OUTPUT_DIR="./reports/quarterly/${YEAR}_${QUARTER}"

# Calculate quarter dates
case $QUARTER in
  Q1) START="$YEAR-01-01"; END="$YEAR-03-31" ;;
  Q2) START="$YEAR-04-01"; END="$YEAR-06-30" ;;
  Q3) START="$YEAR-07-01"; END="$YEAR-09-30" ;;
  Q4) START="$YEAR-10-01"; END="$YEAR-12-31" ;;
esac

mkdir -p "$OUTPUT_DIR"

echo "Generating Quarterly Reports: $QUARTER $YEAR"
echo "Period: $START to $END"
echo ""

for client_id in $(xplan client list --status active --format minimal); do
  echo "Processing: $client_id"

  client_dir="$OUTPUT_DIR/$client_id"
  mkdir -p "$client_dir"

  # Client summary
  xplan report client-summary "$client_id" --output "$client_dir/" 2>/dev/null

  # Portfolio valuation (quarter end)
  xplan report portfolio-valuation "$client_id" \
    --date "$END" \
    --output "$client_dir/" \
    2>/dev/null
done

echo ""
echo "Quarterly reports saved to: $OUTPUT_DIR"
```

## Report Formats

### Export as JSON

```bash
# Client summary as JSON
xplan report client-summary CLI001 \
  --report-format json \
  --output ./reports/

# Portfolio valuation as JSON
xplan report portfolio-valuation CLI001 \
  --report-format json \
  --output ./reports/
```

### Export as CSV

```bash
# Portfolio holdings as CSV (for Excel)
xplan report portfolio-valuation CLI001 \
  --report-format csv \
  --output ./reports/
```

### Combine Formats

```bash
#!/bin/bash
# multi_format_report.sh - Generate reports in multiple formats

CLIENT_ID="$1"
OUTPUT_DIR="./reports/$CLIENT_ID"

mkdir -p "$OUTPUT_DIR"/{pdf,json,csv}

# Generate in all formats
for format in pdf json csv; do
  xplan report client-summary "$CLIENT_ID" \
    --report-format "$format" \
    --output "$OUTPUT_DIR/$format/"
done

echo "Reports generated in all formats: $OUTPUT_DIR"
```

## Scheduled Reports

### Daily Portfolio Summary

Create a cron job (`crontab -e`):

```bash
# Run at 6 PM every weekday
0 18 * * 1-5 /path/to/daily_portfolio_summary.sh
```

Script:

```bash
#!/bin/bash
# daily_portfolio_summary.sh

DATE=$(date +%Y-%m-%d)
OUTPUT_DIR="/var/reports/daily/$DATE"

mkdir -p "$OUTPUT_DIR"

# Generate summary for VIP clients
for client_id in CLI001 CLI002 CLI003; do
  xplan report portfolio-valuation "$client_id" \
    --date "$DATE" \
    --output "$OUTPUT_DIR/"
done

# Send notification (customize as needed)
echo "Daily reports generated: $OUTPUT_DIR" | mail -s "Daily Reports Ready" admin@example.com
```

### Weekly Report Bundle

```bash
#!/bin/bash
# weekly_bundle.sh - Generate weekly report bundle

WEEK=$(date +%Y-W%V)
OUTPUT_DIR="./reports/weekly/$WEEK"

mkdir -p "$OUTPUT_DIR"

# Get all active clients
clients=$(xplan client list --status active --format minimal)

# Generate reports
for client_id in $clients; do
  xplan report client-summary "$client_id" --output "$OUTPUT_DIR/" 2>/dev/null
done

# Create zip archive
cd ./reports/weekly
zip -r "$WEEK.zip" "$WEEK/"

echo "Weekly bundle created: $WEEK.zip"
```

## Report Distribution

### Email Reports

```bash
#!/bin/bash
# email_report.sh - Generate and email report

CLIENT_ID="$1"
EMAIL="$2"
REPORT_TYPE="${3:-client-summary}"

# Generate report
temp_dir=$(mktemp -d)
xplan report "$REPORT_TYPE" "$CLIENT_ID" --output "$temp_dir/"

# Find generated file
report_file=$(ls -t "$temp_dir"/*.pdf | head -1)

if [ -f "$report_file" ]; then
  # Send email (requires mailx configured)
  echo "Please find attached your $REPORT_TYPE report." | \
    mailx -s "Your Xplan Report" \
      -a "$report_file" \
      "$EMAIL"

  echo "Report emailed to $EMAIL"
else
  echo "Error: Report generation failed"
  exit 1
fi

# Cleanup
rm -rf "$temp_dir"
```

### Upload to Document Store

```bash
#!/bin/bash
# upload_report.sh - Generate and upload report to client documents

CLIENT_ID="$1"
REPORT_TYPE="${2:-client-summary}"

# Generate report
temp_dir=$(mktemp -d)
xplan report "$REPORT_TYPE" "$CLIENT_ID" --output "$temp_dir/"

# Find generated file
report_file=$(ls -t "$temp_dir"/*.pdf | head -1)

if [ -f "$report_file" ]; then
  # Upload to client documents
  xplan document upload \
    "$CLIENT_ID" \
    --file "$report_file" \
    --type report \
    --name "$(basename "$report_file" .pdf)" \
    --description "Auto-generated $REPORT_TYPE report"

  echo "Report uploaded to client documents"
else
  echo "Error: Report generation failed"
  exit 1
fi

# Cleanup
rm -rf "$temp_dir"
```

## Error Handling

### Robust Batch Generation

```bash
#!/bin/bash
# robust_batch.sh - Batch reports with error handling

OUTPUT_DIR="./reports/batch_$(date +%Y%m%d)"
LOG_FILE="$OUTPUT_DIR/generation.log"
ERROR_FILE="$OUTPUT_DIR/errors.log"

mkdir -p "$OUTPUT_DIR"

echo "Report generation started: $(date)" > "$LOG_FILE"

success_count=0
error_count=0

for client_id in $(xplan client list --format minimal); do
  echo "Processing: $client_id" | tee -a "$LOG_FILE"

  if xplan report client-summary "$client_id" --output "$OUTPUT_DIR/" 2>> "$ERROR_FILE"; then
    success_count=$((success_count + 1))
    echo "  Success" >> "$LOG_FILE"
  else
    error_count=$((error_count + 1))
    echo "  ERROR: $client_id" | tee -a "$ERROR_FILE"
  fi
done

echo "" >> "$LOG_FILE"
echo "Completed: $(date)" >> "$LOG_FILE"
echo "Success: $success_count, Errors: $error_count" >> "$LOG_FILE"

echo ""
echo "Report generation complete"
echo "Success: $success_count"
echo "Errors: $error_count (see $ERROR_FILE)"
```
