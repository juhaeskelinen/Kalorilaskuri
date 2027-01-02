use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

use crate::models::FoodItem;

#[derive(Deserialize)]
struct OffResponse {
    status: Option<i32>,
    product: Option<OffProduct>,
}

#[derive(Deserialize)]
struct OffProduct {
    product_name_fi: Option<String>,
    product_name: Option<String>,
    brands: Option<String>,
    nutriments: Option<OffNutriments>,
}

#[derive(Deserialize)]
struct OffNutriments {
    #[serde(rename = "fat_100g")]
    fat: Option<f32>,
    #[serde(rename = "carbohydrates_100g")]
    carbs: Option<f32>,
    #[serde(rename = "proteins_100g")]
    protein: Option<f32>,
    #[serde(rename = "fiber_100g")]
    fiber: Option<f32>,
    #[serde(rename = "salt_100g")]
    salt: Option<f32>,
    #[serde(rename = "energy-kcal_100g")]
    kcal: Option<f32>,
}

pub fn is_barcode(s: &str) -> bool {
    let trimmed = s.trim();
    (8..=14).contains(&trimmed.len()) && trimmed.chars().all(|c| c.is_ascii_digit())
}

pub async fn fetch_by_barcode(barcode: &str) -> Result<FoodItem, String> {
    let url = format!(
        "https://world.openfoodfacts.org/api/v2/product/{}.json",
        barcode.trim()
    );
    let window = web_sys::window().ok_or_else(|| "Selainikkuna puuttuu".to_string())?;
    let resp_val = JsFuture::from(window.fetch_with_str(&url))
        .await
        .map_err(|_| "Verkkovirhe OpenFoodFacts-haussa".to_string())?;
    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Virheellinen vastaus".to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP-virhe {}", resp.status()));
    }
    let text_promise = resp
        .text()
        .map_err(|_| "Vastauksen luku epäonnistui".to_string())?;
    let text_val = JsFuture::from(text_promise)
        .await
        .map_err(|_| "Vastauksen luku epäonnistui".to_string())?;
    let text = text_val
        .as_string()
        .ok_or_else(|| "Tyhjä vastaus".to_string())?;

    let parsed: OffResponse =
        serde_json::from_str(&text).map_err(|_| "JSON-jäsennys epäonnistui".to_string())?;
    if parsed.status != Some(1) {
        return Err("Tuotetta ei löytynyt OpenFoodFactsista".to_string());
    }
    let product = parsed
        .product
        .ok_or_else(|| "Tuotetiedot puuttuvat".to_string())?;

    let base_name = product
        .product_name_fi
        .filter(|s| !s.trim().is_empty())
        .or_else(|| product.product_name.filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| format!("Viivakoodi {}", barcode.trim()));

    let name = match product.brands.filter(|b| !b.trim().is_empty()) {
        Some(brand) if !base_name.to_lowercase().contains(&brand.to_lowercase()) => {
            format!("{} ({})", base_name.trim(), brand.trim())
        }
        _ => base_name.trim().to_string(),
    };

    let n = product.nutriments.unwrap_or(OffNutriments {
        fat: None,
        carbs: None,
        protein: None,
        fiber: None,
        salt: None,
        kcal: None,
    });

    Ok(FoodItem {
        id: 0,
        name,
        fat: n.fat.unwrap_or(0.0).max(0.0),
        carbs: n.carbs.unwrap_or(0.0).max(0.0),
        protein: n.protein.unwrap_or(0.0).max(0.0),
        fiber: n.fiber.unwrap_or(0.0).max(0.0),
        salt: n.salt.unwrap_or(0.0).max(0.0),
        kcal: n.kcal.unwrap_or(0.0).max(0.0),
        is_custom: true,
    })
}
