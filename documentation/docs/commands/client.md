# client

Manage clients in IRESS Xplan.

## Overview

The `client` command provides full CRUD operations for Xplan clients, including search functionality and filtering options.

With `--format json` or `--format json-compact`, a successful `client create` or `client update` writes just the returned client object to stdout. Table output includes the success message before the client details.

## Subcommands

### list

List all clients.

```bash
xplan client list [OPTIONS]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--status <STATUS>` | Filter by status: active, archived, prospect, deceased | all |
| `--adviser <ID>` | Filter by adviser ID | - |
| `--include-archived` | Include archived clients | false |
| `--limit <N>` | Maximum results | 50 |

**Examples:**

```bash
# List all active clients
xplan client list

# List prospects only
xplan client list --status prospect

# List clients for a specific adviser
xplan client list --adviser ADV001

# Include archived clients
xplan client list --include-archived --limit 100
```

### get

Get detailed information for a specific client.

```bash
xplan client get <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID to retrieve |

**Options:**

| Option | Description |
|--------|-------------|
| `--include <LIST>` | Include related data (comma-separated) |

**Include Options:**

- `portfolio` - Portfolio summary
- `insurance` - Insurance policies
- `super` - Superannuation funds
- `risk` - Risk profile

**Examples:**

```bash
# Basic client details
xplan client get CLI001

# Include portfolio data
xplan client get CLI001 --include portfolio

# Include multiple related data
xplan client get CLI001 --include portfolio,insurance,super,risk

# Output as JSON
xplan client get CLI001 --include portfolio --format json
```

### search

Search for clients by name, email, or other criteria.

```bash
xplan client search <QUERY> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<QUERY>` | Search query string |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--fields <LIST>` | Specific fields to search (comma-separated) | all |
| `--limit <N>` | Maximum results | 20 |

**Searchable Fields:**

- `name` - First and last name
- `email` - Email address
- `phone` - Phone number
- `address` - Address fields

**Examples:**

```bash
# Search by name
xplan client search "John Smith"

# Search by email
xplan client search "john@example.com" --fields email

# Search with limit
xplan client search "Smith" --limit 5

# Output IDs only for scripting
xplan client search "Smith" --format minimal
```

### create

Create a new client.

```bash
xplan client create [OPTIONS]
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `--first-name <NAME>` | First name | Yes |
| `--last-name <NAME>` | Last name | Yes |
| `--email <EMAIL>` | Email address | No |
| `--phone <PHONE>` | Phone number | No |
| `--dob <DATE>` | Date of birth (YYYY-MM-DD) | No |
| `--adviser <ID>` | Adviser ID | No |

**Examples:**

```bash
# Create with required fields only
xplan client create --first-name John --last-name Smith

# Create with full details
xplan client create \
  --first-name John \
  --last-name Smith \
  --email john.smith@example.com \
  --phone "+61 400 123 456" \
  --dob 1980-05-15 \
  --adviser ADV001
```

### update

Update an existing client.

```bash
xplan client update <CLIENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<CLIENT_ID>` | The client ID to update |

**Options:**

| Option | Description |
|--------|-------------|
| `--first-name <NAME>` | Update first name |
| `--last-name <NAME>` | Update last name |
| `--email <EMAIL>` | Update email |
| `--phone <PHONE>` | Update phone number |
| `--status <STATUS>` | Update status: active, archived |

**Examples:**

```bash
# Update email
xplan client update CLI001 --email newemail@example.com

# Update multiple fields
xplan client update CLI001 \
  --phone "+61 400 999 888" \
  --status active

# Archive a client
xplan client update CLI001 --status archived
```

## Output Examples

### Table Format (Default)

```
┌──────────┬────────────┬───────────┬──────────────────────────┬──────────┐
│ ID       │ First Name │ Last Name │ Email                    │ Status   │
├──────────┼────────────┼───────────┼──────────────────────────┼──────────┤
│ CLI001   │ John       │ Smith     │ john.smith@example.com   │ Active   │
│ CLI002   │ Jane       │ Doe       │ jane.doe@example.com     │ Active   │
│ CLI003   │ Bob        │ Wilson    │ bob.wilson@example.com   │ Prospect │
└──────────┴────────────┴───────────┴──────────────────────────┴──────────┘
```

### JSON Format

```json
[
  {
    "id": "CLI001",
    "first_name": "John",
    "last_name": "Smith",
    "email": "john.smith@example.com",
    "status": "active"
  }
]
```

### Minimal Format (IDs only)

```
CLI001
CLI002
CLI003
```

## Scripting Examples

### Get Client ID by Name

```bash
CLIENT_ID=$(xplan client search "John Smith" --format minimal | head -1)
```

### Export All Clients to CSV

```bash
xplan client list --limit 1000 --format csv > clients.csv
```

### Process Clients in Loop

```bash
for id in $(xplan client list --format minimal); do
  echo "Processing client: $id"
  xplan client get "$id" --format json > "client_$id.json"
done
```

### Check Client Exists

```bash
if xplan client get CLI001 --format minimal &>/dev/null; then
  echo "Client exists"
else
  echo "Client not found"
fi
```
