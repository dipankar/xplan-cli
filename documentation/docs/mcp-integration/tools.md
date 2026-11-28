# MCP Tools

Tools are actions that AI agents can execute via the MCP protocol.

## Available Tools

### search_clients

Search for clients by name, email, or other criteria.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `query` | string | Yes | Search query |
| `status` | string | No | Filter: active, archived, prospect, deceased |
| `limit` | integer | No | Maximum results (default: 20) |

**Example:**

```json
{
  "name": "search_clients",
  "arguments": {
    "query": "Smith",
    "status": "active",
    "limit": 10
  }
}
```

**Response:**

```json
{
  "clients": [
    {
      "id": "CLI001",
      "first_name": "John",
      "last_name": "Smith",
      "email": "john.smith@example.com",
      "status": "active"
    }
  ],
  "total": 1
}
```

---

### get_client_details

Get full client profile with optional related data.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |
| `include` | array | No | Related data: portfolio, insurance, super, risk |

**Example:**

```json
{
  "name": "get_client_details",
  "arguments": {
    "client_id": "CLI001",
    "include": ["portfolio", "insurance"]
  }
}
```

**Response:**

```json
{
  "client": {
    "id": "CLI001",
    "first_name": "John",
    "last_name": "Smith",
    "email": "john.smith@example.com",
    "status": "active",
    "adviser_id": "ADV001"
  },
  "portfolio": {
    "total_value": 450000,
    "holdings": [...]
  },
  "insurance": {
    "total_life_cover": 1000000,
    "policies": [...]
  }
}
```

---

### get_portfolio_summary

Get portfolio holdings and current valuation.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |
| `include_transactions` | boolean | No | Include recent transactions |

**Example:**

```json
{
  "name": "get_portfolio_summary",
  "arguments": {
    "client_id": "CLI001",
    "include_transactions": true
  }
}
```

**Response:**

```json
{
  "portfolios": [
    {
      "id": "PF001",
      "name": "Growth Portfolio",
      "total_value": 450000,
      "holdings": [
        {
          "code": "VAS.AX",
          "name": "Vanguard Australian Shares",
          "units": 1500,
          "price": 95.50,
          "value": 143250
        }
      ],
      "recent_transactions": [...]
    }
  ],
  "total_portfolio_value": 450000
}
```

---

### get_insurance_coverage

Get client insurance coverage summary.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |

**Example:**

```json
{
  "name": "get_insurance_coverage",
  "arguments": {
    "client_id": "CLI001"
  }
}
```

**Response:**

```json
{
  "client_id": "CLI001",
  "life_cover": 1000000,
  "tpd_cover": 500000,
  "income_protection": {
    "monthly_benefit": 10000,
    "wait_period_days": 30,
    "benefit_period": "to_age_65"
  },
  "trauma_cover": 250000,
  "total_annual_premium": 4100,
  "policies": [
    {
      "id": "POL001",
      "type": "life",
      "insurer": "AIA Australia",
      "cover_amount": 1000000,
      "premium": 1200
    }
  ]
}
```

---

### get_superannuation_balance

Get super fund details and balances.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |

**Example:**

```json
{
  "name": "get_superannuation_balance",
  "arguments": {
    "client_id": "CLI001"
  }
}
```

**Response:**

```json
{
  "client_id": "CLI001",
  "total_super_balance": 575000,
  "funds": [
    {
      "id": "SF001",
      "fund_name": "Australian Super",
      "product": "Choice Income",
      "balance": 450000,
      "investment_options": [
        {"name": "Balanced", "allocation": 60}
      ]
    }
  ],
  "contribution_caps": {
    "concessional": {
      "cap": 27500,
      "used": 15000,
      "remaining": 12500
    },
    "non_concessional": {
      "cap": 110000,
      "used": 0,
      "remaining": 110000
    }
  }
}
```

---

### get_risk_profile

Get client risk profile assessment.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |

**Example:**

```json
{
  "name": "get_risk_profile",
  "arguments": {
    "client_id": "CLI001"
  }
}
```

**Response:**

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
  "notes": "Annual review completed"
}
```

---

### update_risk_profile

Update client risk profile.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |
| `profile` | string | Yes | Risk level (see below) |
| `notes` | string | No | Assessment notes |

**Profile Options:**

- `defensive`
- `conservative`
- `moderate`
- `balanced`
- `growth`
- `high_growth`
- `aggressive`

**Example:**

```json
{
  "name": "update_risk_profile",
  "arguments": {
    "client_id": "CLI001",
    "profile": "growth",
    "notes": "Client comfortable with higher volatility"
  }
}
```

**Response:**

```json
{
  "success": true,
  "client_id": "CLI001",
  "previous_profile": "balanced",
  "new_profile": "growth",
  "updated_at": "2024-03-01T10:30:00Z"
}
```

---

### generate_report

Generate a client report.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |
| `report_type` | string | Yes | Report type (see below) |
| `format` | string | No | Output format: pdf, csv, json (default: pdf) |

**Report Types:**

- `client_summary` - Client overview
- `portfolio_valuation` - Portfolio holdings and values
- `fee_disclosure` - Fee disclosure statement
- `soa` - Statement of Advice

**Example:**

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

**Response:**

```json
{
  "success": true,
  "report_type": "client_summary",
  "client_id": "CLI001",
  "format": "pdf",
  "file_path": "/tmp/CLI001_client_summary_2024-03-01.pdf",
  "size_bytes": 125000
}
```

---

### list_documents

List documents for a client.

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `client_id` | string | Yes | The client ID |
| `type` | string | No | Document type filter |
| `limit` | integer | No | Maximum results (default: 50) |

**Example:**

```json
{
  "name": "list_documents",
  "arguments": {
    "client_id": "CLI001",
    "type": "soa",
    "limit": 10
  }
}
```

**Response:**

```json
{
  "documents": [
    {
      "id": "DOC001",
      "name": "Statement of Advice 2024",
      "type": "soa",
      "created_at": "2024-01-15T10:30:00Z",
      "size_bytes": 250000
    }
  ],
  "total": 1
}
```

## Tool Schema

All tools follow the MCP tool schema format:

```json
{
  "name": "tool_name",
  "description": "Tool description",
  "inputSchema": {
    "type": "object",
    "properties": {
      "param_name": {
        "type": "string",
        "description": "Parameter description"
      }
    },
    "required": ["param_name"]
  }
}
```

## Error Handling

Tools return errors in a standard format:

```json
{
  "error": {
    "code": "not_found",
    "message": "Client CLI999 not found"
  }
}
```

Common error codes:

| Code | Description |
|------|-------------|
| `not_found` | Resource not found |
| `validation_error` | Invalid parameters |
| `auth_required` | Authentication needed |
| `permission_denied` | Insufficient permissions |
| `server_error` | Internal server error |
