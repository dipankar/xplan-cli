# MCP Resources

Resources are data endpoints that AI agents can read via URI.

## Resource URIs

All resources use the `xplan://` URI scheme.

### Client List

```
xplan://clients
```

Returns a list of all clients.

**Response:**

```json
{
  "clients": [
    {
      "id": "CLI001",
      "first_name": "John",
      "last_name": "Smith",
      "status": "active"
    },
    {
      "id": "CLI002",
      "first_name": "Jane",
      "last_name": "Doe",
      "status": "active"
    }
  ],
  "total": 2
}
```

---

### Client Profile

```
xplan://client/{id}
```

Returns detailed client profile.

**Example:** `xplan://client/CLI001`

**Response:**

```json
{
  "id": "CLI001",
  "first_name": "John",
  "last_name": "Smith",
  "email": "john.smith@example.com",
  "phone": "+61 400 123 456",
  "date_of_birth": "1980-05-15",
  "status": "active",
  "adviser_id": "ADV001",
  "created_at": "2020-01-15T10:00:00Z",
  "updated_at": "2024-01-15T14:30:00Z"
}
```

---

### Client Portfolio

```
xplan://client/{id}/portfolio
```

Returns client's portfolio summary.

**Example:** `xplan://client/CLI001/portfolio`

**Response:**

```json
{
  "client_id": "CLI001",
  "total_value": 450000,
  "portfolios": [
    {
      "id": "PF001",
      "name": "Growth Portfolio",
      "value": 450000,
      "holdings": [
        {
          "code": "VAS.AX",
          "name": "Vanguard Australian Shares ETF",
          "units": 1500,
          "price": 95.50,
          "value": 143250,
          "weight": 31.8
        },
        {
          "code": "VGS.AX",
          "name": "Vanguard MSCI International",
          "units": 800,
          "price": 120.00,
          "value": 96000,
          "weight": 21.3
        }
      ],
      "allocation": {
        "australian_equities": 31.8,
        "international_equities": 21.3,
        "fixed_interest": 28.6,
        "cash": 18.3
      }
    }
  ]
}
```

---

### Client Insurance

```
xplan://client/{id}/insurance
```

Returns client's insurance coverage.

**Example:** `xplan://client/CLI001/insurance`

**Response:**

```json
{
  "client_id": "CLI001",
  "summary": {
    "life_cover": 1000000,
    "tpd_cover": 500000,
    "income_monthly": 10000,
    "trauma_cover": 250000,
    "total_annual_premium": 4100
  },
  "policies": [
    {
      "id": "POL001",
      "type": "life",
      "insurer": "AIA Australia",
      "cover_amount": 1000000,
      "annual_premium": 1200,
      "status": "active",
      "start_date": "2020-01-01",
      "renewal_date": "2025-01-01"
    },
    {
      "id": "POL002",
      "type": "tpd",
      "insurer": "AIA Australia",
      "cover_amount": 500000,
      "annual_premium": 800,
      "status": "active"
    }
  ]
}
```

---

### Client Superannuation

```
xplan://client/{id}/super
```

Returns client's superannuation details.

**Example:** `xplan://client/CLI001/super`

**Response:**

```json
{
  "client_id": "CLI001",
  "total_balance": 575000,
  "funds": [
    {
      "id": "SF001",
      "fund_name": "Australian Super",
      "product": "Choice Income",
      "balance": 450000,
      "as_at_date": "2024-03-01",
      "investment_options": [
        {
          "name": "Balanced",
          "allocation_percent": 60
        },
        {
          "name": "Growth",
          "allocation_percent": 40
        }
      ],
      "insurance_in_super": {
        "death": 500000,
        "tpd": 500000,
        "income": 5000
      }
    },
    {
      "id": "SF002",
      "fund_name": "REST Super",
      "product": "Core Strategy",
      "balance": 125000
    }
  ],
  "contribution_caps": {
    "financial_year": "2024",
    "concessional": {
      "cap": 27500,
      "used": 15000,
      "remaining": 12500
    },
    "non_concessional": {
      "cap": 110000,
      "used": 0,
      "remaining": 110000
    },
    "bring_forward": {
      "available": true,
      "years": 3,
      "total_available": 330000
    }
  }
}
```

---

### Client Risk Profile

```
xplan://client/{id}/risk
```

Returns client's risk profile.

**Example:** `xplan://client/CLI001/risk`

**Response:**

```json
{
  "client_id": "CLI001",
  "profile": "balanced",
  "description": "Moderate growth with stability",
  "assessment": {
    "date": "2024-01-15",
    "questionnaire_score": 72,
    "assessor": "ADV001"
  },
  "time_horizon_years": 10,
  "allocation": {
    "growth_percent": 60,
    "defensive_percent": 40,
    "breakdown": {
      "australian_equities": 25,
      "international_equities": 25,
      "property": 10,
      "fixed_interest": 30,
      "cash": 10
    }
  },
  "notes": "Annual review completed. Client comfortable with current allocation."
}
```

---

### Client Documents

```
xplan://client/{id}/documents
```

Returns client's documents.

**Example:** `xplan://client/CLI001/documents`

**Response:**

```json
{
  "client_id": "CLI001",
  "documents": [
    {
      "id": "DOC001",
      "name": "Statement of Advice 2024",
      "type": "soa",
      "category": "advice",
      "size_bytes": 250000,
      "mime_type": "application/pdf",
      "created_at": "2024-01-15T10:30:00Z",
      "created_by": "ADV001"
    },
    {
      "id": "DOC002",
      "name": "Portfolio Review Q4 2023",
      "type": "report",
      "category": "review",
      "size_bytes": 180000,
      "mime_type": "application/pdf",
      "created_at": "2024-01-10T14:00:00Z"
    }
  ],
  "total": 2
}
```

## Resource Templates

Resources can have URI templates with parameters:

| Template | Parameters |
|----------|------------|
| `xplan://client/{id}` | `id` - Client ID |
| `xplan://client/{id}/portfolio` | `id` - Client ID |
| `xplan://client/{id}/insurance` | `id` - Client ID |
| `xplan://client/{id}/super` | `id` - Client ID |
| `xplan://client/{id}/risk` | `id` - Client ID |
| `xplan://client/{id}/documents` | `id` - Client ID |

## Content Type

All resources return JSON with MIME type:

```
application/json
```

## Error Responses

Resource errors return standard error format:

```json
{
  "error": {
    "code": "not_found",
    "message": "Client CLI999 not found",
    "uri": "xplan://client/CLI999"
  }
}
```

## Caching

Resources may be cached by MCP clients. Cache headers:

| Resource | Cache Duration |
|----------|----------------|
| `xplan://clients` | 5 minutes |
| `xplan://client/{id}` | 5 minutes |
| `xplan://client/{id}/portfolio` | 1 minute |
| `xplan://client/{id}/insurance` | 5 minutes |
| `xplan://client/{id}/super` | 5 minutes |
| `xplan://client/{id}/risk` | 5 minutes |
| `xplan://client/{id}/documents` | 5 minutes |
