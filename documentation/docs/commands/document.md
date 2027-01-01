# document

Manage documents in IRESS Xplan.

## Overview

The `document` command provides full document management capabilities including listing, uploading, downloading, and deleting documents.

In `json` and `json-compact` formats, a successful upload or delete returns one object with `status` set to `"success"` and a `message` string.

## Subcommands

### list

List documents with optional filtering.

```bash
xplan document list [OPTIONS]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--client <ID>` | Filter by client ID | - |
| `-t, --type <TYPE>` | Filter by document type | - |
| `--limit <N>` | Maximum results | 50 |

**Document Types:**

- `soa` - Statement of Advice
- `fsg` - Financial Services Guide
- `rop` - Record of Advice
- `invoice` - Invoice
- `contract` - Contract
- `id` - Identification document
- `other` - Other documents

**Examples:**

```bash
# List all documents
xplan document list

# List documents for a client
xplan document list --client CLI001

# Filter by type
xplan document list --client CLI001 --type soa

# Limit results
xplan document list --limit 100
```

### get

Get document details.

```bash
xplan document get <DOCUMENT_ID>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<DOCUMENT_ID>` | The document ID |

**Example:**

```bash
xplan document get DOC001
```

### upload

Upload a document.

```bash
xplan document upload <CLIENT_ID> [OPTIONS]
```

**Options:**

| Option | Description | Required |
|--------|-------------|----------|
| `<CLIENT_ID>` (positional) | Client ID | Yes |
| `--file <PATH>` | Path to file | Yes |
| `-t, --type <TYPE>` | Document type | Yes |
| `--name <NAME>` | Document name/title | No |
| `--description <DESC>` | Document description | No |
| `--category <CAT>` | Document category | No |

**Examples:**

```bash
# Upload with required options
xplan document upload \
  CLI001 \
  --file ./soa_2024.pdf \
  --type soa

# Upload with full metadata
xplan document upload \
  CLI001 \
  --file ./soa_2024.pdf \
  --type soa \
  --name "Statement of Advice 2024" \
  --description "Annual review SOA" \
  --category "advice"
```

### download

Download a document.

```bash
xplan document download <DOCUMENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<DOCUMENT_ID>` | The document ID |

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-o, --output <PATH>` | Output directory | Current directory |

**Examples:**

```bash
# Download to current directory
xplan document download DOC001

# Download to specific directory
xplan document download DOC001 --output ./downloads/
```

### delete

Delete a document.

```bash
xplan document delete <DOCUMENT_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<DOCUMENT_ID>` | The document ID |

**Options:**

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

**Examples:**

```bash
# Delete with confirmation
xplan document delete DOC001

# Delete without confirmation
xplan document delete DOC001 --force
```

## Output Examples

### Document List

```
┌──────────┬────────────────────────────┬──────────┬────────────┬─────────────┐
│ ID       │ Name                       │ Type     │ Client     │ Created     │
├──────────┼────────────────────────────┼──────────┼────────────┼─────────────┤
│ DOC001   │ Statement of Advice 2024   │ SOA      │ CLI001     │ 2024-01-15  │
│ DOC002   │ Portfolio Review Q4        │ Other    │ CLI001     │ 2024-01-10  │
│ DOC003   │ Insurance Summary          │ Other    │ CLI001     │ 2023-12-20  │
│ DOC004   │ Fee Disclosure 2023        │ Invoice  │ CLI001     │ 2023-12-01  │
└──────────┴────────────────────────────┴──────────┴────────────┴─────────────┘
```

### Document Details

```
Document: DOC001
================
Name:        Statement of Advice 2024
Type:        SOA
Client:      CLI001 (John Smith)
Category:    Advice
Description: Annual review Statement of Advice

File Information
----------------
Filename:    soa_2024.pdf
Size:        2.5 MB
MIME Type:   application/pdf
Created:     2024-01-15 10:30:00
Modified:    2024-01-15 10:30:00
Created By:  ADV001 (Jane Adviser)
```

### Upload Result

```
Document uploaded successfully!

ID:       DOC005
Name:     Statement of Advice 2024
Type:     SOA
Client:   CLI001
Size:     2.5 MB
Path:     /documents/CLI001/DOC005.pdf
```

## Scripting Examples

### Batch Upload Documents

```bash
for file in ./documents/*.pdf; do
  filename=$(basename "$file" .pdf)
  xplan document upload \
    CLI001 \
    --file "$file" \
    --type other \
    --name "$filename"
done
```

### Download All Documents for Client

```bash
mkdir -p ./downloads/CLI001
for doc_id in $(xplan document list --client CLI001 --format minimal); do
  xplan document download "$doc_id" --output ./downloads/CLI001/
done
```

### List Documents by Type

```bash
xplan document list --type soa --format csv > soa_documents.csv
```

### Find Large Documents

```bash
xplan document list --format json | \
  jq '.[] | select(.size_bytes > 10000000) | {id, name, size_mb: (.size_bytes / 1048576)}'
```

### Delete Old Documents

```bash
# Delete documents older than 2 years (be careful!)
old_docs=$(xplan document list --format json | \
  jq -r '.[] | select(.created_at < "2022-01-01") | .id')

for doc_id in $old_docs; do
  echo "Deleting $doc_id..."
  xplan document delete "$doc_id" --force
done
```

## Supported File Types

xplan-cli auto-detects MIME types for common file formats:

| Extension | MIME Type |
|-----------|-----------|
| `.pdf` | application/pdf |
| `.doc` | application/msword |
| `.docx` | application/vnd.openxmlformats-officedocument.wordprocessingml.document |
| `.xls` | application/vnd.ms-excel |
| `.xlsx` | application/vnd.openxmlformats-officedocument.spreadsheetml.sheet |
| `.png` | image/png |
| `.jpg` | image/jpeg |
| `.txt` | text/plain |
