---
name: migros-agent
description: "Query Migros product data using the migros-cli command-line tool. Use when the user asks about Migros products, prices, promotions, nutrition, or anything related to Migros — including searching for products, comparing options, checking ingredients or nutrition facts, finding prices, or browsing current deals. Triggers include questions like 'Find me milk at Migros', 'What's the price of butter?', 'What promotions does Migros have?', 'Compare yogurt options', 'Is this product available?', or 'Show me the nutrition info for this product'."
---

# Migros Agent

Query Migros Switzerland product data using the `migros-cli` command-line tool.

## Commands

### search

Search for products on Migros.

```bash
migros-cli search "milk"
migros-cli search "chocolate" --limit 10
migros-cli search "bread" --sort price-asc
migros-cli search "Milch" --lang de --limit 5
```

| Flag | Description | Default |
|------|-------------|---------|
| `--limit <n>` | Max results (1-100) | 20 |
| `--sort <method>` | `relevance`, `price-asc`, `price-desc` | relevance |

### product

Get detailed product information by ID or URL.

```bash
migros-cli product 100006357
migros-cli product "https://www.migros.ch/en/product/204003200000"
migros-cli product 100006357 --section nutrition
migros-cli product 100006357 --section ingredients
```

| Flag | Description | Default |
|------|-------------|---------|
| `--section <name>` | `overview`, `nutrition`, `ingredients`, `description` | all |

### promotions

Browse current Migros promotions and discounts.

```bash
migros-cli promotions
migros-cli promotions "chocolate" --limit 10
migros-cli promotions --limit 5
```

| Flag | Description | Default |
|------|-------------|---------|
| `--limit <n>` | Max results (1-100) | 20 |

### Global flags

| Flag | Description | Default |
|------|-------------|---------|
| `--lang <code>` | Language: `en`, `de`, `fr`, `it` | en |
| `--no-cache` | Bypass local cache | false |
| `--json` | Output raw JSON | false |
| `--debug` | Verbose logging to stderr | false |

## Workflows

### 1. Find and compare products

```bash
# Search for options
migros-cli search "yogurt" --limit 10 --sort price-asc

# Get details on specific products
migros-cli product <id1>
migros-cli product <id2>
```

### 2. Check nutrition facts

```bash
migros-cli product <id> --section nutrition
```

### 3. Find current deals

```bash
migros-cli promotions --limit 20
migros-cli promotions "coffee"
```

### 4. Compare prices

```bash
migros-cli search "butter" --sort price-asc --limit 10
```

### 5. Get product details in another language

```bash
migros-cli product <id> --lang de
migros-cli search "Brot" --lang de
```

## Tips

- Product IDs from search results can be used directly with the `product` command
- Product URLs from migros.ch website also work with the `product` command
- Use `--json` for structured data processing
- Use `--sort price-asc` to find the cheapest options
- All prices are in CHF (Swiss Francs)
- Results are cached locally (search: 1h, product: 24h, promotions: 1h)
- Use `--no-cache` to force fresh data
