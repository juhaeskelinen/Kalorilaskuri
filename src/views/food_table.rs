use dioxus::prelude::*;

use crate::components::ui::{
    Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader,
};
use crate::models::{fmt_kcal, fmt_macro, FoodItem, MealPeriod, SimpleDate};
use crate::openfoodfacts::{fetch_by_barcode, is_barcode};

const MAX_VISIBLE_ROWS: usize = 50;

fn parse_num(s: &str) -> f32 {
    s.trim()
        .replace(',', ".")
        .parse::<f32>()
        .unwrap_or(0.0)
        .max(0.0)
}

pub type NewFoodInput = (String, f32, f32, f32, f32, f32, f32, MealPeriod);

#[component]
pub fn FoodTableView(
    foods: Vec<FoodItem>,
    recent_food_ids: Vec<u32>,
    custom_count: usize,
    selected_date: SimpleDate,
    selected_period: MealPeriod,
    on_change_period: EventHandler<MealPeriod>,
    on_add: EventHandler<(FoodItem, f32, MealPeriod)>,
    on_create_new: EventHandler<NewFoodInput>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut show_new_form = use_signal(|| false);

    let mut new_name = use_signal(String::new);
    let mut new_fat = use_signal(String::new);
    let mut new_carbs = use_signal(String::new);
    let mut new_protein = use_signal(String::new);
    let mut new_fiber = use_signal(String::new);
    let mut new_salt = use_signal(String::new);
    let mut new_kcal = use_signal(String::new);

    let mut off_loading = use_signal(|| false);
    let mut off_error = use_signal(|| None::<String>);
    let mut off_result = use_signal(|| None::<FoodItem>);
    let mut scanning = use_signal(|| false);
    let mut grams_by_id = use_signal(std::collections::HashMap::<u32, f32>::new);

    let total_count = foods.len();
    let filter = query().trim().to_lowercase();

    let (matches, total_matches): (Vec<FoodItem>, usize) = {
        let mut recent_bucket: Vec<(usize, FoodItem)> = Vec::new();
        let mut custom_starts = Vec::new();
        let mut custom_contains = Vec::new();
        let mut starts = Vec::new();
        let mut contains = Vec::new();

        for f in foods {
            if !filter.is_empty() && !f.name.to_lowercase().contains(&filter) {
                continue;
            }
            if let Some(pos) = recent_food_ids.iter().position(|&id| id == f.id) {
                recent_bucket.push((pos, f));
                continue;
            }
            let lower = f.name.to_lowercase();
            let is_prefix = filter.is_empty() || lower.starts_with(&filter);
            match (f.is_custom, is_prefix) {
                (true, true) => custom_starts.push(f),
                (true, false) => custom_contains.push(f),
                (false, true) => starts.push(f),
                (false, false) => contains.push(f),
            }
        }

        recent_bucket.sort_by_key(|(pos, _)| *pos);
        let mut ordered: Vec<FoodItem> = recent_bucket.into_iter().map(|(_, f)| f).collect();
        ordered.extend(custom_starts);
        ordered.extend(custom_contains);
        ordered.extend(starts);
        ordered.extend(contains);

        let match_len = if filter.is_empty() {
            total_count
        } else {
            ordered.len()
        };
        ordered.truncate(MAX_VISIBLE_ROWS);
        (ordered, match_len)
    };

    rsx! {
        Card {
            CardHeader {
                div {
                    h2 { class: "ui-card-title", "Fineli + OpenFoodFacts" }
                    p { class: "ui-card-description",
                        "Arvot / 100 g · Lisätään: {selected_date.to_fi()}"
                    }
                }
                Badge { "{total_matches} kpl" }
            }

            CardContent {
                div { class: "table-controls",
                    div { class: "period-pills",
                        for period in MealPeriod::ALL {
                            button {
                                r#type: "button",
                                key: "{period.label()}",
                                class: if selected_period == period {
                                    "period-pill period-pill--active"
                                } else {
                                    "period-pill"
                                },
                                onclick: move |_| on_change_period.call(period),
                                "{period.label()}"
                            }
                        }
                    }
                    input {
                        class: "ui-input",
                        r#type: "search",
                        placeholder: "Hae nimellä tai viivakoodilla",
                        value: "{query}",
                        oninput: move |evt| {
                            query.set(evt.value());
                            off_error.set(None);
                            off_result.set(None);
                        },
                        onkeydown: move |evt| {
                            if evt.key() == Key::Enter && is_barcode(&query()) && !off_loading() {
                                let code = query().trim().to_string();
                                off_loading.set(true);
                                off_error.set(None);
                                off_result.set(None);
                                spawn(async move {
                                    match fetch_by_barcode(&code).await {
                                        Ok(item) => off_result.set(Some(item)),
                                        Err(err) => off_error.set(Some(err)),
                                    }
                                    off_loading.set(false);
                                });
                            }
                        },
                    }
                    if is_barcode(&query()) && off_result().is_none() {
                        if off_loading() {
                            p { class: "item-meta", role: "status", "Haetaan OpenFoodFactsista..." }
                        } else if !scanning() {
                            Button {
                                variant: ButtonVariant::Primary,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    let code = query().trim().to_string();
                                    off_loading.set(true);
                                    off_error.set(None);
                                    off_result.set(None);
                                    spawn(async move {
                                        match fetch_by_barcode(&code).await {
                                            Ok(item) => off_result.set(Some(item)),
                                            Err(err) => off_error.set(Some(err)),
                                        }
                                        off_loading.set(false);
                                    });
                                },
                                "Hae OpenFoodFacts: {query().trim()}"
                            }
                        }
                    }
                    div { class: "export-bar",
                        div { class: "export-actions",
                            Button {
                                variant: if show_new_form() { ButtonVariant::Outline } else { ButtonVariant::Primary },
                                size: ButtonSize::Sm,
                                onclick: move |_| show_new_form.set(!show_new_form()),
                                if show_new_form() { "Sulje lomake" } else { "+ Uusi" }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    if scanning() {
                                        scanning.set(false);
                                        spawn(async move {
                                            let _ = document::eval("await window.kalorilaskuriStopLiveScan();").await;
                                        });
                                    } else {
                                        scanning.set(true);
                                        off_error.set(None);
                                        off_result.set(None);
                                        spawn(async move {
                                            let res = document::eval("return await window.kalorilaskuriStartLiveScan('live-barcode-reader');").await;
                                            let raw = res
                                                .ok()
                                                .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
                                                .unwrap_or_default();
                                            if let Some(msg) = raw.strip_prefix("ERROR:") {
                                                scanning.set(false);
                                                off_error.set(Some(msg.to_string()));
                                            } else if !raw.is_empty() {
                                                query.set(raw.clone());
                                                off_loading.set(true);
                                                scanning.set(false);
                                                match fetch_by_barcode(&raw).await {
                                                    Ok(item) => off_result.set(Some(item)),
                                                    Err(err) => off_error.set(Some(err)),
                                                }
                                                off_loading.set(false);
                                            } else {
                                                scanning.set(false);
                                            }
                                        });
                                    }
                                },
                                if scanning() { "Sulje kamera" } else { "Skannaa" }
                            }
                            label {
                                class: "ui-btn ui-btn--outline ui-btn--sm",
                                r#for: "barcode-image-input",
                                "+ Kuva"
                            }
                            input {
                                id: "barcode-image-input",
                                r#type: "file",
                                accept: "image/*",
                                style: "display:none",
                                onchange: move |_| {
                                    off_loading.set(true);
                                    off_error.set(None);
                                    off_result.set(None);
                                    spawn(async move {
                                        let res = document::eval("return await window.kalorilaskuriScanBarcode('barcode-image-input');").await;
                                        let raw = res
                                            .ok()
                                            .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
                                            .unwrap_or_default();
                                        if let Some(msg) = raw.strip_prefix("ERROR:") {
                                            off_error.set(Some(msg.to_string()));
                                            off_loading.set(false);
                                        } else if raw.is_empty() {
                                            off_loading.set(false);
                                        } else {
                                            query.set(raw.clone());
                                            match fetch_by_barcode(&raw).await {
                                                Ok(item) => off_result.set(Some(item)),
                                                Err(err) => off_error.set(Some(err)),
                                            }
                                            off_loading.set(false);
                                        }
                                    });
                                },
                            }
                        }
                        if custom_count > 0 {
                            div { class: "export-actions",
                                Badge { "Omat: {custom_count}" }
                            }
                        }
                    }
                }
            }

            if scanning() {
                div { class: "scanner-box",
                    div { id: "live-barcode-reader" }
                    p { class: "item-meta", "Osoita kamera viivakoodiin — tunnistuu automaattisesti." }
                }
            }

            if let Some(err) = off_error() {
                div { class: "period-empty col-fat", "{err}" }
            }

            if let Some(item) = off_result() {
                div { class: "food-edit-form",
                    p { class: "ui-card-description", "OpenFoodFacts (/ 100 g)" }
                    div { class: "item-name-row",
                        span { class: "item-name", "{item.name}" }
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                on_create_new.call((
                                    item.name.clone(),
                                    item.fat,
                                    item.carbs,
                                    item.protein,
                                    item.fiber,
                                    item.salt,
                                    item.kcal,
                                    selected_period,
                                ));
                                off_result.set(None);
                            },
                            "+ Lisää & tallenna"
                        }
                    }
                    p { class: "item-meta",
                        "R {fmt_macro(item.fat)} · H {fmt_macro(item.carbs)} · P {fmt_macro(item.protein)} · K {fmt_macro(item.fiber)} · S {fmt_macro(item.salt)} · {fmt_kcal(item.kcal)} kcal"
                    }
                }
            }

            if show_new_form() {
                div { class: "food-edit-form",
                    p { class: "ui-card-description", "Uusi elintarvike (arvot / 100 g)" }
                    input {
                        class: "ui-input",
                        r#type: "text",
                        placeholder: "Nimi (esim. Oma proteiinipatukka)",
                        value: "{new_name}",
                        oninput: move |evt| new_name.set(evt.value()),
                    }
                    div { class: "macro-input-grid",
                        label { class: "macro-field",
                            span { class: "col-fat", "R (g)" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "0.1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_fat}",
                                oninput: move |evt| new_fat.set(evt.value()),
                            }
                        }
                        label { class: "macro-field",
                            span { class: "col-carbs", "H (g)" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "0.1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_carbs}",
                                oninput: move |evt| new_carbs.set(evt.value()),
                            }
                        }
                        label { class: "macro-field",
                            span { class: "col-protein", "P (g)" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "0.1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_protein}",
                                oninput: move |evt| new_protein.set(evt.value()),
                            }
                        }
                        label { class: "macro-field",
                            span { class: "col-fiber", "K (g)" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "0.1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_fiber}",
                                oninput: move |evt| new_fiber.set(evt.value()),
                            }
                        }
                        label { class: "macro-field",
                            span { class: "col-fiber", "S (g)" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "0.1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_salt}",
                                oninput: move |evt| new_salt.set(evt.value()),
                            }
                        }
                        label { class: "macro-field",
                            span { class: "col-kcal", "kcal" }
                            input {
                                class: "ui-input",
                                r#type: "number",
                                step: "1",
                                min: "0",
                                placeholder: "0",
                                value: "{new_kcal}",
                                oninput: move |evt| new_kcal.set(evt.value()),
                            }
                        }
                    }
                    div { class: "form-actions",
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            disabled: new_name().trim().is_empty(),
                            onclick: move |_| {
                                let name = new_name().trim().to_string();
                                if !name.is_empty() {
                                    on_create_new.call((
                                        name,
                                        parse_num(&new_fat()),
                                        parse_num(&new_carbs()),
                                        parse_num(&new_protein()),
                                        parse_num(&new_fiber()),
                                        parse_num(&new_salt()),
                                        parse_num(&new_kcal()),
                                        selected_period,
                                    ));
                                    new_name.set(String::new());
                                    new_fat.set(String::new());
                                    new_carbs.set(String::new());
                                    new_protein.set(String::new());
                                    new_fiber.set(String::new());
                                    new_salt.set(String::new());
                                    new_kcal.set(String::new());
                                    show_new_form.set(false);
                                }
                            },
                            "Tallenna & lisää"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| show_new_form.set(false),
                            "Peruuta"
                        }
                    }
                }
            }

            CardContent { flush: true,
                div { class: "ui-table-wrap",
                    table { class: "ui-table diary-table",
                        tbody {
                            if matches.is_empty() {
                                tr {
                                    td { class: "empty-state", "Ei hakutuloksia." }
                                }
                            }
                            for food in matches {
                                {
                                    let food_for_btn = food.clone();
                                    let food_id = food.id;
                                    let grams = grams_by_id()
                                        .get(&food_id)
                                        .copied()
                                        .unwrap_or(100.0);
                                    let grams_str = format!("{grams:.0}");
                                    rsx! {
                                        tr { key: "{food_id}",
                                            td { class: "diary-entry-cell",
                                                div { class: "item-name-cell",
                                                    div { class: "item-name-row",
                                                        div { class: "item-name-cell",
                                                            span { class: "item-name", "{food.name}" }
                                                            if food.is_custom {
                                                                span { class: "item-meta", "Oma" }
                                                            }
                                                        }
                                                        div { class: "diary-row-actions",
                                                            input {
                                                                class: "ui-input ui-input--compact",
                                                                r#type: "number",
                                                                min: "0",
                                                                step: "5",
                                                                aria_label: "Määrä grammoina",
                                                                value: "{grams_str}",
                                                                oninput: move |evt| {
                                                                    if let Ok(val) = evt.value().replace(',', ".").parse::<f32>() {
                                                                        grams_by_id.write().insert(food_id, val.max(0.0));
                                                                    }
                                                                },
                                                            }
                                                            span { class: "item-meta", "g" }
                                                            Button {
                                                                variant: ButtonVariant::Outline,
                                                                size: ButtonSize::Icon,
                                                                onclick: move |_| {
                                                                    let amount = grams_by_id()
                                                                        .get(&food_id)
                                                                        .copied()
                                                                        .unwrap_or(100.0);
                                                                    on_add.call((food_for_btn.clone(), amount, selected_period));
                                                                },
                                                                "+"
                                                            }
                                                        }
                                                    }
                                                    div { class: "diary-macro-values",
                                                        div { class: "diary-macro-value col-fat", "{fmt_macro(food.fat)}" }
                                                        div { class: "diary-macro-value col-carbs", "{fmt_macro(food.carbs)}" }
                                                        div { class: "diary-macro-value col-protein", "{fmt_macro(food.protein)}" }
                                                        div { class: "diary-macro-value col-fiber", "{fmt_macro(food.fiber)}" }
                                                        div { class: "diary-macro-value col-kcal", "{fmt_kcal(food.kcal)}, {fmt_macro(food.salt)}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if total_matches > MAX_VISIBLE_ROWS {
                    div { class: "period-empty",
                        "Näytetään {MAX_VISIBLE_ROWS} / {total_matches} tulosta — tarkenna hakua."
                    }
                }
                div { class: "legend-row",
                    span { class: "col-fat", "R = Rasva" }
                    span { class: "col-carbs", "H = Hiilihydr." }
                    span { class: "col-protein", "P = Proteiini" }
                    span { class: "col-fiber", "K = Kuitu" }
                    span { class: "col-kcal", "kcal, S = Energia, suola (/ 100 g / ml)" }
                }
            }
        }
    }
}
