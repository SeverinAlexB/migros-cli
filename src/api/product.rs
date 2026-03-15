use crate::api::MigrosClient;
use crate::api::parse;
use crate::error::AppError;
use crate::model::ProductDetail;
use regex::Regex;
use tracing::debug;

const PRODUCT_URL: &str = "https://www.migros.ch/product-display/public/v2/product-detail";

pub fn parse_product_id(input: &str) -> Result<String, AppError> {
    let trimmed = input.trim();

    // Direct numeric ID
    if trimmed.chars().all(|c| c.is_ascii_digit()) && !trimmed.is_empty() {
        return Ok(trimmed.to_string());
    }

    // Alphanumeric ID (e.g., "100100300000")
    if trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric())
        && trimmed.len() >= 3
        && trimmed.len() <= 20
    {
        return Ok(trimmed.to_string());
    }

    // migros.ch URL patterns
    let re = Regex::new(r"migros\.ch/.+/product/(?:.*?)(\d{6,})").unwrap();
    if let Some(caps) = re.captures(trimmed) {
        return Ok(caps[1].to_string());
    }

    // Try extracting any trailing numeric ID from URL path
    let re2 = Regex::new(r"migros\.ch/.*?(\d{6,})").unwrap();
    if let Some(caps) = re2.captures(trimmed) {
        return Ok(caps[1].to_string());
    }

    Err(AppError::InvalidInput(format!(
        "Cannot parse product ID from: {trimmed}"
    )))
}

pub async fn get_product(
    client: &MigrosClient,
    product_id: &str,
    lang: &str,
) -> Result<ProductDetail, AppError> {
    debug!("Fetching product: {product_id}");

    // Try uids first
    let url = format!(
        "{PRODUCT_URL}?uids={product_id}&storeType=OFFLINE&region=NATIONAL&warehouseId=1&language={lang}"
    );

    let response: serde_json::Value = client.get_json(&url).await?;

    if let Some(detail) = try_parse_response(&response, lang) {
        return Ok(detail);
    }

    // If not found with uids, try migrosIds (product URLs contain migrosId, not uid)
    debug!("Product not found by uid, trying migrosIds");
    let url2 = format!(
        "{PRODUCT_URL}?migrosIds={product_id}&storeType=OFFLINE&region=NATIONAL&warehouseId=1&language={lang}"
    );
    let response2: serde_json::Value = client.get_json(&url2).await?;

    try_parse_response(&response2, lang)
        .ok_or_else(|| AppError::NotFound(format!("Product not found: {product_id}")))
}

fn try_parse_response(response: &serde_json::Value, lang: &str) -> Option<ProductDetail> {
    let item = if response.is_array() {
        let arr = response.as_array()?;
        arr.first()?
    } else {
        response
    };
    parse::parse_product_detail(item, lang)
}
