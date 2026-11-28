# portfolio

Manage investment portfolios in IRESS Xplan.

## Overview

The `portfolio` command provides access to client portfolios, holdings, transactions, and performance data.

## Subcommands

### list

List all portfolios for a client.

```bash
xplan portfolio list --client <CLIENT_ID>
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `--client <ID>` | Client ID | Yes |

**Example:**

```bash
xplan portfolio list --client CLI001
```

### get

Get detailed portfolio information.

```bash
xplan portfolio get <PORTFOLIO_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<PORTFOLIO_ID>` | The portfolio ID |

**Options:**

| Option | Description |
|--------|-------------|
| `--include <LIST>` | Include: holdings, transactions |

**Examples:**

```bash
# Basic portfolio details
xplan portfolio get PF001

# Include holdings
xplan portfolio get PF001 --include holdings

# Include both holdings and transactions
xplan portfolio get PF001 --include holdings,transactions
```

### holdings

Get portfolio holdings with current valuations.

```bash
xplan portfolio holdings <PORTFOLIO_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<PORTFOLIO_ID>` | The portfolio ID |

**Options:**

| Option | Description |
|--------|-------------|
| `--date <DATE>` | As-of date (YYYY-MM-DD) |

**Examples:**

```bash
# Current holdings
xplan portfolio holdings PF001

# Holdings as of a specific date
xplan portfolio holdings PF001 --date 2024-01-31

# Output as CSV for Excel
xplan portfolio holdings PF001 --format csv > holdings.csv
```

### transactions

Get portfolio transactions.

```bash
xplan portfolio transactions <PORTFOLIO_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<PORTFOLIO_ID>` | The portfolio ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--start <DATE>` | Start date (YYYY-MM-DD) | - |
| `--end <DATE>` | End date (YYYY-MM-DD) | - |
| `--limit <N>` | Maximum results | 50 |

**Examples:**

```bash
# Recent transactions
xplan portfolio transactions PF001

# Transactions in date range
xplan portfolio transactions PF001 \
  --start 2024-01-01 \
  --end 2024-03-31

# All transactions for the year
xplan portfolio transactions PF001 \
  --start 2024-01-01 \
  --end 2024-12-31 \
  --limit 500
```

### performance

Get portfolio performance metrics.

```bash
xplan portfolio performance <PORTFOLIO_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<PORTFOLIO_ID>` | The portfolio ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--period <PERIOD>` | Period: 1y, 3y, 5y, ytd | 1y |

**Examples:**

```bash
# 1-year performance (default)
xplan portfolio performance PF001

# Year-to-date performance
xplan portfolio performance PF001 --period ytd

# 3-year performance
xplan portfolio performance PF001 --period 3y
```

## Output Examples

### Holdings Table

```
┌─────────┬──────────────────────────┬──────────┬────────────┬─────────────┐
│ Code    │ Name                     │ Units    │ Price      │ Value       │
├─────────┼──────────────────────────┼──────────┼────────────┼─────────────┤
│ VAS.AX  │ Vanguard Australian Shar │ 1,500.00 │ $95.50     │ $143,250.00 │
│ VGS.AX  │ Vanguard MSCI Index Inte │ 800.00   │ $120.00    │ $96,000.00  │
│ VAF.AX  │ Vanguard Australian Fixe │ 2,000.00 │ $48.25     │ $96,500.00  │
├─────────┼──────────────────────────┼──────────┼────────────┼─────────────┤
│         │                    Total │          │            │ $335,750.00 │
└─────────┴──────────────────────────┴──────────┴────────────┴─────────────┘
```

### Performance Output

```
Portfolio Performance: PF001
============================
Period: 1 Year

Return:          8.52%
Benchmark:       7.85%
Alpha:           0.67%

Volatility:      12.3%
Sharpe Ratio:    0.69
Max Drawdown:    -5.2%
```

## Scripting Examples

### Export Portfolio Summary

```bash
# Get all portfolios with holdings
for pf_id in $(xplan portfolio list --client CLI001 --format minimal); do
  xplan portfolio holdings "$pf_id" --format json > "portfolio_${pf_id}.json"
done
```

### Calculate Total Portfolio Value

```bash
xplan portfolio holdings PF001 --format json | \
  jq '[.[] | .value] | add'
```

### Get Transactions for Multiple Portfolios

```bash
xplan portfolio list --client CLI001 --format minimal | while read pf_id; do
  echo "=== Portfolio: $pf_id ==="
  xplan portfolio transactions "$pf_id" --start 2024-01-01
done
```
