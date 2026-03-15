# migros-cli

Search [Migros](https://www.migros.ch/) products, prices, and promotions from the command line. Designed for AI agents and humans.

No API key or authentication required. All prices in CHF.

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/SeverinAlexB/migros-cli/master/install.sh | sh
```

Downloads the latest binary to `/usr/local/bin`. Run again to update.

### Build from source

Requires [Rust](https://rustup.rs/) 1.85+.

```bash
git clone https://github.com/SeverinAlexB/migros-cli.git
cd migros-cli
cargo install --path .
```

## Usage

```
migros-cli <command> [options]
```

### Search products

```bash
migros-cli search "milk"
migros-cli search "chocolate" --limit 10
migros-cli search "bread" --sort price-asc
migros-cli search "Milch" --lang de
```

| Flag | Description | Default |
|------|-------------|---------|
| `--limit <n>` | Max results (1-100) | 20 |
| `--sort <method>` | `relevance`, `price-asc`, `price-desc` | relevance |

Example output:

```
## Migros: "milk" (showing 5 of 604)

### 1. Whole Milk
- **Brand:** Migros Bio
- **Price:** CHF 1.85
- **Unit price:** 0.19/100ml
- **Category:** Fresh & pasteurised milk
- **Rating:** 4.5/5 (749 reviews)
- **ID:** 100006357
- **URL:** https://www.migros.ch/en/product/204003200000
```

### Get product details

```bash
migros-cli product 100006357
migros-cli product "https://www.migros.ch/en/product/204003200000"
migros-cli product 100006357 --section nutrition
migros-cli product 100006357 --section ingredients
```

Accepts numeric product IDs or full migros.ch URLs.

| Flag | Description | Default |
|------|-------------|---------|
| `--section <name>` | `overview`, `nutrition`, `ingredients`, `description` | all |

### Browse promotions

```bash
migros-cli promotions
migros-cli promotions "chocolate" --limit 10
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

## Configuration

Priority: CLI flags > environment variables > config file > defaults.

Config file: `~/.config/migros-cli/config.toml`

```toml
lang = "de"
```

Environment variables:

- `MIGROS_LANG` — default language (`en`, `de`, `fr`, `it`)

## Caching

Results are cached locally to reduce API calls:

- **Search:** 1 hour
- **Product:** 24 hours
- **Promotions:** 1 hour

Cache location: `~/Library/Caches/migros-cli/` (macOS) or `~/.cache/migros-cli/` (Linux).

Cached results show a "Data from" timestamp. Use `--no-cache` to bypass.

## How it works

migros-cli uses Migros's internal web APIs (the same ones powering migros.ch):

1. Obtains a guest authentication token
2. Searches products via the OneSearch API
3. Fetches product details via the Product Display API
4. Browses promotions via the Promotion Search API

Cross-process rate limiting and token sharing (via file locking) ensure safe parallel usage by AI agents.

## Claude Code Skill

This project includes a Claude Code skill for AI agent integration.

```
/install-plugin migros-agent@SeverinAlexB/migros-cli
```

The agent can then answer questions like:

- *"Find me the cheapest milk at Migros"*
- *"What are the nutrition facts for this product?"*
- *"What promotions does Migros have this week?"*
- *"Compare yogurt options by price"*

Requires the `migros-cli` binary on your PATH.

## License

MIT
