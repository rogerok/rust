//! Изделия, склад, цены и мастерские Гильдии.

#[allow(unused_imports)]
use crate::*;

/// Самое длинное имя изделия в символах.
pub const MAX_NAME: usize = 20;

/// Готовое изделие мастерской.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub material: String,
    pub quality: u32,
}

impl Item {
    /// Изделие с проверенным именем: от 1 до 20 символов, иначе `None`.
    pub fn new(name: &str, quality: u32) -> Option<Item> {
        let length = name.chars().count();
        if length == 0 || length > MAX_NAME {
            return None;
        }
        Some(Item {
            name: name.to_string(),
            material: String::from("железо"),
            quality,
        })
    }

    /// Строка изделия для отчётов: «подкова, железо, качество 5».
    pub fn line(&self) -> String {
        format!(
            "{}, {}, качество {}",
            self.name, self.material, self.quality
        )
    }
}

/// Изделие печатается так же, как строка отчёта.
impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.line())
    }
}

/// Металл куётся только в этом жару.
pub const FORGE_HEAT: std::ops::RangeInclusive<u32> = 700..=1099;

/// Склад для чего угодно: изделия, слитки, числа. Первым забирают то,
/// что первым положили.
#[derive(Debug, Clone, PartialEq)]
pub struct Stock<T> {
    items: Vec<T>,
}

impl<T> Default for Stock<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stock<T> {
    pub fn new() -> Self {
        Stock { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Забирает самое старое.
    pub fn take(&mut self) -> Option<T> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.items.remove(0))
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// Забирает `count` самых старых вещей, которые подходят под `wanted`.
    /// Если таких меньше, ничего не трогает и возвращает `None`.
    pub fn take_where<F: Fn(&T) -> bool>(&mut self, count: usize, wanted: F) -> Option<Vec<T>> {
        let found = self.items.iter().filter(|item| wanted(item)).count();
        if found < count {
            return None;
        }
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        for item in self.items.drain(..) {
            if taken.len() < count && wanted(&item) {
                taken.push(item);
            } else {
                kept.push(item);
            }
        }
        self.items = kept;
        Some(taken)
    }
}

impl<T: PartialOrd> Stock<T> {
    /// Самое большое, а из равных первое положенное.
    pub fn best(&self) -> Option<&T> {
        let mut best: Option<&T> = None;
        for item in &self.items {
            match best {
                Some(current) if *item <= *current => {}
                _ => best = Some(item),
            }
        }
        best
    }
}

/// Изделие любой мастерской: имя и цена.
pub trait Craft {
    fn name(&self) -> &str;
    fn base_price(&self) -> u64;

    /// Цена в грошах; по умолчанию равна базовой.
    fn price(&self) -> u64 {
        self.base_price()
    }

    /// Ценник: «подкова за 15 грошей».
    fn label(&self) -> String {
        format!("{} за {}", self.name(), Grosh(self.price()))
    }
}

/// Подкова: базовая цена 10, каждая единица качества добавляет грош.
pub struct Horseshoe {
    pub quality: u32,
}

impl Craft for Horseshoe {
    fn name(&self) -> &str {
        "подкова"
    }
    fn base_price(&self) -> u64 {
        10
    }
    fn price(&self) -> u64 {
        self.base_price() + u64::from(self.quality)
    }
}

/// Гвоздь: один грош при любом качестве.
pub struct Nail;

impl Craft for Nail {
    fn name(&self) -> &str {
        "гвоздь"
    }
    fn base_price(&self) -> u64 {
        1
    }
}

/// Меч: базовая цена 100 за качество 5, дальше пропорционально.
pub struct Sword {
    pub quality: u32,
}

impl Craft for Sword {
    fn name(&self) -> &str {
        "меч"
    }
    fn base_price(&self) -> u64 {
        100
    }
    fn price(&self) -> u64 {
        self.base_price() * u64::from(self.quality) / 5
    }
}

/// Сумма цен изделий одного типа.
pub fn total_price<T: Craft>(crafts: &[T]) -> u64 {
    let mut total = 0;
    for craft in crafts {
        total += craft.price();
    }
    total
}

/// Деньги Гильдии. Обёртка над числом: грош не перепутать с качеством или клеймом.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Grosh(pub u64);

impl std::ops::Add for Grosh {
    type Output = Grosh;

    fn add(self, other: Grosh) -> Grosh {
        Grosh(self.0 + other.0)
    }
}

impl std::ops::AddAssign for Grosh {
    fn add_assign(&mut self, other: Grosh) {
        self.0 += other.0;
    }
}

/// Цена за штуку, умноженная на количество.
impl std::ops::Mul<u32> for Grosh {
    type Output = Grosh;

    fn mul(self, count: u32) -> Grosh {
        Grosh(self.0 * u64::from(count))
    }
}

/// «1 грош», «2 гроша», «5 грошей», «11 грошей», «21 грош».
impl std::fmt::Display for Grosh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let word = match (self.0 % 10, self.0 % 100) {
            (_, 11..=14) => "грошей",
            (1, _) => "грош",
            (2..=4, _) => "гроша",
            _ => "грошей",
        };
        write!(f, "{} {word}", self.0)
    }
}

/// Кольцо: базовая цена 50 и по 10 грошей за единицу качества.
pub struct Ring {
    pub quality: u32,
}

impl Craft for Ring {
    fn name(&self) -> &str {
        "кольцо"
    }
    fn base_price(&self) -> u64 {
        50
    }
    fn price(&self) -> u64 {
        self.base_price() + 10 * u64::from(self.quality)
    }
}

/// Кольчуга: базовая цена 200 и по 20 грошей за единицу качества.
pub struct Mail {
    pub quality: u32,
}

impl Craft for Mail {
    fn name(&self) -> &str {
        "кольчуга"
    }
    fn base_price(&self) -> u64 {
        200
    }
    fn price(&self) -> u64 {
        self.base_price() + 20 * u64::from(self.quality)
    }
}

/// Мастерская Гильдии: делает изделие своего рода нужного качества.
pub trait Workshop {
    fn name(&self) -> &str;
    fn make(&self, quality: u32) -> Box<dyn Craft>;
}

pub struct Smithy;
pub struct Jeweler;
pub struct Armorer;

impl Workshop for Smithy {
    fn name(&self) -> &str {
        "кузня"
    }
    fn make(&self, quality: u32) -> Box<dyn Craft> {
        Box::new(Horseshoe { quality })
    }
}

impl Workshop for Jeweler {
    fn name(&self) -> &str {
        "ювелирка"
    }
    fn make(&self, quality: u32) -> Box<dyn Craft> {
        Box::new(Ring { quality })
    }
}

impl Workshop for Armorer {
    fn name(&self) -> &str {
        "бронник"
    }
    fn make(&self, quality: u32) -> Box<dyn Craft> {
        Box::new(Mail { quality })
    }
}

/// Все мастерские Гильдии: кузня, ювелирка, бронник.
pub fn guild() -> Vec<Box<dyn Workshop>> {
    vec![Box::new(Smithy), Box::new(Jeweler), Box::new(Armorer)]
}

/// Сумма цен изделий разных родов в одном списке.
pub fn total(crafts: &[Box<dyn Craft>]) -> Grosh {
    let mut sum = Grosh(0);
    for craft in crafts {
        sum += Grosh(craft.price());
    }
    sum
}

/// Изделие по имени: подкова, гвоздь, меч, кольцо, кольчуга; иначе `None`.
pub fn appraise(name: &str, quality: u32) -> Option<Box<dyn Craft>> {
    let craft: Box<dyn Craft> = match name {
        "подкова" => Box::new(Horseshoe { quality }),
        "гвоздь" => Box::new(Nail),
        "меч" => Box::new(Sword { quality }),
        "кольцо" => Box::new(Ring { quality }),
        "кольчуга" => Box::new(Mail { quality }),
        _ => return None,
    };
    Some(craft)
}
