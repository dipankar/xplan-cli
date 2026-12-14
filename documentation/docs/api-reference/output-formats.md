# Output Formats

xplan-cli supports five output formats for different use cases.

## Selecting Format

### Global Flag

```bash
xplan --format json client list
```

### Per-Command

```bash
xplan client list --format csv
```

!!! note
    Without `--format`, the default comes from `output.default_format` (or `XPLAN_OUTPUT_DEFAULT_FORMAT`), else `table`.

## Format Reference

### table (Default)

Human-readable tables with Unicode borders.

```bash
xplan client list --format table
```

**Output:**

```
┌──────────┬────────────┬───────────┬──────────────────────────┬──────────┐
│ ID       │ First Name │ Last Name │ Email                    │ Status   │
├──────────┼────────────┼───────────┼──────────────────────────┼──────────┤
│ CLI001   │ John       │ Smith     │ john.smith@example.com   │ Active   │
│ CLI002   │ Jane       │ Doe       │ jane.doe@example.com     │ Active   │
│ CLI003   │ Bob        │ Wilson    │ bob.wilson@example.com   │ Prospect │
└──────────┴────────────┴───────────┴──────────────────────────┴──────────┘
```

**Features:**

- UTF-8 box-drawing characters
- Column alignment
- Header row
- No ANSI colour in command output (`output.color` only affects log lines on stderr)

**Best for:** Interactive terminal use, human readability

---

### json

Pretty-printed JSON with indentation.

```bash
xplan client list --format json
```

**Output:**

```json
[
  {
    "id": "CLI001",
    "first_name": "John",
    "last_name": "Smith",
    "email": "john.smith@example.com",
    "status": "active",
    "created_at": "2020-01-15T10:00:00Z"
  },
  {
    "id": "CLI002",
    "first_name": "Jane",
    "last_name": "Doe",
    "email": "jane.doe@example.com",
    "status": "active",
    "created_at": "2021-03-20T14:30:00Z"
  }
]
```

**Features:**

- 2-space indentation
- Full data structure
- All fields included
- Configurable pretty-printing (see `output.pretty`)

**Best for:** Programmatic access, debugging, readable data inspection

---

### json-compact

Minified JSON without whitespace.

```bash
xplan client list --format json-compact
```

**Output:**

```json
[{"id":"CLI001","first_name":"John","last_name":"Smith","email":"john.smith@example.com","status":"active"},{"id":"CLI002","first_name":"Jane","last_name":"Doe","email":"jane.doe@example.com","status":"active"}]
```

**Features:**

- No whitespace
- Single line output
- Efficient for piping

**Best for:** Piping to `jq`, storage, transmission

**Example with jq:**

```bash
xplan client list --format json-compact | jq '.[] | .id'
```

---

### csv

Comma-separated values format.

```bash
xplan client list --format csv
```

**Output:**

```csv
id,first_name,last_name,email,status,created_at
CLI001,John,Smith,john.smith@example.com,active,2020-01-15T10:00:00Z
CLI002,Jane,Doe,jane.doe@example.com,active,2021-03-20T14:30:00Z
CLI003,Bob,Wilson,bob.wilson@example.com,prospect,2022-05-10T09:15:00Z
```

**Features:**

- Header row with column names
- RFC 4180 compliant
- Properly quoted strings with commas/newlines
- UTF-8 encoding

**Best for:** Spreadsheet import (Excel, Google Sheets), data analysis

**Example:**

```bash
xplan client list --format csv > clients.csv
# Open in Excel, Google Sheets, etc.
```

---

### minimal

IDs only, one per line.

```bash
xplan client list --format minimal
```

**Output:**

```
CLI001
CLI002
CLI003
```

**Features:**

- Just identifiers
- One per line
- No headers or decoration

**Best for:** Shell scripting, loops, piping

**Example:**

```bash
# Process each client
for client_id in $(xplan client list --format minimal); do
  echo "Processing $client_id"
  xplan client get "$client_id" --format json > "$client_id.json"
done
```

## Format Comparison

| Feature | table | json | json-compact | csv | minimal |
|---------|-------|------|--------------|-----|---------|
| Human readable | Yes | Yes | No | Partial | No |
| Full data | Yes | Yes | Yes | Yes | No (IDs only) |
| Parseable | No | Yes | Yes | Yes | Yes |
| Spreadsheet | No | No | No | Yes | No |
| Shell scripting | No | Partial | Yes | No | Yes |
| Colored | Yes | No | No | No | No |

## Scripting Patterns

### Get Single Value

```bash
# Get client email
xplan client get CLI001 --format json | jq -r '.email'
```

### Process List

```bash
# Export all client data
for id in $(xplan client list --format minimal); do
  xplan client get "$id" --format json >> all_clients.jsonl
done
```

### Filter and Transform

```bash
# Get active client IDs
xplan client list --format json | \
  jq -r '.[] | select(.status == "active") | .id'
```

### Export to CSV with Custom Columns

```bash
xplan client list --format json | \
  jq -r '["id","name","email"], (.[] | [.id, "\(.first_name) \(.last_name)", .email]) | @csv'
```

### Count Results

```bash
xplan client list --format json | jq 'length'
```

## Configuration

`output.pretty = false` (or `XPLAN_OUTPUT_PRETTY=false`) makes `json` output compact, like `json-compact`. `output.color = false` disables ANSI colour in log output on stderr.

Command output is the only thing written to stdout; logs, progress and errors go to stderr. In `json`/`json-compact` mode, errors are a single JSON object on stderr (see [Error Handling](error-handling.md)).

## Piping and Redirection

### To File

```bash
xplan client list --format csv > clients.csv
xplan client list --format json > clients.json
```

### To Another Command

```bash
xplan client list --format json-compact | jq '.'
xplan client list --format minimal | wc -l
```

### Suppress Color in Pipes

Colors are automatically disabled when output is not a TTY:

```bash
xplan client list | cat  # No colors
xplan client list        # Colors (if TTY)
```
