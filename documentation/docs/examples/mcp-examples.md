# MCP Examples

Examples of using xplan-cli with AI agents via MCP.

## Claude Desktop Workflows

### Basic Client Queries

Ask Claude natural language questions about clients:

> "Find all clients with the last name Smith"

Claude uses `search_clients` tool:
```json
{
  "name": "search_clients",
  "arguments": {"query": "Smith"}
}
```

> "Show me the details for client CLI001 including their portfolio"

Claude uses `get_client_details` tool:
```json
{
  "name": "get_client_details",
  "arguments": {
    "client_id": "CLI001",
    "include": ["portfolio"]
  }
}
```

### Portfolio Analysis

> "What's the total portfolio value for John Smith?"

Claude will:
1. Search for John Smith
2. Get portfolio summary
3. Calculate and present the total

> "How are CLI001's investments allocated across asset classes?"

Claude fetches portfolio and analyzes allocation.

### Insurance Review

> "Does client CLI002 have adequate life insurance?"

Claude will:
1. Get client details (age, family situation)
2. Get insurance coverage
3. Provide analysis based on typical recommendations

### Superannuation Analysis

> "How much more can CLI001 contribute to super this year?"

Claude uses `get_superannuation_balance` to check caps:
```json
{
  "name": "get_superannuation_balance",
  "arguments": {"client_id": "CLI001"}
}
```

### Risk Profile Updates

> "Update CLI002's risk profile to growth with a note about the annual review"

Claude uses `update_risk_profile`:
```json
{
  "name": "update_risk_profile",
  "arguments": {
    "client_id": "CLI002",
    "profile": "growth",
    "notes": "Annual review completed - client comfortable with higher growth allocation"
  }
}
```

### Report Generation

Report generation is not exposed as an MCP tool yet. Generate reports with the CLI instead:

```bash
xplan report client-summary CLI001 --report-format pdf
```

## Complex Workflows

### Client Review Workflow

Ask Claude:

> "Help me prepare for CLI001's annual review. I need their current status, any changes since last year, and areas to discuss."

Claude will:

1. **Get client details** with all related data
2. **Analyze portfolio** for performance and allocation drift
3. **Check insurance** for gaps or changes needed
4. **Review super** contributions and cap usage
5. **Check risk profile** for review date
6. **Summarize** key points for discussion

### Portfolio Rebalancing Analysis

> "Analyze CLI002's portfolio against their risk profile and suggest any rebalancing needed"

Claude will:

1. Get current risk profile (target allocation)
2. Get current portfolio holdings
3. Calculate actual allocation
4. Identify drift from target
5. Suggest specific adjustments

### Multi-Client Comparison

> "Compare the insurance coverage between CLI001 and CLI002"

Claude will:

1. Get insurance coverage for both clients
2. Present side-by-side comparison
3. Highlight differences

## Scripting

The MCP server currently supports only the stdio transport (HTTP is not implemented). For scripts, call the CLI directly with JSON output:

```bash
xplan client search "Smith" --format json
xplan client get CLI001 --include portfolio,insurance --format json
xplan risk update CLI001 --profile balanced --notes "Updated via script"
```

## AI Prompts for Financial Planning

### Review Preparation Prompt

```
You are a financial planning assistant with access to Xplan via MCP.

For client {CLIENT_ID}:
1. Get their current details with all related data
2. Analyze their portfolio allocation vs risk profile
3. Check insurance coverage adequacy
4. Review super contribution status
5. Prepare a summary of key discussion points

Focus on actionable insights and flag any concerns.
```

### Insurance Needs Analysis Prompt

```
You are an insurance specialist assistant with Xplan MCP access.

For client {CLIENT_ID}:
1. Get their personal details (age, family status)
2. Get current insurance coverage
3. Compare coverage to industry benchmarks:
   - Life: 10x annual income
   - TPD: Debt + 5x income
   - Income: 75% of income
4. Identify any gaps or over-insurance
5. Provide recommendations
```

### Portfolio Review Prompt

```
You are an investment analysis assistant with Xplan MCP access.

For client {CLIENT_ID}:
1. Get their risk profile and target allocation
2. Get current portfolio holdings
3. Calculate actual allocation by asset class
4. Identify drift from target (flag if >5%)
5. Check recent performance
6. Suggest rebalancing if needed
```
