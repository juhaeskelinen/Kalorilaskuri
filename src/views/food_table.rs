use dioxus::prelude::*;

use crate::components::ui::{Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader};
use crate::models::{fmt_kcal, fmt_macro, FoodItem, MealPeriod, SimpleDate};

#[component]
pub fn FoodTableView(
    foods: Vec<FoodItem>,
    selected_date: SimpleDate,
    selected_period: MealPeriod,
    on_change_period: EventHandler<MealPeriod>,
    on_add: EventHandler<(FoodItem, f32, MealPeriod)>,
) -> Element {
    let mut query = use_signal(String::new);

    let filter = query().trim().to_lowercase();
    let filtered: Vec<FoodItem> = if filter.is_empty() {
        foods
    } else {
        foods
            .into_iter()
            .filter(|f| f.name.to_lowercase().contains(&filter))
            .collect()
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
                Badge { "{filtered.len()} kpl" }
            }

            CardContent {
                div { class: "table-controls",
                    input {
                        class: "ui-input",
                        r#type: "search",
                        placeholder: "Hae elintarviketta...",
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
                            if filtered.is_empty() {
                                tr {
                                    td { colspan: 6, class: "empty-state", "Ei hakutuloksia." }
                                }
                            }
                            for food in filtered {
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
