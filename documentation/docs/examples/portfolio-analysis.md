# Portfolio Analysis

Portfolio management and analysis examples.

## Portfolio Valuation

### Current Portfolio Snapshot

```bash
# Get all portfolios for a client
xplan portfolio list --client CLI001

# Get detailed holdings
xplan portfolio holdings PF001

# Get as JSON for analysis
xplan portfolio holdings PF001 --format json | \
  jq 'sort_by(-.value) | .[:10]'  # Top 10 by value
```

### Historical Comparison

```bash
#!/bin/bash
# portfolio_comparison.sh - Compare portfolio between two dates

CLIENT_ID="$1"
DATE1="$2"
DATE2="$3"

echo "=== Portfolio Comparison: $CLIENT_ID ==="
echo "Date 1: $DATE1"
echo "Date 2: $DATE2"
echo ""

# Get values at each date
for pf_id in $(xplan portfolio list --client "$CLIENT_ID" --format minimal); do
  val1=$(xplan portfolio holdings "$pf_id" --date "$DATE1" --format json | \
    jq '[.[].value] | add')
  val2=$(xplan portfolio holdings "$pf_id" --date "$DATE2" --format json | \
    jq '[.[].value] | add')

  change=$(echo "scale=2; $val2 - $val1" | bc)
  pct=$(echo "scale=2; ($val2 - $val1) / $val1 * 100" | bc)

  echo "Portfolio $pf_id:"
  echo "  $DATE1: \$$val1"
  echo "  $DATE2: \$$val2"
  echo "  Change: \$$change ($pct%)"
  echo ""
done
```

## Asset Allocation Analysis

### Current Allocation

```bash
#!/bin/bash
# asset_allocation.sh - Analyze asset allocation

CLIENT_ID="$1"

echo "=== Asset Allocation: $CLIENT_ID ==="

# Get all holdings
holdings=$(xplan portfolio list --client "$CLIENT_ID" --format json | \
  jq -r '.[].id' | while read pf_id; do
    xplan portfolio holdings "$pf_id" --format json
  done | jq -s 'flatten')

# Calculate totals by asset class
total=$(echo "$holdings" | jq '[.[].value] | add')

echo "Total Portfolio Value: \$$(echo "$holdings" | jq '[.[].value] | add')"
echo ""
echo "Allocation by Asset Class:"

echo "$holdings" | jq -r --arg total "$total" '
  group_by(.asset_class) |
  map({
    class: .[0].asset_class,
    value: ([.[].value] | add),
    pct: (([.[].value] | add) / ($total | tonumber) * 100)
  }) |
  sort_by(-.value) |
  .[] |
  "  \(.class): $\(.value | floor) (\(.pct | . * 100 | floor / 100)%)"
'
```

### Allocation vs Risk Profile

```bash
#!/bin/bash
# allocation_check.sh - Check if allocation matches risk profile

CLIENT_ID="$1"

# Get risk profile target allocation
risk=$(xplan risk get "$CLIENT_ID" --format json)
target_growth=$(echo "$risk" | jq '.allocation.growth')
target_defensive=$(echo "$risk" | jq '.allocation.defensive')

# Calculate actual allocation
holdings=$(xplan portfolio list --client "$CLIENT_ID" --format json | \
  jq -r '.[].id' | while read pf_id; do
    xplan portfolio holdings "$pf_id" --format json
  done | jq -s 'flatten')

# Simplified: equities/property = growth, bonds/cash = defensive
actual_growth=$(echo "$holdings" | jq '
  [.[] | select(.asset_class | test("equit|propert"; "i")) | .value] | add // 0
')
actual_defensive=$(echo "$holdings" | jq '
  [.[] | select(.asset_class | test("bond|fixed|cash"; "i")) | .value] | add // 0
')
total=$(echo "$actual_growth + $actual_defensive" | bc)

actual_growth_pct=$(echo "scale=1; $actual_growth / $total * 100" | bc)
actual_defensive_pct=$(echo "scale=1; $actual_defensive / $total * 100" | bc)

echo "=== Allocation Check: $CLIENT_ID ==="
echo ""
echo "Risk Profile: $(echo "$risk" | jq -r '.profile')"
echo ""
echo "Target:  Growth ${target_growth}% / Defensive ${target_defensive}%"
echo "Actual:  Growth ${actual_growth_pct}% / Defensive ${actual_defensive_pct}%"
echo ""

# Check drift
growth_drift=$(echo "scale=1; $actual_growth_pct - $target_growth" | bc)
if (( $(echo "${growth_drift#-} > 5" | bc -l) )); then
  echo "WARNING: Portfolio drift exceeds 5% tolerance"
else
  echo "OK: Portfolio within tolerance"
fi
```

## Performance Tracking

### Performance Report

```bash
#!/bin/bash
# performance_report.sh - Generate performance report

CLIENT_ID="$1"

echo "=== Performance Report: $CLIENT_ID ==="
echo "Generated: $(date)"
echo ""

for pf_id in $(xplan portfolio list --client "$CLIENT_ID" --format minimal); do
  pf_name=$(xplan portfolio get "$pf_id" --format json | jq -r '.name')

  echo "--- $pf_name ($pf_id) ---"

  # Get performance for multiple periods
  for period in ytd 1y 3y 5y; do
    perf=$(xplan portfolio performance "$pf_id" --period "$period" --format json 2>/dev/null)
    if [ -n "$perf" ]; then
      return_pct=$(echo "$perf" | jq '.return_percent')
      echo "  $period: ${return_pct}%"
    fi
  done
  echo ""
done
```

### Track Performance Over Time

```bash
#!/bin/bash
# track_performance.sh - Log performance daily

LOG_FILE="./performance_log.csv"

# Create header if new file
if [ ! -f "$LOG_FILE" ]; then
  echo "date,client_id,portfolio_id,value" > "$LOG_FILE"
fi

DATE=$(date +%Y-%m-%d)

for client_id in $(xplan client list --status active --format minimal); do
  for pf_id in $(xplan portfolio list --client "$client_id" --format minimal 2>/dev/null); do
    value=$(xplan portfolio holdings "$pf_id" --format json 2>/dev/null | \
      jq '[.[].value] | add // 0')
    echo "$DATE,$client_id,$pf_id,$value" >> "$LOG_FILE"
  done
done

echo "Logged $(grep -c "$DATE" "$LOG_FILE") portfolio values for $DATE"
```

## Transaction Analysis

### Recent Transactions

```bash
# Last 30 days
xplan portfolio transactions PF001 \
  --start $(date -d "-30 days" +%Y-%m-%d) \
  --end $(date +%Y-%m-%d)
```

### Transaction Summary

```bash
#!/bin/bash
# transaction_summary.sh - Summarize transactions

PORTFOLIO_ID="$1"
START_DATE="${2:-$(date -d "-90 days" +%Y-%m-%d)}"
END_DATE="${3:-$(date +%Y-%m-%d)}"

transactions=$(xplan portfolio transactions "$PORTFOLIO_ID" \
  --start "$START_DATE" --end "$END_DATE" --format json)

echo "=== Transaction Summary ==="
echo "Portfolio: $PORTFOLIO_ID"
echo "Period: $START_DATE to $END_DATE"
echo ""

echo "By Type:"
echo "$transactions" | jq -r '
  group_by(.type) |
  map({
    type: .[0].type,
    count: length,
    total: ([.[].amount] | add)
  }) |
  .[] |
  "  \(.type): \(.count) transactions, $\(.total)"
'

echo ""
echo "Total Transactions: $(echo "$transactions" | jq 'length')"
echo "Net Flow: $(echo "$transactions" | jq '[.[] | if .type == "buy" then .amount else -.amount end] | add')"
```

## Portfolio Export

### Export for Analysis Tools

```bash
#!/bin/bash
# export_portfolio.sh - Export portfolio data for external analysis

CLIENT_ID="$1"
OUTPUT_DIR="./portfolio_export_$(date +%Y%m%d)"

mkdir -p "$OUTPUT_DIR"

# Holdings CSV
echo "portfolio_id,code,name,units,price,value,asset_class" > "$OUTPUT_DIR/holdings.csv"
for pf_id in $(xplan portfolio list --client "$CLIENT_ID" --format minimal); do
  xplan portfolio holdings "$pf_id" --format json | \
    jq -r --arg pf "$pf_id" '.[] | [$pf, .code, .name, .units, .price, .value, .asset_class] | @csv' \
    >> "$OUTPUT_DIR/holdings.csv"
done

# Transactions CSV
echo "portfolio_id,date,type,code,units,price,amount" > "$OUTPUT_DIR/transactions.csv"
for pf_id in $(xplan portfolio list --client "$CLIENT_ID" --format minimal); do
  xplan portfolio transactions "$pf_id" --limit 500 --format json | \
    jq -r --arg pf "$pf_id" '.[] | [$pf, .date, .type, .code, .units, .price, .amount] | @csv' \
    >> "$OUTPUT_DIR/transactions.csv"
done

echo "Export complete: $OUTPUT_DIR"
```

### Generate Portfolio Report

```bash
#!/bin/bash
# portfolio_report.sh - Generate comprehensive portfolio report

CLIENT_ID="$1"
DATE="${2:-$(date +%Y-%m-%d)}"

echo "================================================"
echo "PORTFOLIO REPORT"
echo "Client: $CLIENT_ID"
echo "Date: $DATE"
echo "================================================"
echo ""

# Summary
total=0
for pf_id in $(xplan portfolio list --client "$CLIENT_ID" --format minimal); do
  pf=$(xplan portfolio get "$pf_id" --format json)
  value=$(xplan portfolio holdings "$pf_id" --date "$DATE" --format json | \
    jq '[.[].value] | add')
  total=$(echo "$total + $value" | bc)

  echo "Portfolio: $(echo "$pf" | jq -r '.name') ($pf_id)"
  echo "  Value: \$$value"
done

echo ""
echo "================================================"
echo "TOTAL PORTFOLIO VALUE: \$$total"
echo "================================================"
```
