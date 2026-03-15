use crate::api::parse;
use crate::api::MigrosClient;
use crate::error::AppError;
use crate::model::{Promotion, PromotionResult};
use serde::Serialize;
use tracing::debug;

const PROMOTIONS_URL: &str =
    "https://www.migros.ch/product-display/public/web/v2/products/promotion/search";

const PRODUCT_DETAIL_URL: &str =
    "https://www.migros.ch/product-display/public/v2/product-detail";

#[derive(Serialize)]
struct PromotionRequest {
    #[serde(rename = "storeType")]
    store_type: String,
    period: String,
    language: String,
    filters: serde_json::Value,
    #[serde(rename = "sortFields")]
    sort_fields: Vec<String>,
    #[serde(rename = "sortOrder")]
    sort_order: String,
    from: u32,
    until: u32,
    region: String,
    warehouse: String,
}

pub async fn search_promotions(
    client: &MigrosClient,
    query: Option<&str>,
    limit: u32,
    lang: &str,
) -> Result<PromotionResult, AppError> {
    let request = PromotionRequest {
        store_type: "OFFLINE".to_string(),
        period: "CURRENT".to_string(),
        language: lang.to_string(),
        filters: serde_json::json!({}),
        sort_fields: vec!["categoryLevel".to_string()],
        sort_order: "asc".to_string(),
        from: 0,
        // Over-fetch to compensate for GROUP_PROMOTION items and client-side query filtering
        until: limit.max(100),
        region: "national".to_string(),
        warehouse: "1".to_string(),
    };

    let query_lower = query.map(|q| q.to_lowercase());

    debug!("Searching promotions: {:?}", query);

    // Step 1: Get promotion IDs from the promotion search endpoint
    let response: serde_json::Value = client.post_json(PROMOTIONS_URL, &request).await?;

    let total_count = response
        .get("numberOfItems")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let start_date = response
        .get("startDate")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let end_date = response
        .get("endDate")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    // Extract product IDs (skip GROUP_PROMOTION items, keep PRODUCT items)
    let product_ids: Vec<String> = response
        .get("items")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|item| {
                    // Include PRODUCT type items; skip GROUP_PROMOTION
                    item.get("type")
                        .and_then(|v| v.as_str())
                        .map(|t| t == "PRODUCT")
                        .unwrap_or(true)
                })
                .filter_map(|item| {
                    item.get("id").and_then(|v| match v {
                        serde_json::Value::String(s) => Some(s.clone()),
                        serde_json::Value::Number(n) => Some(n.to_string()),
                        _ => None,
                    })
                })
                .take(limit as usize)
                .collect()
        })
        .unwrap_or_default();

    debug!(
        "Promotion search returned {} product IDs (total: {})",
        product_ids.len(),
        total_count
    );

    if product_ids.is_empty() {
        return Ok(PromotionResult {
            query: query.map(|s| s.to_string()),
            total_count,
            promotions: vec![],
        });
    }

    // Step 2: Fetch product details for these IDs
    let uids_str = product_ids.join(",");
    let detail_url = format!(
        "{}?uids={}&storeType=OFFLINE&region=NATIONAL&warehouseId=1&language={}",
        PRODUCT_DETAIL_URL, uids_str, lang
    );

    debug!("Fetching {} product details for promotions", product_ids.len());

    let details_response: serde_json::Value = client.get_json(&detail_url).await?;

    let items = details_response
        .as_array()
        .map(|a| a.as_slice())
        .unwrap_or(&[]);

    // Build promotions from product details, preserving promotion search order
    let mut promo_map: std::collections::HashMap<String, Promotion> =
        std::collections::HashMap::new();

    for item in items {
        if let Some(promo) = parse_promotion_from_detail(item, lang, &start_date, &end_date) {
            promo_map.insert(promo.id.clone(), promo);
        }
    }

    let mut promotions: Vec<Promotion> = product_ids
        .iter()
        .filter_map(|id| promo_map.remove(id))
        .collect();

    // Client-side query filtering (API doesn't support text search in filters)
    if let Some(ref q) = query_lower {
        promotions.retain(|p| {
            p.name.to_lowercase().contains(q)
                || p.brand.as_ref().is_some_and(|b| b.to_lowercase().contains(q))
                || p.category.as_ref().is_some_and(|c| c.to_lowercase().contains(q))
        });
    }

    debug!(
        "Found {} promotions with details (total: {})",
        promotions.len(),
        total_count
    );

    Ok(PromotionResult {
        query: query.map(|s| s.to_string()),
        total_count,
        promotions,
    })
}

/// Parse a product-detail JSON into a Promotion, extracting offer/price info.
fn parse_promotion_from_detail(
    item: &serde_json::Value,
    lang: &str,
    start_date: &Option<String>,
    end_date: &Option<String>,
) -> Option<Promotion> {
    // Reuse existing parse logic for common fields
    let summary = parse::parse_product_summary(item, lang)?;

    // Extract promotion-specific fields from the offer
    let offer = item.get("offer");

    // The API puts the original price in offer.price and the reduced price in offer.promotionPrice
    let promotion_price = offer
        .and_then(|o| o.get("promotionPrice"))
        .and_then(|p| {
            p.get("effectiveValue")
                .or_else(|| p.get("advertisedValue"))
                .and_then(|v| v.as_f64())
        });

    // sale_price = promotionPrice if available, otherwise fall back to the parsed price
    let sale_price = promotion_price.or(summary.price);
    // original_price = the regular offer.price when a promotionPrice exists
    let original_price = if promotion_price.is_some() {
        summary.price // offer.price is the original when promotionPrice exists
    } else {
        summary.original_price
    };

    // Extract discount label from badges (e.g., "31%") or promotionType
    let discount_label = offer
        .and_then(|o| o.get("badges"))
        .and_then(|b| b.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|badge| {
                badge.get("description").and_then(|v| v.as_str()).map(|s| s.to_string())
            })
        })
        .or_else(|| {
            offer
                .and_then(|o| o.get("promotionType"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        });

    let discount_percent = original_price
        .zip(sale_price)
        .and_then(|(orig, sale)| {
            if orig > 0.0 && sale < orig {
                Some(((1.0 - sale / orig) * 100.0).round() as u32)
            } else {
                None
            }
        });

    let discount_label = discount_label.or_else(|| discount_percent.map(|p| format!("-{p}%")));

    // Use promotion period dates from the search response
    let valid_from = offer
        .and_then(|o| o.get("promotionDateRange"))
        .and_then(|r| r.get("startDate"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            offer
                .and_then(|o| o.get("validFrom"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .or_else(|| start_date.clone());

    let valid_until = offer
        .and_then(|o| o.get("promotionDateRange"))
        .and_then(|r| r.get("endDate"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            offer
                .and_then(|o| o.get("validUntil"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .or_else(|| end_date.clone());

    Some(Promotion {
        id: summary.id,
        name: summary.name,
        brand: summary.brand,
        original_price,
        sale_price,
        discount_percent,
        discount_label,
        valid_from,
        valid_until,
        category: summary.category,
        image_url: summary.image_url,
        url: summary.url,
    })
}
