use dioxus::prelude::*;

use crate::components::ui::{Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader};
use crate::models::{fmt_kcal, fmt_macro, DiaryEntry, Macros, MealPeriod, SimpleDate};

#[component]
pub fn DiaryView(
    selected_date: SimpleDate,
    today: SimpleDate,
    entries: Vec<DiaryEntry>,
    on_change_date: EventHandler<SimpleDate>,
    on_update_grams: EventHandler<(u64, f32)>,
    on_remove: EventHandler<u64>,
    on_add_for_period: EventHandler<MealPeriod>,
) -> Element {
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
                        span { class: "summary-label col-carbs", "HH (g)" }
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
                                            for entry in period_entries {
                                                {
                                                    let m = entry.macros();
                                                    let id_for_input = entry.entry_id;
                                                    let id_for_remove = entry.entry_id;
                                                    let grams_str = format!("{:.0}", entry.grams);
                                                    rsx! {
                                                        tr { key: "{entry.entry_id}",
                                                            td {
                                                                div { class: "item-name-cell",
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
                                                                                    on_update_grams.call((id_for_input, val.max(0.0)));
                                                                                }
                                                                            },
                                                                        }
                                                                        span { class: "item-meta", "g" }
                                                                        Button {
                                                                            variant: ButtonVariant::Destructive,
                                                                            size: ButtonSize::Icon,
                                                                            onclick: move |_| on_remove.call(id_for_remove),
                                                                            svg {
                                                                                width: "15",
                                                                                height: "15",
                                                                                view_box: "0 0 24 24",
                                                                                fill: "none",
                                                                                stroke: "currentColor",
                                                                                stroke_width: "2",
                                                                                stroke_linecap: "round",
                                                                                stroke_linejoin: "round",
                                                                                path { d: "M3 6h18" }
                                                                                path { d: "M8 6V4h8v2" }
                                                                                path { d: "M19 6l-1 14H6L5 6" }
                                                                                path { d: "M10 11v6" }
                                                                                path { d: "M14 11v6" }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            td { class: "col-fat", "{fmt_macro(m.fat)}" }
                                                            td { class: "col-carbs", "{fmt_macro(m.carbs)}" }
                                                            td { class: "col-protein", "{fmt_macro(m.protein)}" }
                                                            td { class: "col-fiber", "{fmt_macro(m.fiber)}" }
                                                            td { class: "col-kcal", "{fmt_kcal(m.kcal)}" }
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
