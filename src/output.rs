use crate::cli::ProductSection;
use crate::model::{ProductDetail, PromotionResult, SearchResult};

fn format_cache_line(cached_at: Option<u64>) -> String {
    match cached_at {
        Some(ts) => {
            let dt = chrono::DateTime::from_timestamp(ts as i64, 0);
            match dt {
                Some(dt) => format!("*Data from: {} UTC*\n\n", dt.format("%Y-%m-%d %H:%M:%S")),
                None => String::new(),
            }
        }
        None => String::new(),
    }
}

fn format_price(price: f64) -> String {
    format!("CHF {:.2}", price)
}

pub fn format_search_results(result: &SearchResult, cached_at: Option<u64>) -> String {
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at));

    out.push_str(&format!(
        "## Migros: \"{}\" (showing {} of {})\n\n",
        result.query,
        result.products.len(),
        result.total_count
    ));

    if result.products.is_empty() {
        out.push_str("No results found.\n");
        return out;
    }

    for (i, product) in result.products.iter().enumerate() {
        out.push_str(&format!("### {}. {}\n", i + 1, product.name));

        let mut details = Vec::new();

        if let Some(ref brand) = product.brand {
            details.push(format!("**Brand:** {brand}"));
        }

        match (product.price, product.original_price) {
            (Some(price), Some(orig)) if orig > price => {
                details.push(format!(
                    "**Price:** {} ~~{}~~",
                    format_price(price),
                    format_price(orig)
                ));
            }
            (Some(price), _) => {
                details.push(format!("**Price:** {}", format_price(price)));
            }
            _ => {}
        }

        if let Some(ref unit_price) = product.unit_price {
            details.push(format!("**Unit price:** {unit_price}"));
        }

        if let Some(ref category) = product.category {
            details.push(format!("**Category:** {category}"));
        }

        if let Some(rating) = product.rating {
            let count_str = product
                .rating_count
                .map(|c| format!(" ({c} reviews)"))
                .unwrap_or_default();
            details.push(format!("**Rating:** {rating:.1}/5{count_str}"));
        }

        if !product.is_available {
            details.push("**Availability:** Out of stock".to_string());
        }

        for detail in &details {
            out.push_str(&format!("- {detail}\n"));
        }

        out.push_str(&format!("- **ID:** {}\n", product.id));
        out.push_str(&format!("- **URL:** {}\n", product.url));
        out.push('\n');

        if i < result.products.len() - 1 {
            out.push_str("---\n\n");
        }
    }

    out
}

pub fn format_product_detail(
    product: &ProductDetail,
    section: Option<ProductSection>,
    cached_at: Option<u64>,
) -> String {
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at));

    match section {
        Some(ProductSection::Overview) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product));
        }
        Some(ProductSection::Nutrition) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_nutrition(product));
        }
        Some(ProductSection::Ingredients) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_ingredients(product));
        }
        Some(ProductSection::Description) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_description(product));
        }
        None => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product));
            out.push_str(&format_description(product));
            out.push_str(&format_nutrition(product));
            out.push_str(&format_ingredients(product));
        }
    }

    out
}

fn format_overview(product: &ProductDetail) -> String {
    let mut out = String::new();
    out.push_str("## Overview\n\n");

    if let Some(ref brand) = product.brand {
        out.push_str(&format!("- **Brand:** {brand}\n"));
    }

    match (product.price, product.original_price) {
        (Some(price), Some(orig)) if orig > price => {
            let discount = ((1.0 - price / orig) * 100.0).round() as u32;
            out.push_str(&format!(
                "- **Price:** {} ~~{}~~ (-{discount}%)\n",
                format_price(price),
                format_price(orig)
            ));
        }
        (Some(price), _) => {
            out.push_str(&format!("- **Price:** {}\n", format_price(price)));
        }
        _ => {}
    }

    if let Some(ref unit_price) = product.unit_price {
        out.push_str(&format!("- **Unit price:** {unit_price}\n"));
    }

    if let Some(ref weight) = product.weight {
        out.push_str(&format!("- **Weight/Size:** {weight}\n"));
    }

    if let Some(ref category) = product.category {
        out.push_str(&format!("- **Category:** {category}\n"));
    }

    if let Some(ref origin) = product.origin {
        out.push_str(&format!("- **Origin:** {origin}\n"));
    }

    if !product.labels.is_empty() {
        out.push_str(&format!("- **Labels:** {}\n", product.labels.join(", ")));
    }

    if let Some(rating) = product.rating {
        let count_str = product
            .rating_count
            .map(|c| format!(" ({c} reviews)"))
            .unwrap_or_default();
        out.push_str(&format!("- **Rating:** {rating:.1}/5{count_str}\n"));
    }

    out.push_str(&format!(
        "- **Available:** {}\n",
        if product.is_available { "Yes" } else { "No" }
    ));
    out.push_str(&format!("- **ID:** {}\n", product.id));
    out.push_str(&format!("- **URL:** {}\n", product.url));
    out.push('\n');

    out
}

fn format_description(product: &ProductDetail) -> String {
    let mut out = String::new();

    if let Some(ref desc) = product.description {
        out.push_str("## Description\n\n");
        out.push_str(desc);
        out.push_str("\n\n");
    }

    out
}

fn format_nutrition(product: &ProductDetail) -> String {
    let mut out = String::new();

    if let Some(ref nutrition) = product.nutrition {
        out.push_str(&format!("## Nutrition ({})\n\n", nutrition.per));
        out.push_str("| Nutrient | Amount |\n");
        out.push_str("|----------|--------|\n");

        if let Some(kj) = nutrition.energy_kj {
            let kcal_str = nutrition
                .energy_kcal
                .map(|kcal| format!(" / {kcal} kcal"))
                .unwrap_or_default();
            out.push_str(&format!("| Energy | {kj} kJ{kcal_str} |\n"));
        } else if let Some(kcal) = nutrition.energy_kcal {
            out.push_str(&format!("| Energy | {kcal} kcal |\n"));
        }

        if let Some(fat) = nutrition.fat {
            out.push_str(&format!("| Fat | {fat} g |\n"));
        }
        if let Some(sat) = nutrition.saturated_fat {
            out.push_str(&format!("| — Saturated fat | {sat} g |\n"));
        }
        if let Some(carbs) = nutrition.carbohydrates {
            out.push_str(&format!("| Carbohydrates | {carbs} g |\n"));
        }
        if let Some(sugars) = nutrition.sugars {
            out.push_str(&format!("| — Sugars | {sugars} g |\n"));
        }
        if let Some(fiber) = nutrition.fiber {
            out.push_str(&format!("| Fiber | {fiber} g |\n"));
        }
        if let Some(protein) = nutrition.protein {
            out.push_str(&format!("| Protein | {protein} g |\n"));
        }
        if let Some(salt) = nutrition.salt {
            out.push_str(&format!("| Salt | {salt} g |\n"));
        }

        out.push('\n');
    }

    out
}

fn format_ingredients(product: &ProductDetail) -> String {
    let mut out = String::new();

    if let Some(ref ingredients) = product.ingredients {
        out.push_str("## Ingredients\n\n");
        out.push_str(ingredients);
        out.push_str("\n\n");
    }

    if !product.allergens.is_empty() {
        out.push_str("## Allergens\n\n");
        out.push_str(&product.allergens.join(", "));
        out.push_str("\n\n");
    }

    out
}

pub fn format_promotions(result: &PromotionResult, cached_at: Option<u64>) -> String {
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at));

    let query_label = result
        .query
        .as_ref()
        .map(|q| format!(" for \"{q}\""))
        .unwrap_or_default();

    out.push_str(&format!(
        "## Migros Promotions{query_label} (showing {} of {})\n\n",
        result.promotions.len(),
        result.total_count
    ));

    if result.promotions.is_empty() {
        out.push_str("No promotions found.\n");
        return out;
    }

    for (i, promo) in result.promotions.iter().enumerate() {
        out.push_str(&format!("### {}. {}\n", i + 1, promo.name));

        if let Some(ref brand) = promo.brand {
            out.push_str(&format!("- **Brand:** {brand}\n"));
        }

        match (promo.sale_price, promo.original_price) {
            (Some(sale), Some(orig)) if orig > sale => {
                let label = promo
                    .discount_label
                    .as_ref()
                    .map(|l| format!(" ({l})"))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "- **Price:** {} ~~{}~~{label}\n",
                    format_price(sale),
                    format_price(orig)
                ));
            }
            (Some(sale), _) => {
                let label = promo
                    .discount_label
                    .as_ref()
                    .map(|l| format!(" ({l})"))
                    .unwrap_or_default();
                out.push_str(&format!("- **Price:** {}{label}\n", format_price(sale)));
            }
            (None, _) => {
                if let Some(ref label) = promo.discount_label {
                    out.push_str(&format!("- **Discount:** {label}\n"));
                }
            }
        }

        if promo.valid_from.is_some() || promo.valid_until.is_some() {
            let from = promo.valid_from.as_deref().unwrap_or("?");
            let until = promo.valid_until.as_deref().unwrap_or("?");
            out.push_str(&format!("- **Valid:** {from} to {until}\n"));
        }

        if let Some(ref category) = promo.category {
            out.push_str(&format!("- **Category:** {category}\n"));
        }

        out.push_str(&format!("- **URL:** {}\n", promo.url));
        out.push('\n');

        if i < result.promotions.len() - 1 {
            out.push_str("---\n\n");
        }
    }

    out
}
