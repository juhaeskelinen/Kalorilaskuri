use dioxus::prelude::*;

mod components;
mod models;
mod storage;
mod views;

use components::ui::Badge;
use models::{load_fineli_foods, mock_initial_diary, DiaryEntry, FoodItem, MealPeriod, SimpleDate};
use storage::{
    download_file, foods_to_csv, foods_to_pretty_json, load_custom_foods, load_diary,
    save_custom_foods, save_diary,
};
use views::diary::DiaryView;
use views::food_table::FoodTableView;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const TODAY: SimpleDate = SimpleDate::new(2027, 1, 1);

#[derive(Clone, Copy, PartialEq)]
enum ActiveTab {
    Diary,
    Table,
}

fn merge_foods(base: Vec<FoodItem>, custom: &[FoodItem]) -> Vec<FoodItem> {
    let mut merged = base;
    for cf in custom {
        if let Some(existing) = merged.iter_mut().find(|f| f.id == cf.id) {
            *existing = cf.clone();
        } else {
            merged.push(cf.clone());
        }
    }
    merged
}

fn current_period() -> MealPeriod {
    let hour = js_sys::Date::new_0().get_hours();
    MealPeriod::from_hour(hour)
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let base_foods = use_signal(load_fineli_foods);
    let mut custom_foods = use_signal(load_custom_foods);
    let mut diary = use_signal(|| {
        let initial_merged = merge_foods(base_foods.peek().clone(), &custom_foods.peek());
        load_diary(&initial_merged).unwrap_or_else(|| mock_initial_diary(&initial_merged, TODAY))
    });
    let mut next_entry_id = use_signal(|| {
        diary.peek().iter().map(|entry| entry.entry_id).max().unwrap_or(99) + 1
    });
    let mut next_custom_food_id = use_signal(|| {
        let max_id = custom_foods
            .peek()
            .iter()
            .map(|f| f.id)
            .max()
            .unwrap_or(999_999);
        max_id.max(999_999) + 1
    });
    let mut active_tab = use_signal(|| ActiveTab::Diary);
    let mut selected_date = use_signal(|| TODAY);
    let mut selected_period = use_signal(current_period);

    let all_foods = merge_foods(base_foods(), &custom_foods());
    let custom_count = custom_foods().len();

    let add_to_diary = move |(food, grams, period): (FoodItem, f32, MealPeriod)| {
        let id = next_entry_id();
        next_entry_id.set(id + 1);
        let mut entries = diary.write();
        entries.push(DiaryEntry {
            entry_id: id,
            date: selected_date(),
            period,
            food,
            grams,
        });
        save_diary(&entries);
        active_tab.set(ActiveTab::Diary);
    };

    let create_new_food =
        move |(name, fat, carbs, protein, fiber, kcal, period): (
            String,
            f32,
            f32,
            f32,
            f32,
            f32,
            MealPeriod,
        )| {
            let fid = next_custom_food_id();
            next_custom_food_id.set(fid + 1);
            let food = FoodItem {
                id: fid,
                name,
                fat,
                carbs,
                protein,
                fiber,
                kcal,
                is_custom: true,
            };
            {
                let mut cf = custom_foods.write();
                cf.push(food.clone());
                save_custom_foods(&cf);
            }
            let eid = next_entry_id();
            next_entry_id.set(eid + 1);
            let mut entries = diary.write();
            entries.push(DiaryEntry {
                entry_id: eid,
                date: selected_date(),
                period,
                food,
                grams: 100.0,
            });
            save_diary(&entries);
            active_tab.set(ActiveTab::Diary);
        };

    let edit_entry_food = move |(entry_id, updated): (u64, FoodItem)| {
        // Päivitä päiväkirjamerkintä
        {
            let mut entries = diary.write();
            if let Some(entry) = entries.iter_mut().find(|e| e.entry_id == entry_id) {
                entry.food = updated.clone();
            }
            save_diary(&entries);
        }
        // Tallenna paikalliseen omiin ruoka-aineisiin (korvaa jos sama ID)
        {
            let mut cf = custom_foods.write();
            if let Some(existing) = cf.iter_mut().find(|f| f.id == updated.id) {
                *existing = updated;
            } else {
                cf.push(updated);
            }
            save_custom_foods(&cf);
        }
    };

    let update_grams = move |(entry_id, grams): (u64, f32)| {
        let mut entries = diary.write();
        if let Some(entry) = entries.iter_mut().find(|e| e.entry_id == entry_id) {
            entry.grams = grams;
        }
        save_diary(&entries);
    };

    let remove_entry = move |entry_id: u64| {
        let mut entries = diary.write();
        entries.retain(|e| e.entry_id != entry_id);
        save_diary(&entries);
    };

    let export_csv = move |_| {
        let csv = foods_to_csv(&custom_foods());
        download_file("omat_ruoka_aineet.csv", &csv, "text/csv;charset=utf-8");
    };

    let export_json = move |_| {
        let json = foods_to_pretty_json(&custom_foods());
        download_file("omat_ruoka_aineet.json", &json, "application/json;charset=utf-8");
    };

    let day_entries = diary();
    let day_count = day_entries
        .iter()
        .filter(|e| e.date == selected_date())
        .count();

    let mut recent_food_ids: Vec<u32> = Vec::new();
    let mut today_sorted: Vec<DiaryEntry> = day_entries
        .into_iter()
        .filter(|e| e.date == selected_date())
        .collect();
    today_sorted.sort_by(|a, b| b.entry_id.cmp(&a.entry_id));
    for e in today_sorted {
        if !recent_food_ids.contains(&e.food.id) {
            recent_food_ids.push(e.food.id);
        }
    }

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

            // Välilehdet (Päiväkirja / Lisää)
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
                        on_edit_food: edit_entry_food,
                        on_remove: remove_entry,
                        on_add_for_period: move |period| {
                            selected_period.set(period);
                            active_tab.set(ActiveTab::Table);
                        },
                    }
                },
                ActiveTab::Table => rsx! {
                    FoodTableView {
                        foods: all_foods,
                        recent_food_ids,
                        custom_count,
                        selected_date: selected_date(),
                        selected_period: selected_period(),
                        on_change_period: move |p| selected_period.set(p),
                        on_add: add_to_diary,
                        on_create_new: create_new_food,
                        on_export_csv: export_csv,
                        on_export_json: export_json,
                    }
                },
            }
        }
    }
}
