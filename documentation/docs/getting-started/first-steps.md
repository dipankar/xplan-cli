# First Steps

Now that you have xplan-cli installed and authenticated, let's explore the core functionality.

## Understanding the Command Structure

xplan-cli uses a hierarchical command structure:

```
xplan <command> <subcommand> [options] [arguments]
```

Get help at any level:

```bash
xplan --help              # Top-level help
xplan client --help       # Command help
xplan client list --help  # Subcommand help
```

## Working with Clients

### Listing Clients

```bash
# List all active clients
xplan client list

# Filter by status
xplan client list --status prospect
xplan client list --status archived

# Filter by adviser
xplan client list --adviser ADV001

# Combine filters
xplan client list --status active --adviser ADV001 --limit 20
```

### Searching Clients

```bash
# Search by name
xplan client search "John Smith"

# Search specific fields
xplan client search "john@example.com" --fields email

# Limit results
xplan client search "Smith" --limit 5
```

### Client Details

```bash
# Basic details
xplan client get CLI001

# Include portfolio data
xplan client get CLI001 --include portfolio

# Include multiple related data
xplan client get CLI001 --include portfolio,insurance,super,risk
```

## Working with Portfolios

```bash
# List client portfolios
xplan portfolio list --client CLI001

# Get portfolio details with holdings
xplan portfolio get PF001 --include holdings

# View holdings as of a specific date
xplan portfolio holdings PF001 --date 2024-01-31

# Get transactions
xplan portfolio transactions PF001 --start 2024-01-01 --end 2024-03-31

# Portfolio performance
xplan portfolio performance PF001 --period 1y
```

## Working with Insurance

```bash
# List client insurance policies
xplan insurance list --client CLI001

# Get policy details
xplan insurance get POL001

# Filter by policy type
xplan insurance policies --type life

# Get coverage summary
xplan insurance coverage CLI001
```

## Working with Superannuation

```bash
# List super funds
xplan super list --client CLI001

# Get fund details
xplan super get SF001

# View contributions
xplan super contributions SF001 --year 2024

# Check contribution caps
xplan super caps CLI001 --year 2024

# View investment options
xplan super options SF001
```

## Working with Risk Profiles

```bash
# Get client risk profile
xplan risk get CLI001

# Update risk profile
xplan risk update CLI001 --profile balanced --notes "Annual review completed"

# List available risk options
xplan risk options
```

## Working with Documents

```bash
# List client documents
xplan document list --client CLI001

# Filter by type
xplan document list --client CLI001 --type soa

# Upload a document
xplan document upload --client-id CLI001 --file ./document.pdf --type soa --name "SOA 2024"

# Download a document
xplan document download DOC001 --output ./downloads/

# Delete a document
xplan document delete DOC001 --force
```

## Generating Reports

```bash
# Client summary report
xplan report client-summary CLI001

# Portfolio valuation
xplan report portfolio-valuation CLI001 --date 2024-03-31

# Fee disclosure statement
xplan report fee-disclosure CLI001 --period annual

# Statement of Advice
xplan report soa CLI001 --adviser-name "Jane Adviser"

# Different output formats
xplan report client-summary CLI001 --report-format csv --output ./reports/
```

## Using Mock Mode

For testing without API access:

```bash
# Single command
xplan --mock client list

# Set for session
export XPLAN_MOCK=true
xplan client list
xplan portfolio list --client CLI001

# Or configure permanently
xplan config set mock.enabled true
```

## Scripting Examples

### Get Client ID by Name

```bash
CLIENT_ID=$(xplan client search "John Smith" --format minimal | head -1)
echo "Client ID: $CLIENT_ID"
```

### Export Clients to CSV

```bash
xplan client list --format csv > clients.csv
```

### Process Clients in Loop

```bash
for client_id in $(xplan client list --format minimal); do
    echo "Processing $client_id..."
    xplan client get "$client_id" --format json > "client_$client_id.json"
done
```

### Generate Reports for Multiple Clients

```bash
for client_id in CLI001 CLI002 CLI003; do
    xplan report client-summary "$client_id" --output ./reports/
done
```

## Next Steps

- [Commands Reference](../commands/index.md) - Detailed command documentation
- [Configuration Guide](../configuration/index.md) - Customize your setup
- [MCP Integration](../mcp-integration/index.md) - AI agent integration
- [Examples](../examples/index.md) - Real-world usage examples
