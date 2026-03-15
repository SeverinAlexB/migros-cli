use crate::model::{NutritionInfo, ProductDetail, ProductSummary};

/// Parse a Migros product-detail JSON object into a ProductSummary (for search results).
pub fn parse_product_summary(item: &serde_json::Value, lang: &str) -> Option<ProductSummary> {
    let id = get_uid(item)?;
    let name = get_name(item, lang);
    let brand = get_brand(item);
    let (price, original_price) = get_prices(item);
    let unit_price = get_unit_price(item);
    let category = get_category(item);
    let image_url = get_image_url(item);
    let (rating, rating_count) = get_rating(item);
    let is_available = get_availability(item);
    let url = get_product_url(item, &id, lang);

    Some(ProductSummary {
        id,
        name,
        brand,
        price,
        original_price,
        unit_price,
        category,
        image_url,
        rating,
        rating_count,
        is_available,
        url,
    })
}

/// Parse a Migros product-detail JSON object into a full ProductDetail.
pub fn parse_product_detail(item: &serde_json::Value, lang: &str) -> Option<ProductDetail> {
    let id = get_uid(item)?;
    let name = get_name(item, lang);
    let brand = get_brand(item);
    let (price, original_price) = get_prices(item);
    let unit_price = get_unit_price(item);
    let category = get_category(item);
    let image_url = get_image_url(item);
    let (rating, rating_count) = get_rating(item);
    let is_available = get_availability(item);
    let url = get_product_url(item, &id, lang);

    let description = item
        .get("title")
        .or_else(|| item.get("description"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let main_info = item
        .get("productInformation")
        .and_then(|pi| pi.get("mainInformation"));

    let origin = main_info
        .and_then(|mi| mi.get("origin"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let ingredients = item
        .get("productInformation")
        .and_then(|pi| pi.get("otherInformation"))
        .and_then(|oi| oi.get("legalDesignation"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let nutrition = get_nutrition(item);

    let allergens = main_info
        .and_then(|mi| mi.get("allergens"))
        .and_then(|v| v.as_str())
        .map(|s| {
            s.split(',')
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let labels = main_info
        .and_then(|mi| mi.get("labels"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("name").and_then(|v| v.as_str()).map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let weight = item
        .get("offer")
        .and_then(|o| o.get("quantity"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Some(ProductDetail {
        id,
        name,
        brand,
        price,
        original_price,
        unit_price,
        description,
        category,
        origin,
        ingredients,
        nutrition,
        allergens,
        labels,
        image_url,
        rating,
        rating_count,
        is_available,
        url,
        weight,
    })
}

fn get_uid(item: &serde_json::Value) -> Option<String> {
    item.get("uid")
        .or_else(|| item.get("id"))
        .or_else(|| item.get("migrosId"))
        .and_then(|v| match v {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .filter(|s| !s.is_empty())
}

fn get_name(item: &serde_json::Value, lang: &str) -> String {
    item.get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(match lang {
            "de" => "Unbekanntes Produkt",
            "fr" => "Produit inconnu",
            "it" => "Prodotto sconosciuto",
            _ => "Unknown product",
        })
        .to_string()
}

fn get_brand(item: &serde_json::Value) -> Option<String> {
    item.get("productInformation")
        .and_then(|pi| pi.get("mainInformation"))
        .and_then(|mi| mi.get("brand"))
        .and_then(|b| b.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn get_prices(item: &serde_json::Value) -> (Option<f64>, Option<f64>) {
    let offer_price = item.get("offer").and_then(|o| o.get("price"));

    let price = offer_price
        .and_then(|p| {
            p.get("effectiveValue")
                .or_else(|| p.get("advertisedValue"))
                .or_else(|| p.get("value"))
                .and_then(|v| v.as_f64())
        });

    let original_price = offer_price
        .and_then(|p| {
            // If there's a promotion, the advertisedValue might differ from effectiveValue
            let effective = p.get("effectiveValue").and_then(|v| v.as_f64());
            let advertised = p.get("advertisedValue").and_then(|v| v.as_f64());
            match (effective, advertised) {
                (Some(eff), Some(adv)) if adv > eff => Some(adv),
                _ => p.get("regularPrice").and_then(|v| v.as_f64()),
            }
        });

    (price, original_price)
}

fn get_unit_price(item: &serde_json::Value) -> Option<String> {
    // Try quantityPrice first (e.g., "0.19/100ml")
    item.get("offer")
        .and_then(|o| o.get("quantityPrice"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            // Fall back to offer.price.unitPrice
            let up = item.get("offer")?.get("price")?.get("unitPrice")?;
            let value = up.get("value").and_then(|v| v.as_f64())?;
            let unit = up.get("unit").and_then(|v| v.as_str())?;
            Some(format!("{value:.2}/{unit}"))
        })
}

fn get_category(item: &serde_json::Value) -> Option<String> {
    // Use breadcrumb — last entry is most specific
    item.get("breadcrumb")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.last())
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn get_image_url(item: &serde_json::Value) -> Option<String> {
    item.get("images")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|img| img.get("url"))
        .and_then(|v| v.as_str())
        .map(|s| s.replace("{stack}", "mo-boxed/v1/variant"))
}

fn get_rating(item: &serde_json::Value) -> (Option<f64>, Option<u32>) {
    let rating_obj = item
        .get("productInformation")
        .and_then(|pi| pi.get("mainInformation"))
        .and_then(|mi| mi.get("rating"));

    let rating = rating_obj
        .and_then(|r| r.get("nbStars"))
        .and_then(|v| v.as_f64());

    let rating_count = rating_obj
        .and_then(|r| r.get("nbReviews"))
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);

    (rating, rating_count)
}

fn get_availability(item: &serde_json::Value) -> bool {
    item.get("productAvailability")
        .and_then(|v| v.as_str())
        .map(|s| s != "NOT_AVAILABLE" && s != "UNAVAILABLE")
        .unwrap_or(true)
}

fn get_product_url(item: &serde_json::Value, id: &str, lang: &str) -> String {
    item.get("productUrls")
        .and_then(|v| v.as_str())
        .map(|s| {
            let url = if s.starts_with("http") {
                s.to_string()
            } else {
                format!("https://www.migros.ch{s}")
            };
            // Replace the language segment to match the requested language
            // URLs look like: https://www.migros.ch/en/product/...
            url.replace("/en/", &format!("/{lang}/"))
                .replace("/de/", &format!("/{lang}/"))
                .replace("/fr/", &format!("/{lang}/"))
                .replace("/it/", &format!("/{lang}/"))
        })
        .unwrap_or_else(|| format!("https://www.migros.ch/{lang}/product/{id}"))
}

fn get_nutrition(item: &serde_json::Value) -> Option<NutritionInfo> {
    let nutrients_info = item
        .get("productInformation")
        .and_then(|pi| pi.get("nutrientsInformation"))?;

    let table = nutrients_info
        .get("nutrientsTable")
        .or_else(|| nutrients_info.get("nutrientsTableV2"))?;

    let headers = table.get("headers").and_then(|v| v.as_array());
    let per = headers
        .and_then(|h| h.first())
        .and_then(|v| match v {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Object(obj) => {
                obj.get("value").and_then(|v| v.as_str()).map(|s| s.to_string())
            }
            _ => None,
        })
        .unwrap_or_else(|| "100g".to_string());

    let rows = table.get("rows").and_then(|v| v.as_array())?;

    let mut info = NutritionInfo {
        per,
        energy_kj: None,
        energy_kcal: None,
        fat: None,
        saturated_fat: None,
        carbohydrates: None,
        sugars: None,
        fiber: None,
        protein: None,
        salt: None,
    };

    for row in rows {
        let label = row
            .get("label")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();

        let value_str = row
            .get("values")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.first())
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if label.contains("energy") || label.contains("energie") || label.contains("énergie")
            || label.contains("energia") || label.contains("energetico")
        {
            // Parse "287 kJ (69 kcal)" format
            if let Some(kj) = parse_nutrient_value(value_str, "kJ") {
                info.energy_kj = Some(kj);
            }
            if let Some(kcal) = parse_nutrient_value(value_str, "kcal") {
                info.energy_kcal = Some(kcal);
            }
        } else if label.contains("saturate") || label.contains("gesättigt")
            || label.starts_with("of which sat") || label.starts_with("dont acides")
            || label.contains("acidi grassi saturi") || label.contains("saturés")
        {
            info.saturated_fat = parse_grams(value_str);
        } else if label.contains("fat") || label.contains("fett")
            || label.starts_with("graisse") || label.starts_with("lipid")
            || label == "grassi" || label.starts_with("grassi")
            || label.starts_with("matières grasses")
        {
            info.fat = parse_grams(value_str);
        } else if label.contains("sugar") || label.contains("zucker")
            || label.starts_with("of which sugar") || label.starts_with("dont sucre")
            || label.contains("zuccheri")
        {
            info.sugars = parse_grams(value_str);
        } else if label.contains("carbohydrate") || label.contains("kohlenhydrat")
            || label.starts_with("glucide") || label.contains("carboidrat")
        {
            info.carbohydrates = parse_grams(value_str);
        } else if label.contains("fibre") || label.contains("fiber")
            || label.contains("faser") || label.contains("ballast")
        {
            info.fiber = parse_grams(value_str);
        } else if label.contains("protein") || label.contains("eiweiss")
            || label.starts_with("protéine")
        {
            info.protein = parse_grams(value_str);
        } else if label.contains("salt") || label.contains("salz")
            || label.starts_with("sel") || label == "sale" || label.starts_with("sale")
        {
            info.salt = parse_grams(value_str);
        }
    }

    Some(info)
}

/// Parse a value like "4 g" or "2.2 g" into grams.
fn parse_grams(s: &str) -> Option<f64> {
    let s = s.trim();
    // Match patterns like "4 g", "2.2 g", "< 0.1 g"
    let cleaned = s.replace("< ", "").replace("< ", "");
    cleaned
        .split_whitespace()
        .next()
        .and_then(|v| v.replace(',', ".").parse().ok())
}

/// Parse energy values like "287 kJ (69 kcal)" — extract the number before the target unit.
fn parse_nutrient_value(s: &str, unit: &str) -> Option<f64> {
    // Find the unit in the string and extract the number before it
    let lower = s.to_lowercase();
    let unit_lower = unit.to_lowercase();
    let pos = lower.find(&unit_lower)?;
    let before = &s[..pos].trim();
    // Find the last number-like token before the unit
    // Handle "287 kJ (69 kcal)" — for "kJ" we want 287, for "kcal" we want 69
    let num_str = before
        .rsplit(|c: char| !c.is_ascii_digit() && c != '.' && c != ',')
        .next()?;
    num_str.replace(',', ".").parse().ok()
}
