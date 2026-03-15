use crate::api::MigrosClient;
use crate::api::parse;
use crate::cli::SortOrder;
use crate::error::AppError;
use crate::model::SearchResult;
use serde::Serialize;
use tracing::debug;

const SEARCH_URL: &str = "https://www.migros.ch/onesearch-oc-seaapi/public/v5/search";
const PRODUCT_DETAIL_URL: &str = "https://www.migros.ch/product-display/public/v2/product-detail";

#[derive(Serialize)]
struct SearchRequest {
    query: String,
    #[serde(rename = "regionId")]
    region_id: String,
    language: String,
    #[serde(rename = "productIds")]
    product_ids: Vec<String>,
    #[serde(rename = "sortFields")]
    sort_fields: Vec<String>,
    #[serde(rename = "sortOrder")]
    sort_order: String,
    algorithm: String,
    filters: serde_json::Value,
}

pub async fn search(
    client: &MigrosClient,
    query: &str,
    limit: u32,
    sort: SortOrder,
    lang: &str,
) -> Result<SearchResult, AppError> {
    if query.trim().is_empty() {
        return Err(AppError::InvalidInput(
            "Search query cannot be empty".to_string(),
        ));
    }

    let (sort_fields, sort_order) = match sort {
        SortOrder::Relevance => (vec![], "asc".to_string()),
        SortOrder::PriceAsc => (vec!["price".to_string()], "asc".to_string()),
        SortOrder::PriceDesc => (vec!["price".to_string()], "desc".to_string()),
    };

    let request = SearchRequest {
        query: query.to_string(),
        region_id: "national".to_string(),
        language: lang.to_string(),
        product_ids: vec![],
        sort_fields,
        sort_order,
        algorithm: "DEFAULT".to_string(),
        filters: serde_json::json!({}),
    };

    debug!("Searching for: {query}");

    // Step 1: Search returns product IDs
    let response: serde_json::Value = client.post_json(SEARCH_URL, &request).await?;

    let total_count = response
        .get("numberOfProducts")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let product_ids: Vec<u64> = response
        .get("productIds")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_u64())
                .take(limit as usize)
                .collect()
        })
        .unwrap_or_default();

    debug!(
        "Search returned {} IDs (total: {})",
        product_ids.len(),
        total_count
    );

    if product_ids.is_empty() {
        return Ok(SearchResult {
            query: query.to_string(),
            total_count,
            products: vec![],
        });
    }

    // Step 2: Fetch product details for these IDs
    let uids_str = product_ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let detail_url = format!(
        "{}?uids={}&storeType=OFFLINE&region=NATIONAL&warehouseId=1&language={}",
        PRODUCT_DETAIL_URL, uids_str, lang
    );

    debug!("Fetching {} product details", product_ids.len());

    let details_response: serde_json::Value = client.get_json(&detail_url).await?;

    let items = details_response.as_array().map(|a| a.as_slice()).unwrap_or(&[]);

    // Build products preserving search order
    let mut product_map: std::collections::HashMap<String, _> = std::collections::HashMap::new();
    for item in items {
        if let Some(product) = parse::parse_product_summary(item, lang) {
            product_map.insert(product.id.clone(), product);
        }
    }

    let products = product_ids
        .iter()
        .filter_map(|id| product_map.remove(&id.to_string()))
        .collect();

    Ok(SearchResult {
        query: query.to_string(),
        total_count,
        products,
    })
}
