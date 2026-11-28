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

> "Generate a client summary report for CLI001"

Claude uses `generate_report`:
```json
{
  "name": "generate_report",
  "arguments": {
    "client_id": "CLI001",
    "report_type": "client_summary",
    "format": "pdf"
  }
}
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

## HTTP API Examples

If using HTTP transport:

### Start Server

```bash
xplan mcp serve --transport http --port 3000
```

### Search Clients

```bash
curl -X POST http://localhost:3000/tools/search_clients \
  -H "Content-Type: application/json" \
  -d '{"query": "Smith", "limit": 10}'
```

### Get Client Details

```bash
curl -X POST http://localhost:3000/tools/get_client_details \
  -H "Content-Type: application/json" \
  -d '{"client_id": "CLI001", "include": ["portfolio", "insurance"]}'
```

### Get Resource

```bash
curl http://localhost:3000/resources/xplan://client/CLI001/portfolio
```

### Update Risk Profile

```bash
curl -X POST http://localhost:3000/tools/update_risk_profile \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "CLI001",
    "profile": "balanced",
    "notes": "Updated via API"
  }'
```

### Generate Report

```bash
curl -X POST http://localhost:3000/tools/generate_report \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "CLI001",
    "report_type": "client_summary",
    "format": "json"
  }'
```

## Scripting with MCP

### Python Integration

```python
import requests
import json

MCP_URL = "http://localhost:3000"

def search_clients(query, limit=20):
    """Search for clients using MCP."""
    response = requests.post(
        f"{MCP_URL}/tools/search_clients",
        json={"query": query, "limit": limit}
    )
    return response.json()

def get_client_portfolio(client_id):
    """Get client portfolio via MCP resource."""
    response = requests.get(
        f"{MCP_URL}/resources/xplan://client/{client_id}/portfolio"
    )
    return response.json()

def update_risk_profile(client_id, profile, notes=None):
    """Update client risk profile."""
    args = {"client_id": client_id, "profile": profile}
    if notes:
        args["notes"] = notes

    response = requests.post(
        f"{MCP_URL}/tools/update_risk_profile",
        json=args
    )
    return response.json()

# Example usage
clients = search_clients("Smith")
for client in clients["clients"]:
    portfolio = get_client_portfolio(client["id"])
    print(f"{client['first_name']} {client['last_name']}: ${portfolio['total_value']}")
```

### Node.js Integration

```javascript
const axios = require('axios');

const MCP_URL = 'http://localhost:3000';

async function searchClients(query, limit = 20) {
  const response = await axios.post(`${MCP_URL}/tools/search_clients`, {
    query,
    limit
  });
  return response.data;
}

async function getClientPortfolio(clientId) {
  const response = await axios.get(
    `${MCP_URL}/resources/xplan://client/${clientId}/portfolio`
  );
  return response.data;
}

async function generateReport(clientId, reportType, format = 'pdf') {
  const response = await axios.post(`${MCP_URL}/tools/generate_report`, {
    client_id: clientId,
    report_type: reportType,
    format
  });
  return response.data;
}

// Example usage
async function main() {
  const clients = await searchClients('Smith');

  for (const client of clients.clients) {
    const portfolio = await getClientPortfolio(client.id);
    console.log(`${client.first_name} ${client.last_name}: $${portfolio.total_value}`);
  }
}

main();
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
