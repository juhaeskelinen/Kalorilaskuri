use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::models::{
    parse_compact_foods, DiaryEntry, FoodItem, MealPeriod, SimpleDate,
};

const CUSTOM_FOODS_KEY: &str = "kalorilaskuri_custom_foods_v1";
const DIARY_KEY: &str = "kalorilaskuri_diary_v1";

pub fn load_custom_foods() -> Vec<FoodItem> {
    let Some(storage) = local_storage() else {
        return Vec::new();
    };
    let Ok(Some(raw)) = storage.get_item(CUSTOM_FOODS_KEY) else {
        return Vec::new();
    };
    parse_compact_foods(&raw, true)
}

pub fn save_custom_foods(foods: &[FoodItem]) {
    let Some(storage) = local_storage() else {
        return;
    };
    let json = foods_to_compact_json(foods);
    let _ = storage.set_item(CUSTOM_FOODS_KEY, &json);
}

pub fn load_diary(foods: &[FoodItem]) -> Option<Vec<DiaryEntry>> {
    let storage = local_storage()?;
    let raw = storage.get_item(DIARY_KEY).ok()??;
    let entries = parse_diary_entries(&raw, foods);
    Some(entries)
}

pub fn save_diary(entries: &[DiaryEntry]) {
    let Some(storage) = local_storage() else {
        return;
    };
    let mut json = String::from("[");
    for (idx, entry) in entries.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "[{},{},{},{},{},{},{:.1}]",
            entry.entry_id,
            entry.date.year,
            entry.date.month,
            entry.date.day,
            meal_period_index(entry.period),
            entry.food.id,
            entry.grams
        ));
    }
    json.push(']');
    let _ = storage.set_item(DIARY_KEY, &json);
}

fn parse_diary_entries(input: &str, foods: &[FoodItem]) -> Vec<DiaryEntry> {
    let mut entries = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'[' {
            i += 1;
            continue;
        }
        if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 1;
            continue;
        }
        i += 1;

        let mut values = [0.0f64; 7];
        let mut ok = true;
        for (idx, value) in values.iter_mut().enumerate() {
            let delim = if idx == 6 { b']' } else { b',' };
            let Some((text, next)) = read_until(input, i, delim) else {
                ok = false;
                break;
            };
            *value = text.trim().parse::<f64>().unwrap_or(-1.0);
            i = next + 1;
        }
        if !ok || values.iter().any(|v| *v < 0.0) {
            continue;
        }

        let entry_id = values[0] as u64;
        let date = SimpleDate::new(values[1] as i32, values[2] as u32, values[3] as u32);
        let period = meal_period_from_index(values[4] as usize);
        let food_id = values[5] as u32;
        let grams = values[6] as f32;
        if let Some(food) = foods.iter().find(|food| food.id == food_id) {
            entries.push(DiaryEntry {
                entry_id,
                date,
                period,
                food: food.clone(),
                grams,
            });
        }
    }
    entries
}

fn read_until(s: &str, start: usize, delim: u8) -> Option<(&str, usize)> {
    let pos = s.as_bytes()[start..].iter().position(|&b| b == delim)?;
    let end = start + pos;
    Some((&s[start..end], end))
}

fn meal_period_index(period: MealPeriod) -> usize {
    MealPeriod::ALL.iter().position(|p| *p == period).unwrap_or(0)
}

fn meal_period_from_index(index: usize) -> MealPeriod {
    MealPeriod::ALL.get(index).copied().unwrap_or(MealPeriod::Ilta)
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn foods_to_compact_json(foods: &[FoodItem]) -> String {
    let mut out = String::from("[");
    for (idx, f) in foods.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let escaped = f.name.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&format!(
            "[{},\"{}\",{:.1},{:.1},{:.1},{:.1},{:.0}]",
            f.id, escaped, f.fat, f.carbs, f.protein, f.fiber, f.kcal
        ));
    }
    out.push(']');
    out
}

pub fn foods_to_pretty_json(foods: &[FoodItem]) -> String {
    let mut out = String::from("[\n");
    for (idx, f) in foods.iter().enumerate() {
        let escaped = f.name.replace('\\', "\\\\").replace('"', "\\\"");
        let comma = if idx + 1 < foods.len() { "," } else { "" };
        out.push_str(&format!(
            "  {{\"id\":{},\"name\":\"{}\",\"fat\":{:.1},\"carbs\":{:.1},\"protein\":{:.1},\"fiber\":{:.1},\"kcal\":{:.0}}}{}\n",
            f.id, escaped, f.fat, f.carbs, f.protein, f.fiber, f.kcal, comma
        ));
    }
    out.push(']');
    out
}

pub fn foods_to_csv(foods: &[FoodItem]) -> String {
    // UTF-8 BOM + puolipiste erottimena, jotta Excel ja Fineli-tyyli aukeavat suoraan.
    let mut out = String::from("\u{FEFF}ID;Nimi;Rasva;Hiilihydraatit;Proteiini;Kuitu;Kcal\n");
    for f in foods {
        let safe_name = f.name.replace(';', ",");
        out.push_str(&format!(
            "{};{};{:.1};{:.1};{:.1};{:.1};{:.0}\n",
            f.id, safe_name, f.fat, f.carbs, f.protein, f.fiber, f.kcal
        ));
    }
    out
}

pub fn download_file(filename: &str, content: &str, mime: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));

    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Ok(el) = document.create_element("a") else {
        let _ = Url::revoke_object_url(&url);
        return;
    };
    if let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() {
        anchor.set_href(&url);
        anchor.set_download(filename);
        if let Some(body) = document.body() {
            let _ = body.append_child(&anchor);
            anchor.click();
            let _ = body.remove_child(&anchor);
        }
    }
    let _ = Url::revoke_object_url(&url);
}
