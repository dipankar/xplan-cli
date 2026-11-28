# insurance

Manage insurance policies in IRESS Xplan.

## Overview

The `insurance` command provides access to client insurance policies, coverage details, and summary information.

## Subcommands

### list

List insurance policies for a client.

```bash
xplan insurance list --client <CLIENT_ID>
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `--client <ID>` | Client ID | Yes |

**Example:**

```bash
xplan insurance list --client CLI001
```

### get

Get detailed policy information.

```bash
xplan insurance get <POLICY_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<POLICY_ID>` | The policy ID |

**Example:**

```bash
xplan insurance get POL001
```

### policies

List policies filtered by type.

```bash
xplan insurance policies --type <TYPE>
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `-t, --type <TYPE>` | Policy type | Yes |

**Policy Types:**

| Type | Description |
|------|-------------|
| `life` | Life insurance |
| `tpd` | Total & Permanent Disability |
| `income` | Income protection |
| `trauma` | Trauma/Critical illness |
| `child` | Child cover |
| `buysell` | Buy/Sell insurance |
| `keyperson` | Key person insurance |

**Examples:**

```bash
# List all life insurance policies
xplan insurance policies --type life

# List income protection policies
xplan insurance policies -t income
```

### coverage

Get insurance coverage summary for a client.

```bash
xplan insurance coverage <CLIENT_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Example:**

```bash
xplan insurance coverage CLI001
```

## Output Examples

### Policy List

```
┌──────────┬──────────────┬───────────────┬──────────────┬─────────────┬─────────┐
│ ID       │ Type         │ Insurer       │ Cover Amount │ Premium p.a.│ Status  │
├──────────┼──────────────┼───────────────┼──────────────┼─────────────┼─────────┤
│ POL001   │ Life         │ AIA Australia │ $1,000,000   │ $1,200.00   │ Active  │
│ POL002   │ TPD          │ AIA Australia │ $500,000     │ $800.00     │ Active  │
│ POL003   │ Income       │ TAL           │ $10,000/mth  │ $1,500.00   │ Active  │
│ POL004   │ Trauma       │ AIA Australia │ $250,000     │ $600.00     │ Active  │
└──────────┴──────────────┴───────────────┴──────────────┴─────────────┴─────────┘
```

### Coverage Summary

```
Insurance Coverage Summary: CLI001 (John Smith)
===============================================

Life Insurance
--------------
Total Cover:     $1,000,000
Policies:        1

TPD Insurance
-------------
Total Cover:     $500,000
Policies:        1

Income Protection
-----------------
Monthly Benefit: $10,000
Wait Period:     30 days
Benefit Period:  To age 65
Policies:        1

Trauma Insurance
----------------
Total Cover:     $250,000
Policies:        1

Annual Premiums
---------------
Total Premium:   $4,100.00

Policies
--------
• POL001 - Life ($1,000,000) - AIA Australia
• POL002 - TPD ($500,000) - AIA Australia
• POL003 - Income ($10,000/mth) - TAL
• POL004 - Trauma ($250,000) - AIA Australia
```

### JSON Output

```json
{
  "client_id": "CLI001",
  "life_cover": 1000000,
  "tpd_cover": 500000,
  "income_monthly": 10000,
  "trauma_cover": 250000,
  "total_annual_premium": 4100.00,
  "policies": [
    {
      "id": "POL001",
      "type": "life",
      "insurer": "AIA Australia",
      "cover_amount": 1000000,
      "annual_premium": 1200.00,
      "status": "active"
    }
  ]
}
```

## Scripting Examples

### Export Insurance Summary

```bash
xplan insurance coverage CLI001 --format json > insurance_summary.json
```

### List All Life Policies

```bash
xplan insurance policies --type life --format csv > life_policies.csv
```

### Get Total Premiums for Client

```bash
xplan insurance coverage CLI001 --format json | jq '.total_annual_premium'
```

### Check Insurance Gaps

```bash
coverage=$(xplan insurance coverage CLI001 --format json)
life=$(echo "$coverage" | jq '.life_cover')
income=$(echo "$coverage" | jq '.income_monthly')

if [ "$life" -lt 500000 ]; then
  echo "Warning: Life cover below recommended minimum"
fi

if [ "$income" -lt 5000 ]; then
  echo "Warning: Income protection below recommended minimum"
fi
```
