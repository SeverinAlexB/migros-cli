use crate::cli::ProductSection;
use crate::model::{ProductDetail, PromotionResult, SearchResult};

struct Labels {
    // Section headers
    overview: &'static str,
    description: &'static str,
    nutrition: &'static str,
    ingredients: &'static str,
    allergens: &'static str,
    // Field labels
    brand: &'static str,
    price: &'static str,
    unit_price: &'static str,
    weight_size: &'static str,
    category: &'static str,
    origin: &'static str,
    labels: &'static str,
    rating: &'static str,
    available: &'static str,
    discount: &'static str,
    valid: &'static str,
    valid_to: &'static str,
    // Values
    yes: &'static str,
    no: &'static str,
    reviews: &'static str,
    out_of_stock: &'static str,
    no_results: &'static str,
    showing_of: (&'static str, &'static str),
    promotions: &'static str,
    promotions_for: (&'static str, &'static str),
    // Nutrition
    per: &'static str,
    nutrient: &'static str,
    amount: &'static str,
    energy: &'static str,
    fat: &'static str,
    saturated_fat: &'static str,
    carbohydrates: &'static str,
    sugars: &'static str,
    fiber: &'static str,
    protein: &'static str,
    salt: &'static str,
    // Cache
    data_from: &'static str,
}

fn labels(lang: &str) -> Labels {
    match lang {
        "de" => Labels {
            overview: "Übersicht",
            description: "Beschreibung",
            nutrition: "Nährwerte",
            ingredients: "Zutaten",
            allergens: "Allergene",
            brand: "Marke",
            price: "Preis",
            unit_price: "Stückpreis",
            weight_size: "Gewicht/Grösse",
            category: "Kategorie",
            origin: "Herkunft",
            labels: "Labels",
            rating: "Bewertung",
            available: "Verfügbar",
            discount: "Rabatt",
            valid: "Gültig",
            valid_to: "bis",
            yes: "Ja",
            no: "Nein",
            reviews: "Bewertungen",
            out_of_stock: "Nicht verfügbar",
            no_results: "Keine Ergebnisse gefunden.",
            showing_of: ("zeige", "von"),
            promotions: "Aktionen",
            promotions_for: ("für", ""),
            per: "pro",
            nutrient: "Nährstoff",
            amount: "Menge",
            energy: "Energie",
            fat: "Fett",
            saturated_fat: "Gesättigte Fettsäuren",
            carbohydrates: "Kohlenhydrate",
            sugars: "Zucker",
            fiber: "Ballaststoffe",
            protein: "Eiweiss",
            salt: "Salz",
            data_from: "Daten von",
        },
        "fr" => Labels {
            overview: "Aperçu",
            description: "Description",
            nutrition: "Valeurs nutritives",
            ingredients: "Ingrédients",
            allergens: "Allergènes",
            brand: "Marque",
            price: "Prix",
            unit_price: "Prix unitaire",
            weight_size: "Poids/Taille",
            category: "Catégorie",
            origin: "Origine",
            labels: "Labels",
            rating: "Évaluation",
            available: "Disponible",
            discount: "Réduction",
            valid: "Valable",
            valid_to: "au",
            yes: "Oui",
            no: "Non",
            reviews: "avis",
            out_of_stock: "Rupture de stock",
            no_results: "Aucun résultat trouvé.",
            showing_of: ("affichage", "sur"),
            promotions: "Promotions",
            promotions_for: ("pour", ""),
            per: "pour",
            nutrient: "Nutriment",
            amount: "Quantité",
            energy: "Énergie",
            fat: "Matières grasses",
            saturated_fat: "Acides gras saturés",
            carbohydrates: "Glucides",
            sugars: "Sucres",
            fiber: "Fibres alimentaires",
            protein: "Protéines",
            salt: "Sel",
            data_from: "Données du",
        },
        "it" => Labels {
            overview: "Panoramica",
            description: "Descrizione",
            nutrition: "Valori nutrizionali",
            ingredients: "Ingredienti",
            allergens: "Allergeni",
            brand: "Marca",
            price: "Prezzo",
            unit_price: "Prezzo unitario",
            weight_size: "Peso/Dimensione",
            category: "Categoria",
            origin: "Origine",
            labels: "Labels",
            rating: "Valutazione",
            available: "Disponibile",
            discount: "Sconto",
            valid: "Valido",
            valid_to: "al",
            yes: "Sì",
            no: "No",
            reviews: "recensioni",
            out_of_stock: "Non disponibile",
            no_results: "Nessun risultato trovato.",
            showing_of: ("mostra", "di"),
            promotions: "Promozioni",
            promotions_for: ("per", ""),
            per: "per",
            nutrient: "Nutriente",
            amount: "Quantità",
            energy: "Energia",
            fat: "Grassi",
            saturated_fat: "Acidi grassi saturi",
            carbohydrates: "Carboidrati",
            sugars: "Zuccheri",
            fiber: "Fibre alimentari",
            protein: "Proteine",
            salt: "Sale",
            data_from: "Dati del",
        },
        _ => Labels {
            overview: "Overview",
            description: "Description",
            nutrition: "Nutrition",
            ingredients: "Ingredients",
            allergens: "Allergens",
            brand: "Brand",
            price: "Price",
            unit_price: "Unit price",
            weight_size: "Weight/Size",
            category: "Category",
            origin: "Origin",
            labels: "Labels",
            rating: "Rating",
            available: "Available",
            discount: "Discount",
            valid: "Valid",
            valid_to: "to",
            yes: "Yes",
            no: "No",
            reviews: "reviews",
            out_of_stock: "Out of stock",
            no_results: "No results found.",
            showing_of: ("showing", "of"),
            promotions: "Promotions",
            promotions_for: ("for", ""),
            per: "per",
            nutrient: "Nutrient",
            amount: "Amount",
            energy: "Energy",
            fat: "Fat",
            saturated_fat: "Saturated fat",
            carbohydrates: "Carbohydrates",
            sugars: "Sugars",
            fiber: "Fiber",
            protein: "Protein",
            salt: "Salt",
            data_from: "Data from",
        },
    }
}

fn format_cache_line(cached_at: Option<u64>, l: &Labels) -> String {
    match cached_at {
        Some(ts) => {
            let dt = chrono::DateTime::from_timestamp(ts as i64, 0);
            match dt {
                Some(dt) => format!("*{}: {} UTC*\n\n", l.data_from, dt.format("%Y-%m-%d %H:%M:%S")),
                None => String::new(),
            }
        }
        None => String::new(),
    }
}

fn format_price(price: f64) -> String {
    format!("CHF {:.2}", price)
}

pub fn format_search_results(result: &SearchResult, cached_at: Option<u64>, lang: &str) -> String {
    let l = labels(lang);
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at, &l));

    out.push_str(&format!(
        "## Migros: \"{}\" ({} {} {} {})\n\n",
        result.query,
        l.showing_of.0,
        result.products.len(),
        l.showing_of.1,
        result.total_count
    ));

    if result.products.is_empty() {
        out.push_str(&l.no_results);
        out.push('\n');
        return out;
    }

    for (i, product) in result.products.iter().enumerate() {
        out.push_str(&format!("### {}. {}\n", i + 1, product.name));

        let mut details = Vec::new();

        if let Some(ref brand) = product.brand {
            details.push(format!("**{}:** {brand}", l.brand));
        }

        match (product.price, product.original_price) {
            (Some(price), Some(orig)) if orig > price => {
                details.push(format!(
                    "**{}:** {} ~~{}~~",
                    l.price,
                    format_price(price),
                    format_price(orig)
                ));
            }
            (Some(price), _) => {
                details.push(format!("**{}:** {}", l.price, format_price(price)));
            }
            _ => {}
        }

        if let Some(ref unit_price) = product.unit_price {
            details.push(format!("**{}:** {unit_price}", l.unit_price));
        }

        if let Some(ref category) = product.category {
            details.push(format!("**{}:** {category}", l.category));
        }

        if let Some(rating) = product.rating {
            let count_str = product
                .rating_count
                .map(|c| format!(" ({c} {})", l.reviews))
                .unwrap_or_default();
            details.push(format!("**{}:** {rating:.1}/5{count_str}", l.rating));
        }

        if !product.is_available {
            details.push(format!("**{}:** {}", l.available, l.out_of_stock));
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
    lang: &str,
) -> String {
    let l = labels(lang);
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at, &l));

    match section {
        Some(ProductSection::Overview) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product, &l));
        }
        Some(ProductSection::Nutrition) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_nutrition(product, &l));
        }
        Some(ProductSection::Ingredients) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_ingredients(product, &l));
        }
        Some(ProductSection::Description) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_description(product, &l));
        }
        None => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product, &l));
            out.push_str(&format_description(product, &l));
            out.push_str(&format_nutrition(product, &l));
            out.push_str(&format_ingredients(product, &l));
        }
    }

    out
}

fn format_overview(product: &ProductDetail, l: &Labels) -> String {
    let mut out = String::new();
    out.push_str(&format!("## {}\n\n", l.overview));

    if let Some(ref brand) = product.brand {
        out.push_str(&format!("- **{}:** {brand}\n", l.brand));
    }

    match (product.price, product.original_price) {
        (Some(price), Some(orig)) if orig > price => {
            let discount = ((1.0 - price / orig) * 100.0).round() as u32;
            out.push_str(&format!(
                "- **{}:** {} ~~{}~~ (-{discount}%)\n",
                l.price,
                format_price(price),
                format_price(orig)
            ));
        }
        (Some(price), _) => {
            out.push_str(&format!("- **{}:** {}\n", l.price, format_price(price)));
        }
        _ => {}
    }

    if let Some(ref unit_price) = product.unit_price {
        out.push_str(&format!("- **{}:** {unit_price}\n", l.unit_price));
    }

    if let Some(ref weight) = product.weight {
        out.push_str(&format!("- **{}:** {weight}\n", l.weight_size));
    }

    if let Some(ref category) = product.category {
        out.push_str(&format!("- **{}:** {category}\n", l.category));
    }

    if let Some(ref origin) = product.origin {
        out.push_str(&format!("- **{}:** {origin}\n", l.origin));
    }

    if !product.labels.is_empty() {
        out.push_str(&format!("- **{}:** {}\n", l.labels, product.labels.join(", ")));
    }

    if let Some(rating) = product.rating {
        let count_str = product
            .rating_count
            .map(|c| format!(" ({c} {})", l.reviews))
            .unwrap_or_default();
        out.push_str(&format!("- **{}:** {rating:.1}/5{count_str}\n", l.rating));
    }

    out.push_str(&format!(
        "- **{}:** {}\n",
        l.available,
        if product.is_available { l.yes } else { l.no }
    ));
    out.push_str(&format!("- **ID:** {}\n", product.id));
    out.push_str(&format!("- **URL:** {}\n", product.url));
    out.push('\n');

    out
}

fn format_description(product: &ProductDetail, l: &Labels) -> String {
    let mut out = String::new();

    if let Some(ref desc) = product.description {
        out.push_str(&format!("## {}\n\n", l.description));
        out.push_str(desc);
        out.push_str("\n\n");
    }

    out
}

fn format_nutrition(product: &ProductDetail, l: &Labels) -> String {
    let mut out = String::new();

    if let Some(ref nutrition) = product.nutrition {
        let per_display = format!("{} {}", l.per, nutrition.per);

        out.push_str(&format!("## {} ({})\n\n", l.nutrition, per_display));
        out.push_str(&format!("| {} | {} |\n", l.nutrient, l.amount));
        out.push_str("|----------|--------|\n");

        if let Some(kj) = nutrition.energy_kj {
            let kcal_str = nutrition
                .energy_kcal
                .map(|kcal| format!(" / {kcal} kcal"))
                .unwrap_or_default();
            out.push_str(&format!("| {} | {kj} kJ{kcal_str} |\n", l.energy));
        } else if let Some(kcal) = nutrition.energy_kcal {
            out.push_str(&format!("| {} | {kcal} kcal |\n", l.energy));
        }

        if let Some(fat) = nutrition.fat {
            out.push_str(&format!("| {} | {fat} g |\n", l.fat));
        }
        if let Some(sat) = nutrition.saturated_fat {
            out.push_str(&format!("| — {} | {sat} g |\n", l.saturated_fat));
        }
        if let Some(carbs) = nutrition.carbohydrates {
            out.push_str(&format!("| {} | {carbs} g |\n", l.carbohydrates));
        }
        if let Some(sugars) = nutrition.sugars {
            out.push_str(&format!("| — {} | {sugars} g |\n", l.sugars));
        }
        if let Some(fiber) = nutrition.fiber {
            out.push_str(&format!("| {} | {fiber} g |\n", l.fiber));
        }
        if let Some(protein) = nutrition.protein {
            out.push_str(&format!("| {} | {protein} g |\n", l.protein));
        }
        if let Some(salt) = nutrition.salt {
            out.push_str(&format!("| {} | {salt} g |\n", l.salt));
        }

        out.push('\n');
    }

    out
}

fn format_ingredients(product: &ProductDetail, l: &Labels) -> String {
    let mut out = String::new();

    if let Some(ref ingredients) = product.ingredients {
        out.push_str(&format!("## {}\n\n", l.ingredients));
        out.push_str(ingredients);
        out.push_str("\n\n");
    }

    if !product.allergens.is_empty() {
        out.push_str(&format!("## {}\n\n", l.allergens));
        out.push_str(&product.allergens.join(", "));
        out.push_str("\n\n");
    }

    out
}

pub fn format_promotions(result: &PromotionResult, cached_at: Option<u64>, lang: &str) -> String {
    let l = labels(lang);
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at, &l));

    let query_label = result
        .query
        .as_ref()
        .map(|q| format!(" {} \"{q}\"", l.promotions_for.0))
        .unwrap_or_default();

    out.push_str(&format!(
        "## Migros {}{query_label} ({} {} {} {})\n\n",
        l.promotions,
        l.showing_of.0,
        result.promotions.len(),
        l.showing_of.1,
        result.total_count
    ));

    if result.promotions.is_empty() {
        out.push_str(&l.no_results);
        out.push('\n');
        return out;
    }

    for (i, promo) in result.promotions.iter().enumerate() {
        out.push_str(&format!("### {}. {}\n", i + 1, promo.name));

        if let Some(ref brand) = promo.brand {
            out.push_str(&format!("- **{}:** {brand}\n", l.brand));
        }

        match (promo.sale_price, promo.original_price) {
            (Some(sale), Some(orig)) if orig > sale => {
                let label = promo
                    .discount_label
                    .as_ref()
                    .map(|dl| format!(" ({dl})"))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "- **{}:** {} ~~{}~~{label}\n",
                    l.price,
                    format_price(sale),
                    format_price(orig)
                ));
            }
            (Some(sale), _) => {
                let label = promo
                    .discount_label
                    .as_ref()
                    .map(|dl| format!(" ({dl})"))
                    .unwrap_or_default();
                out.push_str(&format!("- **{}:** {}{label}\n", l.price, format_price(sale)));
            }
            (None, _) => {
                if let Some(ref dl) = promo.discount_label {
                    out.push_str(&format!("- **{}:** {dl}\n", l.discount));
                }
            }
        }

        if promo.valid_from.is_some() || promo.valid_until.is_some() {
            let from = promo.valid_from.as_deref().unwrap_or("?");
            let until = promo.valid_until.as_deref().unwrap_or("?");
            out.push_str(&format!("- **{}:** {from} {} {until}\n", l.valid, l.valid_to));
        }

        if let Some(ref category) = promo.category {
            out.push_str(&format!("- **{}:** {category}\n", l.category));
        }

        out.push_str(&format!("- **URL:** {}\n", promo.url));
        out.push('\n');

        if i < result.promotions.len() - 1 {
            out.push_str("---\n\n");
        }
    }

    out
}
