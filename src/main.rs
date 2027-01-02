use dioxus::prelude::*;

mod components;
mod models;
mod openfoodfacts;
mod storage;
mod views;

use components::ui::{Badge, Button, ButtonSize, ButtonVariant};
use models::{load_fineli_foods, mock_initial_diary, DiaryEntry, FoodItem, MealPeriod, SimpleDate};
use storage::{
    diary_to_backup_json, download_file, foods_to_backup_json, foods_to_csv, load_custom_foods,
    load_diary, merge_diary_entries, parse_diary_backup, parse_foods_backup, save_custom_foods,
    save_diary,
};
use views::diary::DiaryView;
use views::food_table::FoodTableView;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const TODAY: SimpleDate = SimpleDate::new(2027, 1, 1);
const MAX_BACKUP_FILE_SIZE: u64 = 10 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq)]
enum ActiveTab {
    Diary,
    Table,
    Backup,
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

fn same_food_data(left: &FoodItem, right: &FoodItem) -> bool {
    left.id == right.id
        && left.name == right.name
        && left.fat == right.fat
        && left.carbs == right.carbs
        && left.protein == right.protein
        && left.fiber == right.fiber
        && left.kcal == right.kcal
}

fn next_food_id(foods: &[FoodItem]) -> Option<u32> {
    foods
        .iter()
        .map(|food| food.id)
        .max()
        .unwrap_or(999_999)
        .max(999_999)
        .checked_add(1)
        .filter(|id| *id < u32::MAX)
}

fn following_food_id(id: u32) -> Option<u32> {
    id.checked_add(1).filter(|next| *next < u32::MAX)
}

fn next_diary_id(entries: &[DiaryEntry]) -> Option<u64> {
    entries
        .iter()
        .map(|entry| entry.entry_id)
        .max()
        .unwrap_or(99)
        .checked_add(1)
        .filter(|id| *id < u64::MAX)
}

fn following_diary_id(id: u64) -> Option<u64> {
    id.checked_add(1).filter(|next| *next < u64::MAX)
}

fn require_loaded_store(loaded: bool, name: &str, mut status: Signal<String>) -> bool {
    if loaded {
        true
    } else {
        status.set(format!(
            "{name} ei latautunut oikein. Tietoja ei tallenneta ennen kuin tuot toimivan varmuuskopion."
        ));
        false
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let base_foods = use_signal(load_fineli_foods);
    let loaded_custom_foods = use_signal(load_custom_foods);
    let mut custom_foods = use_signal(|| match loaded_custom_foods.peek().as_ref() {
        Ok(foods) => foods.clone(),
        Err(_) => Vec::new(),
    });
    let mut custom_store_loaded = use_signal(|| loaded_custom_foods.peek().is_ok());
    let loaded_diary = use_signal(|| {
        let initial_merged = merge_foods(base_foods.peek().clone(), &custom_foods.peek());
        load_diary(&initial_merged)
    });
    let mut diary = use_signal(|| match loaded_diary.peek().as_ref() {
        Ok(Some(entries)) => entries.clone(),
        Ok(None) => {
            let initial_merged = merge_foods(base_foods.peek().clone(), &custom_foods.peek());
            mock_initial_diary(&initial_merged, TODAY)
        }
        Err(_) => Vec::new(),
    });
    let mut diary_store_loaded = use_signal(|| loaded_diary.peek().is_ok());
    let mut next_entry_id = use_signal(|| next_diary_id(&diary.peek()));
    let mut next_custom_food_id = use_signal(|| next_food_id(&custom_foods.peek()));
    let mut active_tab = use_signal(|| ActiveTab::Diary);
    let mut selected_date = use_signal(|| TODAY);
    let mut selected_period = use_signal(current_period);
    let mut data_status = use_signal(|| {
        let mut errors = Vec::new();
        if let Err(error) = loaded_custom_foods.peek().as_ref() {
            errors.push(format!("Ruoka-aineiden lataus: {error}"));
        }
        if let Err(error) = loaded_diary.peek().as_ref() {
            errors.push(format!("Päiväkirjan lataus: {error}"));
        }
        errors.join(" ")
    });

    let all_foods = merge_foods(base_foods(), &custom_foods());
    let custom_count = custom_foods().len();

    let add_to_diary = move |(food, grams, period): (FoodItem, f32, MealPeriod)| {
        if !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status) {
            return;
        }
        let Some(id) = next_entry_id() else {
            data_status
                .set("Päiväkirjan tunnisteet ovat loppuneet; merkintää ei lisätty.".to_string());
            return;
        };
        let mut entries = diary();
        entries.push(DiaryEntry {
            entry_id: id,
            date: selected_date(),
            period,
            food,
            grams,
        });
        match save_diary(&entries) {
            Ok(()) => {
                *diary.write() = entries;
                next_entry_id.set(following_diary_id(id));
                active_tab.set(ActiveTab::Diary);
            }
            Err(error) => data_status.set(format!(
                "Päiväkirjamerkintää ei lisätty, koska tallennus epäonnistui: {error}"
            )),
        }
    };

    let create_new_food = move |(name, fat, carbs, protein, fiber, salt, kcal, period): (
        String,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        MealPeriod,
    )| {
        if !require_loaded_store(custom_store_loaded(), "Ruoka-aineet", data_status)
            || !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status)
        {
            return;
        }
        let (Some(fid), Some(eid)) = (next_custom_food_id(), next_entry_id()) else {
            data_status.set(
                "Uusia ruoka-aine- tai päiväkirjatunnisteita ei ole enää saatavilla.".to_string(),
            );
            return;
        };
        let food = FoodItem {
            id: fid,
            name,
            fat,
            carbs,
            protein,
            fiber,
            salt,
            kcal,
            is_custom: true,
        };
        let mut updated_foods = custom_foods();
        updated_foods.push(food.clone());
        if let Err(error) = save_custom_foods(&updated_foods) {
            data_status.set(format!(
                "Uutta ruoka-ainetta ei lisätty, koska tallennus epäonnistui: {error}"
            ));
            return;
        }
        *custom_foods.write() = updated_foods;
        custom_store_loaded.set(true);
        next_custom_food_id.set(following_food_id(fid));
        let mut entries = diary();
        entries.push(DiaryEntry {
            entry_id: eid,
            date: selected_date(),
            period,
            food,
            grams: 100.0,
        });
        match save_diary(&entries) {
            Ok(()) => {
                *diary.write() = entries;
                next_entry_id.set(following_diary_id(eid));
                active_tab.set(ActiveTab::Diary);
            }
            Err(error) => data_status.set(format!(
                "Ruoka-aine tallentui, mutta päiväkirjamerkintää ei lisätty: {error}"
            )),
        }
    };

    let edit_entry_food = move |(entry_id, updated): (u64, FoodItem)| {
        if !require_loaded_store(custom_store_loaded(), "Ruoka-aineet", data_status)
            || !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status)
        {
            return;
        }
        let mut updated_entries = diary();
        let Some(entry) = updated_entries
            .iter_mut()
            .find(|entry| entry.entry_id == entry_id)
        else {
            return;
        };
        entry.food = updated.clone();

        let mut updated_foods = custom_foods();
        if let Some(existing) = updated_foods.iter_mut().find(|food| food.id == updated.id) {
            *existing = updated;
        } else {
            updated_foods.push(updated);
        }
        if let Err(error) = save_custom_foods(&updated_foods) {
            data_status.set(format!("Ruoka-aineen muutosta ei tallennettu: {error}"));
            return;
        }
        *custom_foods.write() = updated_foods;
        custom_store_loaded.set(true);

        if let Err(error) = save_diary(&updated_entries) {
            *diary.write() = updated_entries;
            data_status.set(format!(
                "Ruoka-aine tallentui, mutta päiväkirjamuutoksen tallennus epäonnistui: {error}"
            ));
        } else {
            *diary.write() = updated_entries;
        }
    };

    let update_grams = move |(entry_id, grams): (u64, f32)| {
        if !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status) {
            return;
        }
        let mut entries = diary();
        let Some(entry) = entries.iter_mut().find(|entry| entry.entry_id == entry_id) else {
            return;
        };
        entry.grams = grams;
        match save_diary(&entries) {
            Ok(()) => *diary.write() = entries,
            Err(error) => data_status.set(format!("Määrän muutosta ei tallennettu: {error}")),
        }
    };

    let remove_entry = move |entry_id: u64| {
        if !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status) {
            return;
        }
        let mut entries = diary();
        entries.retain(|entry| entry.entry_id != entry_id);
        match save_diary(&entries) {
            Ok(()) => *diary.write() = entries,
            Err(error) => data_status.set(format!("Riviä ei poistettu: {error}")),
        }
    };

    let export_csv = move |_| {
        if !require_loaded_store(custom_store_loaded(), "Ruoka-aineet", data_status) {
            return;
        }
        let csv = foods_to_csv(&custom_foods());
        match download_file("omat_ruoka-aineet.csv", &csv, "text/csv;charset=utf-8") {
            Ok(()) => data_status.set("CSV-tiedosto ladattu.".to_string()),
            Err(error) => data_status.set(format!("CSV-vienti epäonnistui: {error}")),
        }
    };

    let mut export_foods_backup = move |_| {
        if !require_loaded_store(custom_store_loaded(), "Ruoka-aineet", data_status) {
            return;
        }
        let result = foods_to_backup_json(&custom_foods()).and_then(|json| {
            download_file(
                "omat-ruoka-aineet.json",
                &json,
                "application/json;charset=utf-8",
            )
        });
        match result {
            Ok(()) => data_status.set("Ruoka-aineiden varmuuskopio ladattu.".to_string()),
            Err(error) => data_status.set(format!("Varmuuskopion vienti epäonnistui: {error}")),
        }
    };

    let mut export_diary_backup = move |_| {
        if !require_loaded_store(diary_store_loaded(), "Päiväkirja", data_status) {
            return;
        }
        let result = diary_to_backup_json(&diary()).and_then(|json| {
            download_file("paivakirja.json", &json, "application/json;charset=utf-8")
        });
        match result {
            Ok(()) => data_status.set("Päiväkirjan varmuuskopio ladattu.".to_string()),
            Err(error) => data_status.set(format!("Varmuuskopion vienti epäonnistui: {error}")),
        }
    };

    let import_foods = move |event: FormEvent| {
        let Some(file) = event.files().into_iter().next() else {
            return;
        };
        if file.size() > MAX_BACKUP_FILE_SIZE {
            data_status.set(format!(
                "Tiedosto '{}' ylittää 10 Mt:n tuontirajan.",
                file.name()
            ));
            return;
        }
        spawn(async move {
            let result = async {
                let contents = file.read_string().await.map_err(|error| {
                    format!("Tiedoston '{}' lukeminen epäonnistui: {error}", file.name())
                })?;
                parse_foods_backup(&contents)
            }
            .await;

            match result {
                Ok(imported) => {
                    let imported_count = imported.len();
                    let mut updated = custom_foods();
                    for food in imported {
                        if let Some(existing) = updated.iter_mut().find(|item| item.id == food.id) {
                            *existing = food;
                        } else {
                            updated.push(food);
                        }
                    }

                    match save_custom_foods(&updated) {
                        Ok(()) => {
                            let next_id = next_food_id(&updated);
                            let available_foods = merge_foods(base_foods(), &updated);
                            *custom_foods.write() = updated;
                            custom_store_loaded.set(true);
                            next_custom_food_id.set(next_id);
                            let mut status = format!(
                                "Tuotiin tai päivitettiin {imported_count} omaa ruoka-ainetta."
                            );
                            if !diary_store_loaded() {
                                match load_diary(&available_foods) {
                                    Ok(Some(entries)) => {
                                        next_entry_id.set(next_diary_id(&entries));
                                        *diary.write() = entries;
                                        diary_store_loaded.set(true);
                                        status.push_str(" Aiempi päiväkirja saatiin ladattua.");
                                    }
                                    Ok(None) => {
                                        let entries = mock_initial_diary(&available_foods, TODAY);
                                        next_entry_id.set(next_diary_id(&entries));
                                        *diary.write() = entries;
                                        diary_store_loaded.set(true);
                                        status.push_str(
                                            " Paikallista päiväkirjaa ei ollut; aloitushistoria alustettiin.",
                                        );
                                    }
                                    Err(error) => status.push_str(&format!(
                                        " Päiväkirjan lataus vaatii varmuuskopion: {error}"
                                    )),
                                }
                            }
                            data_status.set(status);
                        }
                        Err(error) => data_status
                            .set(format!("Ruoka-aineiden tallennus epäonnistui: {error}")),
                    }
                }
                Err(error) => {
                    data_status.set(format!("Ruoka-aineiden tuonti epäonnistui: {error}"))
                }
            }
        });
    };

    let import_diary = move |event: FormEvent| {
        if !require_loaded_store(custom_store_loaded(), "Ruoka-aineet", data_status) {
            return;
        }
        let Some(file) = event.files().into_iter().next() else {
            return;
        };
        if file.size() > MAX_BACKUP_FILE_SIZE {
            data_status.set(format!(
                "Tiedosto '{}' ylittää 10 Mt:n tuontirajan.",
                file.name()
            ));
            return;
        }
        let base = base_foods();
        spawn(async move {
            let result = async {
                let contents = file.read_string().await.map_err(|error| {
                    format!("Tiedoston '{}' lukeminen epäonnistui: {error}", file.name())
                })?;
                parse_diary_backup(&contents)
            }
            .await;

            match result {
                Ok(mut imported) => {
                    let imported_count = imported.len();
                    let mut updated_foods = custom_foods();
                    for entry in &mut imported {
                        let known_food = updated_foods
                            .iter()
                            .chain(base.iter())
                            .find(|food| food.id == entry.food.id)
                            .cloned();
                        if let Some(known) = known_food {
                            if same_food_data(&known, &entry.food) {
                                entry.food = known;
                                continue;
                            }
                        }
                        entry.food.is_custom = true;
                        if let Some(existing) = updated_foods
                            .iter_mut()
                            .find(|food| food.id == entry.food.id)
                        {
                            *existing = entry.food.clone();
                        } else {
                            updated_foods.push(entry.food.clone());
                        }
                    }

                    match merge_diary_entries(&diary(), imported) {
                        Err(error) => data_status.set(format!(
                            "Päiväkirjan yhdistäminen epäonnistui: {error}"
                        )),
                        Ok((updated_diary, added)) => match save_custom_foods(&updated_foods) {
                            Err(error) => data_status.set(format!(
                                "Tuonti keskeytettiin: ruoka-aineiden tallennus epäonnistui: {error}"
                            )),
                            Ok(()) => {
                                *custom_foods.write() = updated_foods.clone();
                                custom_store_loaded.set(true);
                                if let Err(error) = save_diary(&updated_diary) {
                                    data_status.set(format!(
                                        "Ruoka-aineet tallentuivat, mutta päiväkirjan tallennus epäonnistui: {error}"
                                    ));
                                } else {
                                    let next_id = next_diary_id(&updated_diary);
                                    *diary.write() = updated_diary;
                                    diary_store_loaded.set(true);
                                    next_entry_id.set(next_id);
                                    active_tab.set(ActiveTab::Diary);
                                    data_status.set(format!(
                                        "Tuotiin {added} uutta päiväkirjariviä; {} päällekkäistä riviä ohitettiin.",
                                        imported_count.saturating_sub(added)
                                    ));
                                }
                            }
                        },
                    }
                }
                Err(error) => data_status.set(format!("Päiväkirjan tuonti epäonnistui: {error}")),
            }
        });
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
    today_sorted.sort_by_key(|a| std::cmp::Reverse(a.entry_id));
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
        document::Script { src: "barcode.js" }
        document::Script {
            r#"if ('serviceWorker' in navigator) {{
  window.addEventListener('load', () => navigator.serviceWorker.register('./sw.js').catch(() => {{}}));
}}"#
        }

        main { class: "app-shell",
            header { class: "app-header",
                div {
                    h1 { class: "app-title", "Kalorilaskuri" }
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
                button {
                    r#type: "button",
                    role: "tab",
                    class: if active_tab() == ActiveTab::Backup {
                        "ui-tab-trigger ui-tab-trigger--active"
                    } else {
                        "ui-tab-trigger"
                    },
                    onclick: move |_| active_tab.set(ActiveTab::Backup),
                    aria_label: "Asetukset",
                    title: "Asetukset",
                    svg {
                        width: "18",
                        height: "18",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        circle { cx: "12", cy: "12", r: "3" }
                        path { d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" }
                    }
                }
            }

            if !data_status().is_empty() {
                p { class: "backup-status", role: "status", "{data_status}" }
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
                    }
                },
                ActiveTab::Backup => rsx! {
                    section { class: "backup-panel",
                        div { class: "backup-description",
                            h2 { class: "ui-card-title", "Varmuuskopiot" }
                            p {
                                "Lataus menee selaimen latauskansioon. Aseta latauskansioksi OneDrive tai siirrä tiedostot sinne. Ruoka-aineet yhdistetään tunnisteella; päiväkirjan päällekkäiset rivit ohitetaan."
                            }
                        }
                        div { class: "backup-actions",
                            label {
                                r#for: "foods-backup-import",
                                class: "ui-btn ui-btn--outline ui-btn--sm",
                                "Tuo ruoka-aineet"
                            }
                            input {
                                id: "foods-backup-import",
                                class: "backup-file-input",
                                r#type: "file",
                                accept: ".json,application/json",
                                onchange: import_foods,
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| export_foods_backup(()),
                                "Vie ruoka-aineet"
                            }
                            label {
                                r#for: "diary-backup-import",
                                class: "ui-btn ui-btn--outline ui-btn--sm",
                                "Tuo päiväkirja"
                            }
                            input {
                                id: "diary-backup-import",
                                class: "backup-file-input",
                                r#type: "file",
                                accept: ".json,application/json",
                                onchange: import_diary,
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| export_diary_backup(()),
                                "Vie päiväkirja"
                            }
                        }
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_allocators_stop_before_integer_overflow() {
        let food = FoodItem {
            id: u32::MAX,
            name: "Testi".to_string(),
            fat: 0.0,
            carbs: 0.0,
            protein: 0.0,
            fiber: 0.0,
            kcal: 0.0,
            salt: 0.0,
            is_custom: true,
        };
        let entry = DiaryEntry {
            entry_id: u64::MAX,
            date: TODAY,
            period: MealPeriod::Aamu,
            food: food.clone(),
            grams: 1.0,
        };

        assert_eq!(next_food_id(&[food]), None);
        assert_eq!(following_food_id(u32::MAX), None);
        assert_eq!(next_diary_id(&[entry]), None);
        assert_eq!(following_diary_id(u64::MAX), None);
    }
}
