use dioxus::prelude::*;

use crate::components::ui::{
    Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader,
};
use crate::models::{fmt_kcal, fmt_macro, DiaryEntry, FoodItem, Macros, MealPeriod, SimpleDate};

fn parse_num(s: &str) -> f32 {
    s.trim()
        .replace(',', ".")
        .parse::<f32>()
        .unwrap_or(0.0)
        .max(0.0)
}

#[component]
pub fn DiaryView(
    selected_date: SimpleDate,
    today: SimpleDate,
    entries: Vec<DiaryEntry>,
    on_change_date: EventHandler<SimpleDate>,
    on_update_grams: EventHandler<(u64, f32)>,
    on_edit_food: EventHandler<(u64, FoodItem)>,
    on_remove: EventHandler<u64>,
    on_add_for_period: EventHandler<MealPeriod>,
) -> Element {
    let mut editing_entry_id = use_signal(|| None::<u64>);
    let mut edit_name = use_signal(String::new);
    let mut edit_fat = use_signal(String::new);
    let mut edit_carbs = use_signal(String::new);
    let mut edit_protein = use_signal(String::new);
    let mut edit_fiber = use_signal(String::new);
    let mut edit_salt = use_signal(String::new);
    let mut edit_kcal = use_signal(String::new);

    let day_entries: Vec<DiaryEntry> = entries
        .into_iter()
        .filter(|e| e.date == selected_date)
        .collect();

    let mut totals = Macros::default();
    for entry in &day_entries {
        totals.add(entry.macros());
    }

    let is_today = selected_date == today;
    let date_iso = selected_date.to_iso();

    rsx! {
        // Päivämäärän valinta / historia
        Card {
            CardContent {
                div { class: "date-nav",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        onclick: move |_| on_change_date.call(selected_date.add_days(-1)),
                        "←"
                    }
                    div { class: "date-nav-center",
                        input {
                            class: "ui-date-input",
                            r#type: "date",
                            aria_label: "Valitse päivämäärä",
                            value: "{date_iso}",
                            onchange: move |evt| {
                                if let Some(d) = SimpleDate::parse_iso(&evt.value()) {
                                    on_change_date.call(d);
                                }
                            },
                        }
                        if is_today {
                            span { class: "item-meta", "Tänään ({selected_date.to_fi()})" }
                        } else {
                            button {
                                r#type: "button",
                                class: "link-btn",
                                onclick: move |_| on_change_date.call(today),
                                "Palaa tänään"
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        onclick: move |_| on_change_date.call(selected_date.add_days(1)),
                        "→"
                    }
                }
            }
        }

        // Yhteenvetokortti koko päivän makroista
        Card {
            CardContent {
                div { class: "summary-grid",
                    div { class: "summary-cell",
                        span { class: "summary-label col-fat", "R (g)" }
                        span { class: "summary-value col-fat", "{fmt_macro(totals.fat)}" }
                    }
                    div { class: "summary-cell",
                        span { class: "summary-label col-carbs", "H (g)" }
                        span { class: "summary-value col-carbs", "{fmt_macro(totals.carbs)}" }
                    }
                    div { class: "summary-cell",
                        span { class: "summary-label col-protein", "P (g)" }
                        span { class: "summary-value col-protein", "{fmt_macro(totals.protein)}" }
                    }
                    div { class: "summary-cell",
                        span { class: "summary-label col-fiber", "K (g)" }
                        span { class: "summary-value col-fiber", "{fmt_macro(totals.fiber)}" }
                    }
                    div { class: "summary-cell",
                        span { class: "summary-label col-fiber", "S (g)" }
                        span { class: "summary-value col-fiber", "{fmt_macro(totals.salt)}" }
                    }
                    div { class: "summary-cell",
                        span { class: "summary-label col-kcal", "kcal" }
                        span { class: "summary-value col-kcal", "{fmt_kcal(totals.kcal)}" }
                    }
                }
            }
        }

        // Päivän jaksot: Aamu, Aamupäivä, Päivä, Iltapäivä, Ilta
        for period in MealPeriod::ALL {
            {
                let period_entries: Vec<DiaryEntry> = day_entries
                    .iter()
                    .filter(|e| e.period == period)
                    .cloned()
                    .collect();
                let mut period_totals = Macros::default();
                for entry in &period_entries {
                    period_totals.add(entry.macros());
                }

                rsx! {
                    Card { key: "{period.label()}",
                        CardHeader {
                            div { class: "period-header-left",
                                h2 { class: "ui-card-title", "{period.label()}" }
                                if !period_entries.is_empty() {
                                    Badge { "{fmt_kcal(period_totals.kcal)} kcal" }
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| on_add_for_period.call(period),
                                "+ Lisää"
                            }
                        }

                        if !period_entries.is_empty() {
                            CardContent { flush: true,
                                div { class: "ui-table-wrap",
                                    table { class: "ui-table diary-table",
                                        tbody {
                                            for entry in period_entries {
                                                {
                                                    let m = entry.macros();
                                                    let entry_id = entry.entry_id;
                                                    let is_editing = editing_entry_id() == Some(entry_id);
                                                    let food_for_edit = entry.food.clone();
                                                    let food_id = entry.food.id;
                                                    let grams_str = format!("{:.0}", entry.grams);

                                                    rsx! {
                                                        tr { key: "{entry_id}",
                                                            td { colspan: 6, class: "diary-entry-cell",
                                                                div { class: "item-name-cell",
                                                                    div { class: "item-name-row",
                                                                        span { class: "item-name", "{entry.food.name}" }
                                                                        div { class: "entry-controls",
                                                                            input {
                                                                                class: "ui-input ui-input--compact",
                                                                                r#type: "number",
                                                                                min: "0",
                                                                                step: "5",
                                                                                aria_label: "Määrä grammoina",
                                                                                value: "{grams_str}",
                                                                                oninput: move |evt| {
                                                                                    if let Ok(val) = evt.value().replace(',', ".").parse::<f32>() {
                                                                                        on_update_grams.call((entry_id, val.max(0.0)));
                                                                                    }
                                                                                },
                                                                            }
                                                                            span { class: "item-meta", "g" }
                                                                        }
                                                                        div { class: "diary-row-actions",
                                                                            Button {
                                                                                variant: ButtonVariant::Ghost,
                                                                                size: ButtonSize::Icon,
                                                                                onclick: move |_| {
                                                                                    if is_editing {
                                                                                        editing_entry_id.set(None);
                                                                                    } else {
                                                                                        edit_name.set(food_for_edit.name.clone());
                                                                                        edit_fat.set(format!("{:.1}", food_for_edit.fat));
                                                                                        edit_carbs.set(format!("{:.1}", food_for_edit.carbs));
                                                                                        edit_protein.set(format!("{:.1}", food_for_edit.protein));
                                                                                        edit_fiber.set(format!("{:.1}", food_for_edit.fiber));
                                                                                        edit_salt.set(format!("{:.1}", food_for_edit.salt));
                                                                                        edit_kcal.set(format!("{:.0}", food_for_edit.kcal));
                                                                                        editing_entry_id.set(Some(entry_id));
                                                                                    }
                                                                                },
                                                                                svg {
                                                                                    width: "14",
                                                                                    height: "14",
                                                                                    view_box: "0 0 24 24",
                                                                                    fill: "none",
                                                                                    stroke: "currentColor",
                                                                                    stroke_width: "2",
                                                                                    stroke_linecap: "round",
                                                                                    stroke_linejoin: "round",
                                                                                    path { d: "M12 20h9" }
                                                                                    path { d: "M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                div { class: "diary-macro-values",
                                                                    div { class: "diary-macro-value col-fat", "{fmt_macro(m.fat)}" }
                                                                    div { class: "diary-macro-value col-carbs", "{fmt_macro(m.carbs)}" }
                                                                    div { class: "diary-macro-value col-protein", "{fmt_macro(m.protein)}" }
                                                                    div { class: "diary-macro-value col-fiber", "{fmt_macro(m.fiber)}" }
                                                                    div { class: "diary-macro-value col-fiber", "{fmt_macro(m.salt)}" }
                                                                    div { class: "diary-macro-value col-kcal", "{fmt_kcal(m.kcal)}" }
                                                                }
                                                            }
                                                        }

                                                        if is_editing {
                                                            tr { key: "edit-{entry_id}",
                                                                td { colspan: 7, class: "edit-row-cell",
                                                                    div { class: "food-edit-form",
                                                                        p { class: "ui-card-description", "Muokkaa / 100 g (tallentuu omiin)" }
                                                                        input {
                                                                            class: "ui-input",
                                                                            r#type: "text",
                                                                            value: "{edit_name}",
                                                                            oninput: move |evt| edit_name.set(evt.value()),
                                                                        }
                                                                        div { class: "macro-input-grid",
                                                                            label { class: "macro-field",
                                                                                span { class: "col-fat", "R (g)" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "0.1",
                                                                                    min: "0",
                                                                                    value: "{edit_fat}",
                                                                                    oninput: move |evt| edit_fat.set(evt.value()),
                                                                                }
                                                                            }
                                                                            label { class: "macro-field",
                                                                                span { class: "col-carbs", "H (g)" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "0.1",
                                                                                    min: "0",
                                                                                    value: "{edit_carbs}",
                                                                                    oninput: move |evt| edit_carbs.set(evt.value()),
                                                                                }
                                                                            }
                                                                            label { class: "macro-field",
                                                                                span { class: "col-protein", "P (g)" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "0.1",
                                                                                    min: "0",
                                                                                    value: "{edit_protein}",
                                                                                    oninput: move |evt| edit_protein.set(evt.value()),
                                                                                }
                                                                            }
                                                                            label { class: "macro-field",
                                                                                span { class: "col-fiber", "K (g)" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "0.1",
                                                                                    min: "0",
                                                                                    value: "{edit_fiber}",
                                                                                    oninput: move |evt| edit_fiber.set(evt.value()),
                                                                                }
                                                                            }
                                                                            label { class: "macro-field",
                                                                                span { class: "col-fiber", "S (g)" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "0.1",
                                                                                    min: "0",
                                                                                    value: "{edit_salt}",
                                                                                    oninput: move |evt| edit_salt.set(evt.value()),
                                                                                }
                                                                            }
                                                                            label { class: "macro-field",
                                                                                span { class: "col-kcal", "kcal" }
                                                                                input {
                                                                                    class: "ui-input",
                                                                                    r#type: "number",
                                                                                    step: "1",
                                                                                    min: "0",
                                                                                    value: "{edit_kcal}",
                                                                                    oninput: move |evt| edit_kcal.set(evt.value()),
                                                                                }
                                                                            }
                                                                        }
                                                                        div { class: "form-actions",
                                                                            Button {
                                                                                variant: ButtonVariant::Primary,
                                                                                size: ButtonSize::Sm,
                                                                                disabled: edit_name().trim().is_empty(),
                                                                                onclick: move |_| {
                                                                                    let name = edit_name().trim().to_string();
                                                                                    if !name.is_empty() {
                                                                                        let updated = FoodItem {
                                                                                            id: food_id,
                                                                                            name,
                                                                                            fat: parse_num(&edit_fat()),
                                                                                            carbs: parse_num(&edit_carbs()),
                                                                                            protein: parse_num(&edit_protein()),
                                                                                            fiber: parse_num(&edit_fiber()),
                                                                                            salt: parse_num(&edit_salt()),
                                                                                            kcal: parse_num(&edit_kcal()),
                                                                                            is_custom: true,
                                                                                        };
                                                                                        on_edit_food.call((entry_id, updated));
                                                                                        editing_entry_id.set(None);
                                                                                    }
                                                                                },
                                                                                "Tallenna"
                                                                            }
                                                                            Button {
                                                                                variant: ButtonVariant::Ghost,
                                                                                size: ButtonSize::Sm,
                                                                                onclick: move |_| editing_entry_id.set(None),
                                                                                "Peruuta"
                                                                            }
                                                                            Button {
                                                                                variant: ButtonVariant::Destructive,
                                                                                size: ButtonSize::Sm,
                                                                                onclick: move |_| {
                                                                                    editing_entry_id.set(None);
                                                                                    on_remove.call(entry_id);
                                                                                },
                                                                                "Poista"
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
                                    }
                                }
                            }
                        } else {
                            div { class: "period-empty", "Ei merkintöjä." }
                        }
                    }
                }
            }
        }
    }
}
