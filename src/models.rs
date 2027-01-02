/// Päivän jaksot.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum MealPeriod {
    Aamu,
    Aamupaiva,
    Paiva,
    Iltapaiva,
    Ilta,
}

impl MealPeriod {
    pub const ALL: [MealPeriod; 5] = [
        MealPeriod::Aamu,
        MealPeriod::Aamupaiva,
        MealPeriod::Paiva,
        MealPeriod::Iltapaiva,
        MealPeriod::Ilta,
    ];

    /// Arvaa päivän jakson paikallisesta kellonajasta (tunnit 0..23).
    pub fn from_hour(hour: u32) -> Self {
        match hour {
            5..=9 => MealPeriod::Aamu,
            10..=11 => MealPeriod::Aamupaiva,
            12..=14 => MealPeriod::Paiva,
            15..=17 => MealPeriod::Iltapaiva,
            _ => MealPeriod::Ilta,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MealPeriod::Aamu => "Aamu",
            MealPeriod::Aamupaiva => "Ap",
            MealPeriod::Paiva => "Päivä",
            MealPeriod::Iltapaiva => "Ip",
            MealPeriod::Ilta => "Ilta",
        }
    }
}

/// Kevyt päivämäärätyyppi (YYYY-MM-DD) ilman lisäriippuvuuksia.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct SimpleDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl SimpleDate {
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    pub fn parse_iso(s: &str) -> Option<Self> {
        let mut parts = s.split('-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        if (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month) {
            Some(Self { year, month, day })
        } else {
            None
        }
    }

    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn to_fi(self) -> String {
        format!("{}.{}.{}", self.day, self.month, self.year)
    }

    pub fn add_days(self, delta: i32) -> Self {
        let mut y = self.year;
        let mut m = self.month;
        let mut d = self.day as i32 + delta;

        while d > days_in_month(y, m) as i32 {
            d -= days_in_month(y, m) as i32;
            m += 1;
            if m > 12 {
                m = 1;
                y += 1;
            }
        }
        while d < 1 {
            m -= 1;
            if m < 1 {
                m = 12;
                y -= 1;
            }
            d += days_in_month(y, m) as i32;
        }
        Self {
            year: y,
            month: m,
            day: d as u32,
        }
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Ravintoarvot per 100 g (THL Fineli Rel 20 tai käyttäjän oma/muokattu rivi).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FoodItem {
    pub id: u32,
    pub name: String,
    pub fat: f32,
    pub carbs: f32,
    pub protein: f32,
    pub fiber: f32,
    pub salt: f32,
    pub kcal: f32,
    pub is_custom: bool,
}

impl FoodItem {
    pub fn scaled(&self, grams: f32) -> Macros {
        let factor = grams / 100.0;
        Macros {
            fat: self.fat * factor,
            carbs: self.carbs * factor,
            protein: self.protein * factor,
            fiber: self.fiber * factor,
            salt: self.salt * factor,
            kcal: self.kcal * factor,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Macros {
    pub fat: f32,
    pub carbs: f32,
    pub protein: f32,
    pub fiber: f32,
    pub salt: f32,
    pub kcal: f32,
}

impl Macros {
    pub fn add(&mut self, other: Macros) {
        self.fat += other.fat;
        self.carbs += other.carbs;
        self.protein += other.protein;
        self.fiber += other.fiber;
        self.salt += other.salt;
        self.kcal += other.kcal;
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DiaryEntry {
    pub entry_id: u64,
    pub date: SimpleDate,
    pub period: MealPeriod,
    pub food: FoodItem,
    pub grams: f32,
}

impl DiaryEntry {
    pub fn macros(&self) -> Macros {
        self.food.scaled(self.grams)
    }
}

const FINELI_JSON: &str = include_str!("data/fineli.json");

/// Purkaa kompaktin `[[id,"name",fat,carbs,protein,fiber,kcal],...]`-datan ilman lisäkirjastoja.
pub fn load_fineli_foods() -> Vec<FoodItem> {
    parse_compact_foods(FINELI_JSON, false)
}

pub fn parse_compact_foods(input: &str, is_custom: bool) -> Vec<FoodItem> {
    let bytes = input.as_bytes();
    let mut foods = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        // Etsi rivin alku '[' (ohita uloin '[')
        if bytes[i] != b'[' || (i + 1 < bytes.len() && bytes[i + 1] == b'[') {
            i += 1;
            continue;
        }
        i += 1;

        // 1. id
        let Some((id_str, next)) = read_until(input, i, b',') else {
            break;
        };
        let Ok(id) = id_str.trim().parse::<u32>() else {
            i = next + 1;
            continue;
        };
        i = next + 1;

        // 2. "name"
        if i >= bytes.len() || bytes[i] != b'"' {
            continue;
        }
        i += 1;
        let mut name = String::new();
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'\\' && i + 1 < bytes.len() {
                name.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if b == b'"' {
                i += 1;
                break;
            }
            let ch = input[i..].chars().next().unwrap_or(' ');
            name.push(ch);
            i += ch.len_utf8();
        }
        if i < bytes.len() && bytes[i] == b',' {
            i += 1;
        }

        // 3-7 (tai 8 jos suola mukana): fat, carbs, protein, fiber, kcal[, salt]
        let Some((row_str, row_end)) = read_until(input, i, b']') else {
            break;
        };
        let parts: Vec<&str> = row_str.split(',').collect();
        i = row_end + 1;
        if parts.len() >= 5 {
            foods.push(FoodItem {
                id,
                name,
                fat: parts[0].trim().parse::<f32>().unwrap_or(0.0),
                carbs: parts[1].trim().parse::<f32>().unwrap_or(0.0),
                protein: parts[2].trim().parse::<f32>().unwrap_or(0.0),
                fiber: parts[3].trim().parse::<f32>().unwrap_or(0.0),
                kcal: parts[4].trim().parse::<f32>().unwrap_or(0.0),
                salt: parts
                    .get(5)
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .unwrap_or(0.0),
                is_custom,
            });
        }
    }

    foods
}

fn read_until(s: &str, start: usize, delim: u8) -> Option<(&str, usize)> {
    let pos = s.as_bytes()[start..].iter().position(|&b| b == delim)?;
    let end = start + pos;
    Some((&s[start..end], end))
}

/// Alustava esimerkkihistoria kolmelle päivälle oikeilla Fineli-riveillä.
pub fn mock_initial_diary(foods: &[FoodItem], today: SimpleDate) -> Vec<DiaryEntry> {
    let find_name = |needle: &str| {
        let lower = needle.to_lowercase();
        foods
            .iter()
            .find(|f| f.name.to_lowercase().starts_with(&lower))
            .or_else(|| {
                foods
                    .iter()
                    .find(|f| f.name.to_lowercase().contains(&lower))
            })
            .cloned()
    };

    let yesterday = today.add_days(-1);
    let two_days_ago = today.add_days(-2);

    let seed = [
        (today, MealPeriod::Aamu, "kaurahiutale", 60.0),
        (today, MealPeriod::Aamu, "mustikka", 100.0),
        (today, MealPeriod::Aamupaiva, "banaani", 120.0),
        (today, MealPeriod::Paiva, "broileri, rintafilee", 150.0),
        (today, MealPeriod::Paiva, "riisi, keitetty", 180.0),
        (today, MealPeriod::Iltapaiva, "maitorahka", 250.0),
        (today, MealPeriod::Ilta, "ruisleipä", 60.0),
        (yesterday, MealPeriod::Aamu, "kananmuna", 110.0),
        (yesterday, MealPeriod::Paiva, "lohi", 160.0),
        (two_days_ago, MealPeriod::Aamu, "kaurahiutale", 50.0),
        (two_days_ago, MealPeriod::Ilta, "ruisleipä", 90.0),
    ];

    let mut entries = Vec::new();
    for (idx, (date, period, name, grams)) in seed.into_iter().enumerate() {
        if let Some(food) = find_name(name) {
            entries.push(DiaryEntry {
                entry_id: (idx + 1) as u64,
                date,
                period,
                food,
                grams,
            });
        }
    }
    entries
}

pub fn fmt_macro(v: f32) -> String {
    if v >= 100.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

pub fn fmt_kcal(v: f32) -> String {
    format!("{v:.0}")
}
