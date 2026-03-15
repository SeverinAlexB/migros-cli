mod api;
mod cache;
mod cli;
mod config;
mod error;
mod model;
mod output;

use anyhow::Result;
use cache::{Cache, ttl};
use clap::Parser;
use cli::{Cli, Commands};
use config::AppConfig;
use tracing::debug;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Set up logging
    let log_level = if cli.debug { "debug" } else { "warn" };
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(log_level)),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let config = AppConfig::load(cli.lang, cli.no_cache, cli.json);
    debug!("Config loaded: {config:?}");

    let client = api::MigrosClient::new(&config.cache_dir, config.lang.as_api_param())?;
    let cache = Cache::new(&config.cache_dir)?;
    let lang = config.lang.as_api_param();

    match cli.command {
        Commands::Search {
            query,
            limit,
            sort,
        } => {
            let limit = limit.clamp(1, 100);
            let cache_key = format!("search:{}:{}:{}:{}", query, sort, lang, limit);

            if !config.no_cache
                && let Some((result, cached_at)) =
                    cache.get::<model::SearchResult>(&cache_key, ttl::SEARCH)
                {
                    debug!("Cache hit for search");
                    if config.json_output {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&result)?
                        );
                    } else {
                        print!(
                            "{}",
                            output::format_search_results(&result, Some(cached_at), lang)
                        );
                    }
                    return Ok(());
                }

            let result = api::search::search(&client, &query, limit, sort, lang).await?;

            if let Err(e) = cache.set(&cache_key, &result) {
                debug!("Cache write failed: {e}");
            }

            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                print!("{}", output::format_search_results(&result, None, lang));
            }
        }

        Commands::Product { id, section } => {
            let product_id = api::product::parse_product_id(&id)?;
            let cache_key = format!("product:{}:{}", product_id, lang);

            if !config.no_cache
                && let Some((product, cached_at)) =
                    cache.get::<model::ProductDetail>(&cache_key, ttl::PRODUCT)
                {
                    debug!("Cache hit for product");
                    if config.json_output {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&product)?
                        );
                    } else {
                        print!(
                            "{}",
                            output::format_product_detail(&product, section, Some(cached_at), lang)
                        );
                    }
                    return Ok(());
                }

            let product =
                api::product::get_product(&client, &product_id, lang).await?;

            if let Err(e) = cache.set(&cache_key, &product) {
                debug!("Cache write failed: {e}");
            }

            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&product)?);
            } else {
                print!("{}", output::format_product_detail(&product, section, None, lang));
            }
        }

        Commands::Promotions { query, limit } => {
            let limit = limit.clamp(1, 100);
            let cache_key = format!(
                "promotions:{}:{}:{}",
                query.as_deref().unwrap_or("all"),
                lang,
                limit
            );

            if !config.no_cache
                && let Some((result, cached_at)) =
                    cache.get::<model::PromotionResult>(&cache_key, ttl::PROMOTIONS)
                {
                    debug!("Cache hit for promotions");
                    if config.json_output {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&result)?
                        );
                    } else {
                        print!(
                            "{}",
                            output::format_promotions(&result, Some(cached_at), lang)
                        );
                    }
                    return Ok(());
                }

            let result = api::promotions::search_promotions(
                &client,
                query.as_deref(),
                limit,
                lang,
            )
            .await?;

            if let Err(e) = cache.set(&cache_key, &result) {
                debug!("Cache write failed: {e}");
            }

            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                print!("{}", output::format_promotions(&result, None, lang));
            }
        }
    }

    Ok(())
}
