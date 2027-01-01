# risk

Manage client risk profiles in IRESS Xplan.

## Overview

The `risk` command provides access to client risk profiles, including viewing, updating, and listing available risk profile options.

## Subcommands

### get

Get risk profile for a client.

```bash
xplan risk get <CLIENT_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Example:**

```bash
xplan risk get CLI001
```

### update

Update a client's risk profile.

With `--format json` or `--format json-compact`, a successful update writes a single risk profile object to stdout. Table output retains the success message.

```bash
xplan risk update <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `--profile <LEVEL>` | Risk profile level | Yes |
| `--notes <TEXT>` | Assessment notes | No |
| `--time-horizon <YEARS>` | Investment time horizon in years | No |

**Risk Profile Levels:**

- `defensive`
- `conservative`
- `moderate`
- `balanced`
- `growth`
- `high_growth`
- `aggressive`

**Examples:**

```bash
# Update risk profile
xplan risk update CLI001 --profile balanced

# Update with notes
xplan risk update CLI001 \
  --profile growth \
  --notes "Annual review - client comfortable with increased volatility"

# Update with time horizon
xplan risk update CLI001 \
  --profile balanced \
  --time-horizon 10 \
  --notes "Retirement planning - 10 year horizon"
```

### options

List available risk profile options with typical asset allocations.

```bash
xplan risk options
```

**Example:**

```bash
xplan risk options
```

## Output Examples

### Risk Profile

```
Risk Profile: CLI001 (John Smith)
=================================

Profile:          Balanced
Assessment Date:  2024-01-15
Questionnaire:    72/100
Time Horizon:     10 years
Last Updated:     2024-01-15

Typical Asset Allocation
------------------------
Growth Assets:    60%
  • Australian Equities:    25%
  • International Equities: 25%
  • Property:               10%

Defensive Assets: 40%
  • Fixed Interest:         30%
  • Cash:                   10%

Notes
-----
Annual review completed. Client comfortable with current allocation.
Retirement target: 2034.
```

### Risk Profile Options

```
Available Risk Profile Options
==============================

┌──────────────┬─────────┬────────────┬──────────────────────────────────────┐
│ Profile      │ Growth  │ Defensive  │ Description                          │
├──────────────┼─────────┼────────────┼──────────────────────────────────────┤
│ Defensive    │ 10%     │ 90%        │ Capital preservation focus           │
│ Conservative │ 30%     │ 70%        │ Low volatility, steady returns       │
│ Moderate     │ 50%     │ 50%        │ Balanced risk/return                 │
│ Balanced     │ 60%     │ 40%        │ Moderate growth with stability       │
│ Growth       │ 80%     │ 20%        │ Higher growth focus                  │
│ High Growth  │ 90%     │ 10%        │ Maximum growth, high volatility      │
│ Aggressive   │ 100%    │ 0%         │ Full growth allocation               │
└──────────────┴─────────┴────────────┴──────────────────────────────────────┘
```

### JSON Output

```json
{
  "client_id": "CLI001",
  "profile": "balanced",
  "assessment_date": "2024-01-15",
  "questionnaire_score": 72,
  "time_horizon_years": 10,
  "allocation": {
    "growth": 60,
    "defensive": 40,
    "breakdown": {
      "australian_equities": 25,
      "international_equities": 25,
      "property": 10,
      "fixed_interest": 30,
      "cash": 10
    }
  },
  "notes": "Annual review completed."
}
```

## Scripting Examples

### Get Current Risk Profile

```bash
profile=$(xplan risk get CLI001 --format json | jq -r '.profile')
echo "Current profile: $profile"
```

### Check Risk Profile Age

```bash
assessment_date=$(xplan risk get CLI001 --format json | jq -r '.assessment_date')
echo "Last assessed: $assessment_date"
```

### Batch Update Risk Profiles

```bash
# Update multiple clients to balanced
for client_id in CLI001 CLI002 CLI003; do
  xplan risk update "$client_id" \
    --profile balanced \
    --notes "Batch update - annual review"
done
```

### Export Risk Profiles

```bash
for client_id in $(xplan client list --format minimal); do
  xplan risk get "$client_id" --format json
done | jq -s '.' > all_risk_profiles.json
```

### Find Clients Needing Review

```bash
# Find profiles not updated in 12 months
xplan client list --format minimal | while read client_id; do
  profile=$(xplan risk get "$client_id" --format json 2>/dev/null)
  if [ -n "$profile" ]; then
    date=$(echo "$profile" | jq -r '.assessment_date')
    echo "$client_id: $date"
  fi
done
```
