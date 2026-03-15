use clap::{Parser, Subcommand, ValueEnum};
use std::fmt;

#[derive(Parser, Debug)]
#[command(
    name = "migros-cli",
    version,
    about = "Search Migros products, prices, and promotions from the command line"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Language: en, de, fr, it
    #[arg(long, global = true, default_value = "en")]
    pub lang: Language,

    /// Bypass local cache
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Output raw JSON instead of Markdown
    #[arg(long, global = true)]
    pub json: bool,

    /// Verbose debug logging
    #[arg(long, global = true)]
    pub debug: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Search for products on Migros
    Search {
        /// Search query
        query: String,

        /// Maximum number of results (1-100)
        #[arg(long, default_value = "20")]
        limit: u32,

        /// Sort order: relevance, price-asc, price-desc
        #[arg(long, value_enum, default_value_t = SortOrder::Relevance)]
        sort: SortOrder,
    },

    /// Get detailed product information
    Product {
        /// Product ID or migros.ch URL
        id: String,

        /// Show only a specific section
        #[arg(long, value_enum)]
        section: Option<ProductSection>,
    },

    /// Search current promotions and discounts
    Promotions {
        /// Optional search query to filter promotions
        query: Option<String>,

        /// Maximum number of results (1-100)
        #[arg(long, default_value = "20")]
        limit: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortOrder {
    Relevance,
    PriceAsc,
    PriceDesc,
}

impl fmt::Display for SortOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SortOrder::Relevance => write!(f, "relevance"),
            SortOrder::PriceAsc => write!(f, "price-asc"),
            SortOrder::PriceDesc => write!(f, "price-desc"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Language {
    En,
    De,
    Fr,
    It,
}

impl Language {
    pub fn as_api_param(&self) -> &str {
        match self {
            Language::En => "en",
            Language::De => "de",
            Language::Fr => "fr",
            Language::It => "it",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_api_param())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ProductSection {
    Overview,
    Nutrition,
    Ingredients,
    Description,
}

impl fmt::Display for ProductSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProductSection::Overview => write!(f, "overview"),
            ProductSection::Nutrition => write!(f, "nutrition"),
            ProductSection::Ingredients => write!(f, "ingredients"),
            ProductSection::Description => write!(f, "description"),
        }
    }
}
