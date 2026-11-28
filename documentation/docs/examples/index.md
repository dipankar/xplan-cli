# Examples

Real-world examples and workflows for xplan-cli.

## Example Categories

### [Client Workflows](client-workflows.md)

Common client management tasks:

- Onboarding new clients
- Client review process
- Bulk client operations
- Data export/import

### [Portfolio Analysis](portfolio-analysis.md)

Portfolio management and analysis:

- Portfolio valuation snapshots
- Performance tracking
- Asset allocation analysis
- Transaction history

### [Report Generation](report-generation.md)

Automated report generation:

- Batch report generation
- Scheduled reports
- Custom report workflows
- Report distribution

### [MCP Examples](mcp-examples.md)

AI agent integration examples:

- Claude Desktop workflows
- Natural language queries
- Automated analysis
- AI-assisted reviews

## Quick Examples

### Search and Get Client

```bash
# Find client by name
CLIENT_ID=$(xplan client search "John Smith" --format minimal | head -1)

# Get full details
xplan client get "$CLIENT_ID" --include portfolio,insurance
```

### Export All Data

```bash
# Export clients to CSV
xplan client list --format csv > clients.csv

# Export portfolios to JSON
for client in $(xplan client list --format minimal); do
  xplan portfolio list --client "$client" --format json >> portfolios.jsonl
done
```

### Generate Reports for All Clients

```bash
mkdir -p ./reports
for client in $(xplan client list --format minimal); do
  xplan report client-summary "$client" --output ./reports/
done
```

### Quick Portfolio Check

```bash
# Get total portfolio value
xplan portfolio list --client CLI001 --format json | \
  jq '[.[].total_value] | add'
```

## Shell Integration

### Bash Aliases

Add to `~/.bashrc`:

```bash
# Quick client search
alias xc='xplan client'
alias xp='xplan portfolio'
alias xs='xplan super'

# Common operations
alias xcl='xplan client list'
alias xcs='xplan client search'

# JSON output
alias xcj='xplan --format json client'
```

### Zsh Functions

Add to `~/.zshrc`:

```zsh
# Get client by name
xget() {
  local id=$(xplan client search "$1" --format minimal | head -1)
  if [ -n "$id" ]; then
    xplan client get "$id" "${@:2}"
  else
    echo "Client not found: $1"
    return 1
  fi
}

# Generate all reports for client
xreports() {
  local client=$1
  local dir="./reports/$client"
  mkdir -p "$dir"
  xplan report client-summary "$client" --output "$dir"
  xplan report portfolio-valuation "$client" --output "$dir"
  xplan report fee-disclosure "$client" --output "$dir"
  echo "Reports saved to $dir"
}
```

### Fish Functions

Add to `~/.config/fish/config.fish`:

```fish
function xget
    set id (xplan client search $argv[1] --format minimal | head -1)
    if test -n "$id"
        xplan client get $id $argv[2..-1]
    else
        echo "Client not found: $argv[1]"
        return 1
    end
end
```
