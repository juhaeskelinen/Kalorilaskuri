/// Päivän jaksot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

    pub fn label(self) -> &'static str {
        match self {
            MealPeriod::Aamu => "Aamu",
            MealPeriod::Aamupaiva => "Aamupäivä",
            MealPeriod::Paiva => "Päivä",
            MealPeriod::Iltapaiva => "Iltapäivä",
            MealPeriod::Ilta => "Ilta",
        }
    }
}

/// Kevyt päivämäärätyyppi (YYYY-MM-DD) ilman lisäriippuvuuksia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

/// Ravintoarvot per 100 g (rakenne vastaa Finelin kenttiä).
#[derive(Clone, Debug, PartialEq)]
pub struct FoodItem {
    pub id: u32,
    pub name: &'static str,
    pub fat: f32,
    pub carbs: f32,
    pub protein: f32,
    pub fiber: f32,
    pub kcal: f32,
}

impl FoodItem {
    pub fn scaled(&self, grams: f32) -> Macros {
        let factor = grams / 100.0;
        Macros {
            fat: self.fat * factor,
            carbs: self.carbs * factor,
            protein: self.protein * factor,
            fiber: self.fiber * factor,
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
    pub kcal: f32,
}

impl Macros {
    pub fn add(&mut self, other: Macros) {
        self.fat += other.fat;
        self.carbs += other.carbs;
        self.protein += other.protein;
        self.fiber += other.fiber;
        self.kcal += other.kcal;
    }
}

#[derive(Clone, Debug, PartialEq)]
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

/// Mock-data suomalaisista peruselintarvikkeista (arvot / 100 g).
pub fn mock_foods() -> Vec<FoodItem> {
    vec![
        FoodItem {
            id: 1,
            name: "Kaurahiutale",
            fat: 7.0,
            carbs: 56.0,
            protein: 14.0,
            fiber: 10.0,
            kcal: 365.0,
        },
        FoodItem {
            id: 2,
            name: "Maitorahka, rasvaton",
            fat: 0.2,
            carbs: 3.9,
            protein: 9.8,
            fiber: 0.0,
            kcal: 58.0,
        },
        FoodItem {
            id: 3,
            name: "Ruisleipä, täysjyvä",
            fat: 1.4,
            carbs: 42.0,
            protein: 8.5,
            fiber: 10.5,
            kcal: 229.0,
        },
        FoodItem {
            id: 4,
            name: "Broilerin rintafilee, paistettu",
            fat: 3.5,
            carbs: 0.0,
            protein: 29.0,
            fiber: 0.0,
            kcal: 150.0,
        },
        FoodItem {
            id: 5,
            name: "Riisi, keitetty",
            fat: 0.3,
            carbs: 28.0,
            protein: 2.7,
            fiber: 0.4,
            kcal: 130.0,
        },
        FoodItem {
            id: 6,
            name: "Lohi, uunissa paistettu",
            fat: 13.0,
            carbs: 0.0,
            protein: 22.0,
            fiber: 0.0,
            kcal: 208.0,
        },
        FoodItem {
            id: 7,
            name: "Kananmuna, keitetty",
            fat: 10.0,
            carbs: 0.3,
            protein: 12.6,
            fiber: 0.0,
            kcal: 143.0,
        },
        FoodItem {
            id: 8,
            name: "Banaani",
            fat: 0.3,
            carbs: 20.0,
            protein: 1.1,
            fiber: 1.8,
            kcal: 89.0,
        },
        FoodItem {
            id: 9,
            name: "Mustikka",
            fat: 0.6,
            carbs: 6.4,
            protein: 0.5,
            fiber: 3.3,
            kcal: 44.0,
        },
        FoodItem {
            id: 10,
            name: "Parsakaali, keitetty",
            fat: 0.4,
            carbs: 2.1,
            protein: 2.8,
            fiber: 2.9,
            kcal: 29.0,
        },
        FoodItem {
            id: 11,
            name: "Oliiviöljy",
            fat: 100.0,
            carbs: 0.0,
            protein: 0.0,
            fiber: 0.0,
            kcal: 884.0,
        },
        FoodItem {
            id: 12,
            name: "Juusto, Edam 17 %",
            fat: 17.0,
            carbs: 0.0,
            protein: 28.0,
            fiber: 0.0,
            kcal: 265.0,
        },
    ]
}

/// Alustava esimerkkihistoria kolmelle päivälle.
pub fn mock_initial_diary(foods: &[FoodItem], today: SimpleDate) -> Vec<DiaryEntry> {
    let find = |id: u32| foods.iter().find(|f| f.id == id).cloned();
    let yesterday = today.add_days(-1);
    let two_days_ago = today.add_days(-2);

    let seed = [
        // Tänään
        (today, MealPeriod::Aamu, 1, 60.0),
        (today, MealPeriod::Aamu, 9, 100.0),
        (today, MealPeriod::Aamupaiva, 8, 120.0),
        (today, MealPeriod::Paiva, 4, 150.0),
        (today, MealPeriod::Paiva, 5, 180.0),
        (today, MealPeriod::Iltapaiva, 2, 250.0),
        (today, MealPeriod::Ilta, 3, 60.0),
        (today, MealPeriod::Ilta, 12, 30.0),
        // Eilen
        (yesterday, MealPeriod::Aamu, 7, 110.0),
        (yesterday, MealPeriod::Aamu, 3, 65.0),
        (yesterday, MealPeriod::Paiva, 6, 160.0),
        (yesterday, MealPeriod::Paiva, 10, 150.0),
        (yesterday, MealPeriod::Iltapaiva, 8, 115.0),
        (yesterday, MealPeriod::Ilta, 2, 200.0),
        // Toissapäivänä
        (two_days_ago, MealPeriod::Aamu, 1, 50.0),
        (two_days_ago, MealPeriod::Paiva, 4, 180.0),
        (two_days_ago, MealPeriod::Paiva, 11, 10.0),
        (two_days_ago, MealPeriod::Ilta, 3, 90.0),
    ];

    let mut entries = Vec::new();
    for (idx, (date, period, id, grams)) in seed.into_iter().enumerate() {
        if let Some(food) = find(id) {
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
