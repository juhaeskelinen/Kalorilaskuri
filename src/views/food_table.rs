use dioxus::prelude::*;

use crate::components::ui::{Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader};
use crate::models::{fmt_kcal, fmt_macro, FoodItem, MealPeriod, SimpleDate};

const MAX_VISIBLE_ROWS: usize = 50;

#[component]
pub fn FoodTableView(
    foods: Vec<FoodItem>,
    selected_date: SimpleDate,
    selected_period: MealPeriod,
    on_change_period: EventHandler<MealPeriod>,
    on_add: EventHandler<(FoodItem, f32, MealPeriod)>,
) -> Element {
    let mut query = use_signal(String::new);

    let total_count = foods.len();
    let filter = query().trim().to_lowercase();

    let (matches, total_matches): (Vec<FoodItem>, usize) = if filter.is_empty() {
        (foods.into_iter().take(MAX_VISIBLE_ROWS).collect(), total_count)
    } else {
        let mut starts = Vec::new();
        let mut contains = Vec::new();
        for f in foods {
            let lower = f.name.to_lowercase();
            if lower.starts_with(&filter) {
                starts.push(f);
            } else if lower.contains(&filter) {
                contains.push(f);
            }
        }
        starts.extend(contains);
        let match_len = starts.len();
        starts.truncate(MAX_VISIBLE_ROWS);
        (starts, match_len)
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
                    input {
                        class: "ui-input",
                        r#type: "search",
                        placeholder: "Hae {total_count} elintarvikkeesta...",
                        value: "{query}",
                        oninput: move |evt| query.set(evt.value()),
                    }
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
                                                    span { class: "item-name", "{food.name}" }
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
