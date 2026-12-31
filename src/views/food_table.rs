use dioxus::prelude::*;

use crate::components::ui::{Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader};
use crate::models::{fmt_kcal, fmt_macro, FoodItem, MealPeriod, SimpleDate};

const MAX_VISIBLE_ROWS: usize = 50;

fn parse_num(s: &str) -> f32 {
    s.trim()
        .replace(',', ".")
        .parse::<f32>()
        .unwrap_or(0.0)
        .max(0.0)
}

#[component]
pub fn FoodTableView(
    foods: Vec<FoodItem>,
    recent_food_ids: Vec<u32>,
    custom_count: usize,
    selected_date: SimpleDate,
    selected_period: MealPeriod,
    on_change_period: EventHandler<MealPeriod>,
    on_add: EventHandler<(FoodItem, f32, MealPeriod)>,
    on_create_new: EventHandler<(String, f32, f32, f32, f32, f32, MealPeriod)>,
    on_export_csv: EventHandler<()>,
    on_export_json: EventHandler<()>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut show_new_form = use_signal(|| false);

    let mut new_name = use_signal(String::new);
    let mut new_fat = use_signal(String::new);
    let mut new_carbs = use_signal(String::new);
    let mut new_protein = use_signal(String::new);
    let mut new_fiber = use_signal(String::new);
    let mut new_kcal = use_signal(String::new);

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
                    h2 { class: "ui-card-title", "Lisää" }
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
                        placeholder: "Hae {total_count} elintarvikkeesta...",
                        value: "{query}",
                        oninput: move |evt| query.set(evt.value()),
                    }
                    div { class: "export-bar",
                        Button {
                            variant: if show_new_form() { ButtonVariant::Outline } else { ButtonVariant::Primary },
                            size: ButtonSize::Sm,
                            onclick: move |_| show_new_form.set(!show_new_form()),
                            if show_new_form() { "Sulje lomake" } else { "+ Uusi" }
                        }
                        if custom_count > 0 {
                            div { class: "export-actions",
                                Badge { "Omat: {custom_count}" }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| on_export_csv.call(()),
                                    "CSV"
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| on_export_json.call(()),
                                    "JSON"
                                }
                            }
                        }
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
                            span { class: "col-carbs", "HH (g)" }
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
                                        parse_num(&new_kcal()),
                                        selected_period,
                                    ));
                                    new_name.set(String::new());
                                    new_fat.set(String::new());
                                    new_carbs.set(String::new());
                                    new_protein.set(String::new());
                                    new_fiber.set(String::new());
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
                    table { class: "ui-table",
                        thead {
                            tr {
                                th { "Nimi" }
                                th { class: "col-fat", title: "Rasva (g)", "R" }
                                th { class: "col-carbs", title: "Hiilihydraatit (g)", "HH" }
                                th { class: "col-protein", title: "Proteiinit (g)", "P" }
                                th { class: "col-fiber", title: "Kuidut (g)", "K" }
                                th { class: "col-kcal", title: "Kalorit (kcal)", "kcal" }
                            }
                        }
                        tbody {
                            if matches.is_empty() {
                                tr {
                                    td { colspan: 6, class: "empty-state", "Ei hakutuloksia." }
                                }
                            }
                            for food in matches {
                                {
                                    let food_for_btn = food.clone();
                                    rsx! {
                                        tr { key: "{food.id}",
                                            td {
                                                div { class: "item-name-row",
                                                    div { class: "item-name-cell",
                                                        span { class: "item-name", "{food.name}" }
                                                        if recent_food_ids.contains(&food.id) {
                                                            span { class: "item-meta", "Käytetty" }
                                                        } else if food.is_custom {
                                                            span { class: "item-meta", "Oma" }
                                                        }
                                                    }
                                                    Button {
                                                        variant: ButtonVariant::Outline,
                                                        size: ButtonSize::Icon,
                                                        onclick: move |_| on_add.call((food_for_btn.clone(), 100.0, selected_period)),
                                                        "+"
                                                    }
                                                }
                                            }
                                            td { class: "col-fat", "{fmt_macro(food.fat)}" }
                                            td { class: "col-carbs", "{fmt_macro(food.carbs)}" }
                                            td { class: "col-protein", "{fmt_macro(food.protein)}" }
                                            td { class: "col-fiber", "{fmt_macro(food.fiber)}" }
                                            td { class: "col-kcal", "{fmt_kcal(food.kcal)}" }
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
                    span { class: "col-fat", "R = Rasva (g)" }
                    span { class: "col-carbs", "HH = Hiilihydr. (g)" }
                    span { class: "col-protein", "P = Proteiini (g)" }
                    span { class: "col-fiber", "K = Kuitu (g)" }
                }
            }
        }
    }
}
