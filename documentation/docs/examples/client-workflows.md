# Client Workflows

Common client management workflows and examples.

## Client Onboarding

### Create New Client

```bash
# Create basic client
xplan client create \
  --first-name "Jane" \
  --last-name "Smith" \
  --email "jane.smith@example.com" \
  --phone "+61 400 123 456" \
  --dob "1985-03-15" \
  --adviser ADV001
```

### Onboarding Script

```bash
#!/bin/bash
# new_client.sh - Create and setup new client

# Client details
FIRST_NAME="$1"
LAST_NAME="$2"
EMAIL="$3"
ADVISER="ADV001"

# Create client
echo "Creating client: $FIRST_NAME $LAST_NAME"
result=$(xplan client create \
  --first-name "$FIRST_NAME" \
  --last-name "$LAST_NAME" \
  --email "$EMAIL" \
  --adviser "$ADVISER" \
  --format json)

CLIENT_ID=$(echo "$result" | jq -r '.id')
echo "Created client: $CLIENT_ID"

# Set initial risk profile
echo "Setting risk profile..."
xplan risk update "$CLIENT_ID" \
  --profile balanced \
  --notes "Initial assessment - pending questionnaire"

# Generate welcome documents
echo "Generating documents..."
mkdir -p "./onboarding/$CLIENT_ID"
xplan report client-summary "$CLIENT_ID" --output "./onboarding/$CLIENT_ID/"

echo "Onboarding complete for $CLIENT_ID"
```

## Client Review Process

### Annual Review Workflow

```bash
#!/bin/bash
# annual_review.sh - Generate annual review materials

CLIENT_ID="$1"
YEAR=$(date +%Y)
OUTPUT_DIR="./reviews/$YEAR/$CLIENT_ID"

mkdir -p "$OUTPUT_DIR"

echo "=== Annual Review: $CLIENT_ID ==="

# 1. Get current status
echo "Fetching client data..."
xplan client get "$CLIENT_ID" --include portfolio,insurance,super,risk \
  --format json > "$OUTPUT_DIR/current_status.json"

# 2. Generate reports
echo "Generating reports..."
xplan report client-summary "$CLIENT_ID" --output "$OUTPUT_DIR/"
xplan report portfolio-valuation "$CLIENT_ID" --output "$OUTPUT_DIR/"
xplan report fee-disclosure "$CLIENT_ID" --period $YEAR --output "$OUTPUT_DIR/"

# 3. Check risk profile age
echo "Checking risk profile..."
risk_date=$(jq -r '.risk.assessment_date' "$OUTPUT_DIR/current_status.json")
echo "Last risk assessment: $risk_date"

# 4. Check insurance coverage
echo "Checking insurance..."
xplan insurance coverage "$CLIENT_ID" --format json > "$OUTPUT_DIR/insurance_coverage.json"

# 5. Check super contribution caps
echo "Checking super caps..."
xplan super caps "$CLIENT_ID" --year $YEAR --format json > "$OUTPUT_DIR/super_caps.json"

echo "Review materials saved to: $OUTPUT_DIR"
```

### Batch Annual Reviews

```bash
#!/bin/bash
# batch_reviews.sh - Generate reviews for all active clients

YEAR=$(date +%Y)
OUTPUT_BASE="./reviews/$YEAR"

mkdir -p "$OUTPUT_BASE"

echo "Starting batch review generation..."

for client_id in $(xplan client list --status active --format minimal); do
  echo "Processing: $client_id"
  ./annual_review.sh "$client_id"
done

echo "Batch review complete"
echo "Total clients: $(ls -1 "$OUTPUT_BASE" | wc -l)"
```

## Client Search Patterns

### Find by Various Criteria

```bash
# By name
xplan client search "Smith"

# By email domain
xplan client list --format json | \
  jq '.[] | select(.email | test("@example.com$"))'

# By status
xplan client list --status prospect

# By adviser
xplan client list --adviser ADV001
```

### Advanced Search Script

```bash
#!/bin/bash
# find_clients.sh - Find clients matching criteria

search_by_age() {
  local min_age=$1
  local max_age=$2
  local today=$(date +%Y-%m-%d)

  xplan client list --format json | jq -r --arg min "$min_age" --arg max "$max_age" '
    .[] |
    select(.date_of_birth != null) |
    select(
      (now - (.date_of_birth | fromdateiso8601)) / 86400 / 365 |
      floor |
      . >= ($min | tonumber) and . <= ($max | tonumber)
    ) |
    "\(.id)\t\(.first_name) \(.last_name)\t\(.date_of_birth)"
  '
}

# Find clients aged 55-65 (approaching retirement)
echo "Clients aged 55-65:"
search_by_age 55 65
```

## Data Export

### Export All Client Data

```bash
#!/bin/bash
# export_clients.sh - Export all client data

OUTPUT_DIR="./exports/$(date +%Y%m%d)"
mkdir -p "$OUTPUT_DIR"

# Export client list
echo "Exporting client list..."
xplan client list --format csv > "$OUTPUT_DIR/clients.csv"
xplan client list --format json > "$OUTPUT_DIR/clients.json"

# Export detailed data
echo "Exporting detailed data..."
for client_id in $(xplan client list --format minimal); do
  echo "Exporting: $client_id"

  # Client details with all related data
  xplan client get "$client_id" --include portfolio,insurance,super,risk \
    --format json > "$OUTPUT_DIR/client_${client_id}.json"
done

echo "Export complete: $OUTPUT_DIR"
```

### Export to Spreadsheet

```bash
#!/bin/bash
# export_spreadsheet.sh - Export data formatted for spreadsheets

# Client summary
xplan client list --format csv > clients.csv

# Portfolio summary
echo "client_id,portfolio_id,portfolio_name,total_value" > portfolios.csv
for client_id in $(xplan client list --format minimal); do
  xplan portfolio list --client "$client_id" --format json | \
    jq -r --arg cid "$client_id" '.[] | [$cid, .id, .name, .total_value] | @csv' \
    >> portfolios.csv
done

# Insurance summary
echo "client_id,policy_type,cover_amount,annual_premium" > insurance.csv
for client_id in $(xplan client list --format minimal); do
  xplan insurance coverage "$client_id" --format json 2>/dev/null | \
    jq -r --arg cid "$client_id" '
      .policies[]? |
      [$cid, .type, .cover_amount, .annual_premium] | @csv
    ' >> insurance.csv
done

echo "Export complete: clients.csv, portfolios.csv, insurance.csv"
```

## Client Status Management

### Archive Inactive Clients

```bash
#!/bin/bash
# archive_inactive.sh - Archive clients with no recent activity

DAYS_INACTIVE=365
CUTOFF_DATE=$(date -d "-$DAYS_INACTIVE days" +%Y-%m-%d)

echo "Finding clients inactive since $CUTOFF_DATE..."

# This would need to check activity/update dates
for client_id in $(xplan client list --status active --format json | \
  jq -r --arg cutoff "$CUTOFF_DATE" '
    .[] | select(.updated_at < $cutoff) | .id
  '); do

  echo "Archiving: $client_id"
  xplan client update "$client_id" --status archived
done
```

### Reactivate Client

```bash
# Find archived client
xplan client list --status archived --format json | \
  jq '.[] | select(.last_name == "Smith")'

# Reactivate
xplan client update CLI999 --status active
```

## Client Data Validation

### Validate Client Data

```bash
#!/bin/bash
# validate_clients.sh - Check for missing or invalid data

echo "Validating client data..."
echo ""

# Missing email
echo "=== Clients missing email ==="
xplan client list --format json | \
  jq -r '.[] | select(.email == null or .email == "") | "\(.id)\t\(.first_name) \(.last_name)"'

# Missing phone
echo ""
echo "=== Clients missing phone ==="
xplan client list --format json | \
  jq -r '.[] | select(.phone == null or .phone == "") | "\(.id)\t\(.first_name) \(.last_name)"'

# Missing DOB
echo ""
echo "=== Clients missing date of birth ==="
xplan client list --format json | \
  jq -r '.[] | select(.date_of_birth == null) | "\(.id)\t\(.first_name) \(.last_name)"'

# Missing risk profile
echo ""
echo "=== Clients without risk profile ==="
for client_id in $(xplan client list --format minimal); do
  if ! xplan risk get "$client_id" --format json 2>/dev/null | jq -e '.profile' > /dev/null; then
    xplan client get "$client_id" --format json | jq -r '"\(.id)\t\(.first_name) \(.last_name)"'
  fi
done
```
