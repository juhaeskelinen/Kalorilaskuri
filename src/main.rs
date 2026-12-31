use dioxus::prelude::*;

mod components;
mod models;
mod views;

use components::ui::Badge;
use models::{load_fineli_foods, mock_initial_diary, DiaryEntry, FoodItem, MealPeriod, SimpleDate};
use views::diary::DiaryView;
use views::food_table::FoodTableView;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const TODAY: SimpleDate = SimpleDate::new(2027, 1, 1);

#[derive(Clone, Copy, PartialEq)]
enum ActiveTab {
    Diary,
    Table,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let foods = use_signal(load_fineli_foods);
    let mut diary = use_signal(|| mock_initial_diary(&foods.peek(), TODAY));
    let mut next_id = use_signal(|| 100u64);
    let mut active_tab = use_signal(|| ActiveTab::Diary);
    let mut selected_date = use_signal(|| TODAY);
    let mut selected_period = use_signal(|| MealPeriod::Paiva);

    let add_to_diary = move |(food, grams, period): (FoodItem, f32, MealPeriod)| {
        let id = next_id();
        next_id.set(id + 1);
        diary.write().push(DiaryEntry {
            entry_id: id,
            date: selected_date(),
            period,
            food,
            grams,
        });
        active_tab.set(ActiveTab::Diary);
    };

    let update_grams = move |(entry_id, grams): (u64, f32)| {
        if let Some(entry) = diary.write().iter_mut().find(|e| e.entry_id == entry_id) {
            entry.grams = grams;
        }
    };

    let remove_entry = move |entry_id: u64| {
        diary.write().retain(|e| e.entry_id != entry_id);
    };

    let day_count = diary()
        .iter()
        .filter(|e| e.date == selected_date())
        .count();

    rsx! {
        document::Meta { name: "theme-color", content: "#18181b" }
        document::Meta { name: "mobile-web-app-capable", content: "yes" }
        document::Meta { name: "apple-mobile-web-app-capable", content: "yes" }
        document::Meta { name: "apple-mobile-web-app-status-bar-style", content: "default" }
        document::Meta { name: "apple-mobile-web-app-title", content: "Kalorit" }
        document::Link { rel: "manifest", href: "manifest.json" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: "icon.svg" }
        document::Link { rel: "apple-touch-icon", href: "icon-192.png" }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Script {
            r#"if ('serviceWorker' in navigator) {{
  window.addEventListener('load', () => navigator.serviceWorker.register('./sw.js').catch(() => {{}}));
}}"#
        }

        main { class: "app-shell",
            header { class: "app-header",
                div {
                    h1 { class: "app-title", "Kalorilaskuri" }
                    p { class: "app-subtitle", "Päiväkirja & ravintoarvotaulukko" }
                }
                Badge { "Fineli Rel 20" }
            }

            // Välilehdet (Päiväkirja / Taulukko)
            nav { class: "ui-tabs-list", role: "tablist",
                button {
                    r#type: "button",
                    role: "tab",
                    class: if active_tab() == ActiveTab::Diary {
                        "ui-tab-trigger ui-tab-trigger--active"
                    } else {
                        "ui-tab-trigger"
                    },
                    onclick: move |_| active_tab.set(ActiveTab::Diary),
                    "Päiväkirja ({day_count})"
                }
                button {
                    r#type: "button",
                    role: "tab",
                    class: if active_tab() == ActiveTab::Table {
                        "ui-tab-trigger ui-tab-trigger--active"
                    } else {
                        "ui-tab-trigger"
                    },
                    onclick: move |_| active_tab.set(ActiveTab::Table),
                    "Lisää"
                }
            }

            match active_tab() {
                ActiveTab::Diary => rsx! {
                    DiaryView {
                        selected_date: selected_date(),
                        today: TODAY,
                        entries: diary(),
                        on_change_date: move |d| selected_date.set(d),
                        on_update_grams: update_grams,
                        on_remove: remove_entry,
                        on_add_for_period: move |period| {
                            selected_period.set(period);
                            active_tab.set(ActiveTab::Table);
                        },
                    }
                },
                ActiveTab::Table => rsx! {
                    FoodTableView {
                        foods: foods(),
                        selected_date: selected_date(),
                        selected_period: selected_period(),
                        on_change_period: move |p| selected_period.set(p),
                        on_add: add_to_diary,
                    }
                },
            }
        }
    }
}
