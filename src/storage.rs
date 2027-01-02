use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::models::{DiaryEntry, FoodItem, MealPeriod, SimpleDate};

const CUSTOM_FOODS_KEY: &str = "kalorilaskuri_custom_foods_v1";
const DIARY_KEY: &str = "kalorilaskuri_diary_v1";
const FOOD_BACKUP_FORMAT: &str = "kalorilaskuri-foods";
const DIARY_BACKUP_FORMAT: &str = "kalorilaskuri-diary";
const BACKUP_VERSION: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct FoodBackup {
    format: String,
    version: u32,
    foods: Vec<FoodItem>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct DiaryBackup {
    format: String,
    version: u32,
    entries: Vec<DiaryEntry>,
}

type LegacyFoodRecord = (u32, String, f32, f32, f32, f32, f32);
type StoredDiaryRecord = (u64, i32, u32, u32, u32, u32, f32);

pub fn load_custom_foods() -> Result<Vec<FoodItem>, String> {
    let storage = local_storage()?;
    let Some(raw) = storage
        .get_item(CUSTOM_FOODS_KEY)
        .map_err(|_| "Omien ruoka-aineiden luku selaintallennuksesta epäonnistui")?
    else {
        return Ok(Vec::new());
    };
    parse_custom_foods(&raw)
}

pub fn save_custom_foods(foods: &[FoodItem]) -> Result<(), String> {
    let storage = local_storage()?;
    let mut ids = std::collections::HashSet::new();
    for food in foods {
        validate_food(food)?;
        if !ids.insert(food.id) {
            return Err(format!(
                "Ruoka-aineiden tallennus keskeytettiin: tunniste {} esiintyy useammin kuin kerran",
                food.id
            ));
        }
    }
    let json = serde_json::to_string(foods)
        .map_err(|error| format!("Omien ruoka-aineiden JSON-muodostus epäonnistui: {error}"))?;
    storage
        .set_item(CUSTOM_FOODS_KEY, &json)
        .map_err(|_| "Omien ruoka-aineiden tallennus selaimeen epäonnistui".to_string())
}

pub fn load_diary(foods: &[FoodItem]) -> Result<Option<Vec<DiaryEntry>>, String> {
    let storage = local_storage()?;
    let Some(raw) = storage
        .get_item(DIARY_KEY)
        .map_err(|_| "Päiväkirjan luku selaintallennuksesta epäonnistui")?
    else {
        return Ok(None);
    };
    parse_diary_entries(&raw, foods).map(Some)
}

pub fn save_diary(entries: &[DiaryEntry]) -> Result<(), String> {
    let storage = local_storage()?;
    let mut entry_ids = std::collections::HashSet::new();
    for (index, entry) in entries.iter().enumerate() {
        if SimpleDate::parse_iso(&entry.date.to_iso()).is_none() {
            return Err(format!(
                "Päiväkirjan tallennus keskeytettiin: rivin {} päivämäärä ei kelpaa",
                index + 1
            ));
        }
        if !entry.grams.is_finite() || entry.grams < 0.0 {
            return Err(format!(
                "Päiväkirjan tallennus keskeytettiin: rivin {} grammamäärä ei kelpaa",
                index + 1
            ));
        }
        validate_food(&entry.food)?;
        if !entry_ids.insert(entry.entry_id) {
            return Err(format!(
                "Päiväkirjan tallennus keskeytettiin: rivitunniste {} on toistuva",
                entry.entry_id
            ));
        }
    }
    let records: Vec<StoredDiaryRecord> = entries
        .iter()
        .map(|entry| {
            (
                entry.entry_id,
                entry.date.year,
                entry.date.month,
                entry.date.day,
                meal_period_index(entry.period),
                entry.food.id,
                entry.grams,
            )
        })
        .collect();
    let json = serde_json::to_string(&records)
        .map_err(|error| format!("Päiväkirjan JSON-muodostus epäonnistui: {error}"))?;
    storage
        .set_item(DIARY_KEY, &json)
        .map_err(|_| "Päiväkirjan tallennus selaimeen epäonnistui".to_string())
}

fn parse_custom_foods(input: &str) -> Result<Vec<FoodItem>, String> {
    let mut foods = match serde_json::from_str::<Vec<FoodItem>>(input) {
        Ok(foods) => foods,
        Err(_) => {
            let records: Vec<LegacyFoodRecord> = serde_json::from_str(input).map_err(|error| {
                format!("Omien ruoka-aineiden tallenne ei ole kelvollista JSONia: {error}")
            })?;
            records
                .into_iter()
                .map(|(id, name, fat, carbs, protein, fiber, kcal)| FoodItem {
                    id,
                    name,
                    fat,
                    carbs,
                    protein,
                    fiber,
                    salt: 0.0,
                    kcal,
                    is_custom: true,
                })
                .collect()
        }
    };
    let mut food_ids = std::collections::HashSet::new();
    for food in &mut foods {
        validate_food(food)
            .map_err(|error| format!("Tallennettu ruoka-aine on virheellinen: {error}"))?;
        if !food_ids.insert(food.id) {
            return Err(format!(
                "Tallenteessa on toistuva ruoka-ainetunniste {}",
                food.id
            ));
        }
        food.is_custom = true;
    }
    Ok(foods)
}

pub fn foods_to_backup_json(foods: &[FoodItem]) -> Result<String, String> {
    let backup = FoodBackup {
        format: FOOD_BACKUP_FORMAT.to_string(),
        version: BACKUP_VERSION,
        foods: foods.to_vec(),
    };
    serde_json::to_string_pretty(&backup).map_err(|error| error.to_string())
}

pub fn parse_foods_backup(input: &str) -> Result<Vec<FoodItem>, String> {
    let backup: FoodBackup = serde_json::from_str(input)
        .map_err(|error| format!("Ruoka-aineiden JSON ei kelpaa: {error}"))?;
    if backup.format != FOOD_BACKUP_FORMAT || backup.version != BACKUP_VERSION {
        return Err("Tiedosto ei ole tuettu ruoka-aineiden varmuuskopio".to_string());
    }

    let mut ids = std::collections::HashSet::new();
    let mut foods = backup.foods;
    for food in &mut foods {
        validate_food(food)?;
        if !ids.insert(food.id) {
            return Err(format!(
                "Ruoka-aineen tunniste {} esiintyy useammin kuin kerran",
                food.id
            ));
        }
        food.is_custom = true;
    }
    Ok(foods)
}

pub fn diary_to_backup_json(entries: &[DiaryEntry]) -> Result<String, String> {
    let backup = DiaryBackup {
        format: DIARY_BACKUP_FORMAT.to_string(),
        version: BACKUP_VERSION,
        entries: entries.to_vec(),
    };
    serde_json::to_string_pretty(&backup).map_err(|error| error.to_string())
}

pub fn parse_diary_backup(input: &str) -> Result<Vec<DiaryEntry>, String> {
    let backup: DiaryBackup = serde_json::from_str(input)
        .map_err(|error| format!("Päiväkirjan JSON ei kelpaa: {error}"))?;
    if backup.format != DIARY_BACKUP_FORMAT || backup.version != BACKUP_VERSION {
        return Err("Tiedosto ei ole tuettu päiväkirjan varmuuskopio".to_string());
    }
    for entry in &backup.entries {
        if SimpleDate::parse_iso(&entry.date.to_iso()).is_none() {
            return Err(format!("Virheellinen päivämäärä: {}", entry.date.to_iso()));
        }
        if !entry.grams.is_finite() || entry.grams < 0.0 {
            return Err("Päiväkirjamerkinnän grammamäärä ei kelpaa".to_string());
        }
        validate_food(&entry.food)?;
    }
    Ok(backup.entries)
}

fn validate_food(food: &FoodItem) -> Result<(), String> {
    let values = [food.fat, food.carbs, food.protein, food.fiber, food.kcal];
    if food.name.trim().is_empty()
        || food.name.chars().any(char::is_control)
        || values
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(format!("Ruoka-aineen '{}' tiedot eivät kelpaa", food.name));
    }
    Ok(())
}

pub fn merge_diary_entries(
    existing: &[DiaryEntry],
    incoming: Vec<DiaryEntry>,
) -> Result<(Vec<DiaryEntry>, usize), String> {
    let mut merged = existing.to_vec();
    let mut entry_ids: std::collections::HashSet<u64> =
        existing.iter().map(|entry| entry.entry_id).collect();
    let mut diary_rows: std::collections::HashSet<(i32, u32, u32, u32, u32, u32)> =
        existing.iter().map(diary_row_key).collect();
    let mut added = 0;
    let mut next_id = merged
        .iter()
        .map(|entry| entry.entry_id)
        .max()
        .unwrap_or(0)
        .checked_add(1);

    for mut candidate in incoming {
        if !diary_rows.insert(diary_row_key(&candidate)) {
            continue;
        }
        if !entry_ids.insert(candidate.entry_id) {
            let new_id = next_id.ok_or_else(|| {
                "Päiväkirjan tunnisteet ovat loppuneet; riviä ei voitu yhdistää".to_string()
            })?;
            if !entry_ids.insert(new_id) {
                return Err(
                    "Päiväkirjariville ei löytynyt vapaata tunnistetta; yhdistäminen keskeytettiin."
                        .to_string(),
                );
            }
            candidate.entry_id = new_id;
            next_id = new_id.checked_add(1);
        }
        if next_id.is_some_and(|next| candidate.entry_id >= next) {
            next_id = candidate.entry_id.checked_add(1);
        }
        merged.push(candidate);
        added += 1;
    }
    Ok((merged, added))
}

fn diary_row_key(entry: &DiaryEntry) -> (i32, u32, u32, u32, u32, u32) {
    (
        entry.date.year,
        entry.date.month,
        entry.date.day,
        meal_period_index(entry.period),
        entry.food.id,
        if entry.grams == 0.0 {
            0
        } else {
            entry.grams.to_bits()
        },
    )
}

fn parse_diary_entries(input: &str, foods: &[FoodItem]) -> Result<Vec<DiaryEntry>, String> {
    let records: Vec<StoredDiaryRecord> = serde_json::from_str(input).map_err(|error| {
        format!("Selaimeen tallennettu päiväkirja ei ole kelvollista JSONia: {error}")
    })?;
    let mut entries = Vec::with_capacity(records.len());
    let mut entry_ids = std::collections::HashSet::new();
    for (index, (entry_id, year, month, day, period_index, food_id, grams)) in
        records.into_iter().enumerate()
    {
        let date = SimpleDate::new(year, month, day);
        if SimpleDate::parse_iso(&date.to_iso()).is_none() {
            return Err(format!(
                "Selaimeen tallennetun päiväkirjarivin {} päivämäärä ei kelpaa",
                index + 1
            ));
        }
        if !grams.is_finite() || grams < 0.0 {
            return Err(format!(
                "Selaimeen tallennetun päiväkirjarivin {} grammamäärä ei kelpaa",
                index + 1
            ));
        }
        if !entry_ids.insert(entry_id) {
            return Err(format!("Päiväkirjassa on toistuva rivitunniste {entry_id}"));
        }
        let period = MealPeriod::ALL
            .get(period_index as usize)
            .copied()
            .ok_or_else(|| {
                format!(
                    "Selaimeen tallennetun päiväkirjarivin {} ateria-aika ei kelpaa",
                    index + 1
                )
            })?;
        let food = foods
            .iter()
            .find(|food| food.id == food_id)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "Päiväkirjarivin {} ruoka-ainetta (ID {food_id}) ei löydy. Tuo ruoka-aineiden varmuuskopio ensin.",
                    index + 1
                )
            })?;
        entries.push(DiaryEntry {
            entry_id,
            date,
            period,
            food,
            grams,
        });
    }
    Ok(entries)
}

fn meal_period_index(period: MealPeriod) -> u32 {
    match period {
        MealPeriod::Aamu => 0,
        MealPeriod::Aamupaiva => 1,
        MealPeriod::Paiva => 2,
        MealPeriod::Iltapaiva => 3,
        MealPeriod::Ilta => 4,
    }
}

fn local_storage() -> Result<web_sys::Storage, String> {
    let window = web_sys::window().ok_or("Selaimen ikkunaa ei löytynyt")?;
    window
        .local_storage()
        .map_err(|_| "Selaimen paikallistallennukseen ei ole käyttöoikeutta".to_string())?
        .ok_or_else(|| "Selaimen paikallistallennus ei ole käytettävissä".to_string())
}

pub fn foods_to_csv(foods: &[FoodItem]) -> String {
    // UTF-8 BOM + puolipiste erottimena, jotta Excel ja Fineli-tyyli aukeavat suoraan.
    let mut out = String::from("\u{FEFF}ID;Nimi;Rasva;Hiilihydraatit;Proteiini;Kuitu;Kcal\n");
    for f in foods {
        let name = csv_safe_text(&f.name);
        out.push_str(&format!(
            "{};{};{:.1};{:.1};{:.1};{:.1};{:.0}\n",
            f.id, name, f.fat, f.carbs, f.protein, f.fiber, f.kcal
        ));
    }
    out
}

fn csv_safe_text(value: &str) -> String {
    let first_meaningful = value
        .trim_start_matches(|character: char| character.is_whitespace() || character == '\u{FEFF}');
    let safe_value = if matches!(first_meaningful.chars().next(), Some('=' | '+' | '-' | '@')) {
        format!("'{value}")
    } else {
        value.to_string()
    };
    format!("\"{}\"", safe_value.replace('"', "\"\""))
}

pub fn download_file(filename: &str, content: &str, mime: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("Selaimen ikkunaa ei löytynyt")?;
    let document = window
        .document()
        .ok_or("Selaimen dokumenttia ei löytynyt")?;
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));

    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = Blob::new_with_str_sequence_and_options(&parts, &opts)
        .map_err(|_| "Varmuuskopiotiedoston luonti epäonnistui".to_string())?;
    let anchor = document
        .create_element("a")
        .map_err(|_| "Latauslinkin luonti epäonnistui".to_string())?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Latauslinkin luonti epäonnistui".to_string())?;
    let body = document.body().ok_or("Sivun sisältöä ei löytynyt")?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Varmuuskopiotiedoston latauksen valmistelu epäonnistui".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    let result = body
        .append_child(&anchor)
        .map(|_| {
            anchor.click();
            let _ = body.remove_child(&anchor);
        })
        .map_err(|_| "Varmuuskopion latauksen käynnistys epäonnistui".to_string());
    let _ = Url::revoke_object_url(&url);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_food() -> FoodItem {
        FoodItem {
            id: 42,
            name: "Testiruoka".to_string(),
            fat: 1.0,
            carbs: 2.0,
            protein: 3.0,
            fiber: 4.0,
            kcal: 50.0,
            salt: 0.0,
            is_custom: true,
        }
    }

    fn sample_entry(entry_id: u64, grams: f32) -> DiaryEntry {
        DiaryEntry {
            entry_id,
            date: SimpleDate::new(2027, 1, 1),
            period: MealPeriod::Aamu,
            food: sample_food(),
            grams,
        }
    }

    #[test]
    fn backup_json_round_trips_foods_and_diary() {
        let food = sample_food();
        let food_json = foods_to_backup_json(std::slice::from_ref(&food)).unwrap();
        assert_eq!(parse_foods_backup(&food_json).unwrap(), vec![food.clone()]);

        let entry = sample_entry(10, 125.0);
        let diary_json = diary_to_backup_json(std::slice::from_ref(&entry)).unwrap();
        assert_eq!(parse_diary_backup(&diary_json).unwrap(), vec![entry]);
    }

    #[test]
    fn diary_merge_skips_matching_rows_and_resolves_id_collisions() {
        let existing = vec![sample_entry(1, 100.0)];
        let incoming = vec![
            sample_entry(99, 100.0),
            sample_entry(1, 150.0),
            sample_entry(1, 150.0),
        ];

        let (merged, added) = merge_diary_entries(&existing, incoming).unwrap();

        assert_eq!(added, 1);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].entry_id, 1);
        assert_eq!(merged[1].entry_id, 2);
        assert_eq!(merged[1].grams, 150.0);
    }

    #[test]
    fn food_import_rejects_unknown_backup_format() {
        assert!(parse_foods_backup(r#"{"format":"other","version":1,"foods":[]}"#).is_err());
    }

    #[test]
    fn custom_food_storage_reads_legacy_and_current_formats() {
        let food = sample_food();
        let legacy = r#"[[42,"Testiruoka",1,2,3,4,50]]"#;
        assert_eq!(parse_custom_foods(legacy).unwrap(), vec![food.clone()]);

        let current = serde_json::to_string(std::slice::from_ref(&food)).unwrap();
        assert_eq!(parse_custom_foods(&current).unwrap(), vec![food]);
    }

    #[test]
    fn csv_escapes_names_and_neutralizes_formula_prefixes() {
        let mut food = sample_food();
        food.name = "  =1+1;\"nimi\"".to_string();

        let csv = foods_to_csv(&[food]);

        assert!(csv.contains("\"'  =1+1;\"\"nimi\"\"\""));
    }

    #[test]
    fn local_diary_parser_rejects_invalid_period_and_missing_food() {
        let food = sample_food();
        let invalid_period = "[[1,2027,1,1,99,42,100]]";
        let missing_food = "[[1,2027,1,1,0,99,100]]";

        assert!(parse_diary_entries(invalid_period, std::slice::from_ref(&food)).is_err());
        assert!(parse_diary_entries(missing_food, &[food]).is_err());
    }

    #[test]
    fn diary_merge_reports_id_exhaustion_instead_of_wrapping() {
        let existing = vec![sample_entry(u64::MAX, 100.0)];
        let incoming = vec![sample_entry(u64::MAX, 150.0)];

        assert!(merge_diary_entries(&existing, incoming).is_err());
    }
}
