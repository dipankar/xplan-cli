# super

Manage superannuation funds in IRESS Xplan.

## Overview

The `super` command provides access to client superannuation funds, contributions, contribution caps, and investment options.

## Subcommands

### list

List superannuation funds for a client.

```bash
xplan super list --client <CLIENT_ID>
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `--client <ID>` | Client ID | Yes |

**Example:**

```bash
xplan super list --client CLI001
```

### get

Get detailed fund information.

```bash
xplan super get <FUND_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<FUND_ID>` | The super fund ID |

**Example:**

```bash
xplan super get SF001
```

### contributions

Get contributions for a fund.

```bash
xplan super contributions <FUND_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<FUND_ID>` | The super fund ID |

**Options:**

| Option | Description |
|--------|-------------|
| `--year <YEAR>` | Financial year (e.g., 2024) |

**Examples:**

```bash
# Current financial year
xplan super contributions SF001

# Specific financial year
xplan super contributions SF001 --year 2024
```

### caps

Get contribution caps for a client.

```bash
xplan super caps <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID |

**Options:**

| Option | Description |
|--------|-------------|
| `--year <YEAR>` | Financial year |

**Example:**

```bash
xplan super caps CLI001 --year 2024
```

### options

Get investment options for a fund.

```bash
xplan super options <FUND_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<FUND_ID>` | The super fund ID |

**Example:**

```bash
xplan super options SF001
```

## Output Examples

### Fund List

```
┌────────┬──────────────────────────┬──────────────────┬─────────────┬──────────┐
│ ID     │ Fund Name                │ Product          │ Balance     │ Status   │
├────────┼──────────────────────────┼──────────────────┼─────────────┼──────────┤
│ SF001  │ Australian Super         │ Choice Income    │ $450,000.00 │ Active   │
│ SF002  │ REST Super               │ Core Strategy    │ $125,000.00 │ Active   │
└────────┴──────────────────────────┴──────────────────┴─────────────┴──────────┘
```

### Fund Details

```
Superannuation Fund: SF001
==========================
Fund:        Australian Super
Product:     Choice Income
Member:      John Smith (CLI001)
Status:      Active

Balance
-------
Current Balance: $450,000.00
As at:           2024-03-01

Investment Allocation
---------------------
Australian Shares:  40%
International:      30%
Fixed Interest:     20%
Cash:               10%

Insurance
---------
Death Cover:   $500,000
TPD Cover:     $500,000
IP Cover:      $5,000/mth
```

### Contribution Caps

```
Contribution Caps: CLI001 (FY 2024)
===================================

Concessional (Pre-tax)
----------------------
Cap:         $27,500
Used:        $15,000
Remaining:   $12,500

Non-Concessional (After-tax)
----------------------------
Cap:         $110,000
Used:        $0
Remaining:   $110,000

Bring-Forward
-------------
Available:   Yes
Years:       3 years
Amount:      $330,000 (total NCC cap if triggered)

Notes
-----
• Total Super Balance (30 June 2023): $450,000
• Eligible for bring-forward rule (balance < $1.9M)
```

### Contributions

```
Contributions: SF001 (FY 2024)
==============================

Concessional
------------
Employer SG:         $12,000
Salary Sacrifice:    $3,000
Total Concessional:  $15,000

Non-Concessional
----------------
Personal:            $0
Spouse:              $0
Total Non-Concess:   $0

Other
-----
Government Co-contr: $0
Downsizer:           $0

Total Contributions: $15,000
```

### Investment Options

```
Investment Options: SF001 (Australian Super)
============================================

┌─────────────────────┬─────────────┬──────────┬──────────┬──────────┐
│ Option              │ Risk Level  │ 1yr      │ 5yr p.a. │ 10yr p.a.│
├─────────────────────┼─────────────┼──────────┼──────────┼──────────┤
│ High Growth         │ High        │ 12.5%    │ 9.2%     │ 8.8%     │
│ Balanced            │ Medium-High │ 9.8%     │ 7.5%     │ 7.2%     │
│ Conservative Bal.   │ Medium      │ 6.5%     │ 5.2%     │ 5.0%     │
│ Stable              │ Low-Medium  │ 4.2%     │ 3.8%     │ 3.5%     │
│ Cash                │ Very Low    │ 3.5%     │ 1.8%     │ 1.5%     │
└─────────────────────┴─────────────┴──────────┴──────────┴──────────┘
```

## Scripting Examples

### Check Contribution Cap Usage

```bash
caps=$(xplan super caps CLI001 --year 2024 --format json)
remaining=$(echo "$caps" | jq '.concessional.remaining')
echo "Remaining concessional cap: $remaining"
```

### Export All Super Balances

```bash
xplan super list --client CLI001 --format json | \
  jq '[.[] | {fund: .fund_name, balance: .balance}]'
```

### Calculate Total Super Balance

```bash
xplan super list --client CLI001 --format json | \
  jq '[.[] | .balance] | add'
```

### Get Funds with Low Balances

```bash
xplan super list --client CLI001 --format json | \
  jq '.[] | select(.balance < 50000) | {id, fund_name, balance}'
```
