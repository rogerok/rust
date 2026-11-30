//! Мастерская ученика Гильдии кузнецов.

use std::collections::BTreeMap;

/// Приветствие Гильдии: три строки, которые видит каждый новый ученик.
pub fn greet() {
    println!("Окалина. Гильдия кузнецов.");
    println!("Над воротами высечено: «У каждой вещи один хозяин».");
    println!("Горн растоплен.");
}

/// Самая низкая температура горна: так греет воздух в кузне.
pub const ROOM_HEAT: u32 = 20;

/// Всё, что мастерская помнит между командами.
#[derive(Clone)]
pub struct State {
    /// Сколько корзин угля лежит у горна.
    pub coal: u32,
    /// Температура горна в градусах.
    pub heat: u32,
    /// Слиток на наковальне, если он там лежит.
    pub anvil: Option<Ingot>,
    /// Сколько слитков выплавлено: по этому счёту ставится клеймо.
    pub smelted: u32,
    /// Острота молота от 1 до 10.
    pub sharpness: u32,
    /// Все команды по порядку, кроме самих запросов журнала.
    pub journal: Vec<String>,
    /// Готовые изделия мастерской.
    pub items: Stock<Item>,
    /// Заготовка в работе, если она есть.
    pub work: Option<Work>,
    /// Материалы на складе: имя и количество, по алфавиту.
    pub store: BTreeMap<String, u32>,
    /// Книга выдачи: клеймо слитка и его хозяин.
    pub ledger: BTreeMap<u32, String>,
}

impl Default for State {
    fn default() -> State {
        State::new()
    }
}

impl State {
    pub fn new() -> State {
        State {
            coal: 0,
            heat: ROOM_HEAT,
            anvil: None,
            smelted: 0,
            sharpness: 5,
            journal: Vec::new(),
            items: Stock::new(),
            work: None,
            store: BTreeMap::new(),
            ledger: BTreeMap::new(),
        }
    }
}

/// Число из аргумента команды: `Some(5)` для «5», `None`, если там не число.
pub fn number(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}

/// Отвечает на одну команду ученика и записывает её в журнал.
/// Ответ печатает src/main.rs.
pub fn handle(state: &mut State, line: &str) -> String {
    let (command, argument) = line.split_once(' ').unwrap_or((line, ""));
    if command == "журнал" {
        return journal(state, argument);
    }
    let reply = match execute(state, line) {
        Ok(reply) => reply,
        Err(error) => error.to_string(),
    };
    state.journal.push(line.to_string());
    reply
}

/// `цена <изделие> <качество>`: строка уже разобрана, осталось узнать изделие.
fn price(name: &str, quality: u32) -> Result<String, ForgeError> {
    let label = match name {
        "подкова" => Horseshoe { quality }.label(),
        "гвоздь" => Nail.label(),
        "меч" => Sword { quality }.label(),
        _ => return Err(ForgeError::UnknownCraft(name.to_string())),
    };
    Ok(label)
}

/// Выполняет одну команду: ответ мастерской или понятная ошибка.
pub fn execute(state: &mut State, line: &str) -> Result<String, ForgeError> {
    // Шаг 1: разбор. Все ошибки формы строки (Unknown, NotANumber) возникают здесь.
    let command = line.parse::<Command>()?;
    // Шаг 2: выполнение. Здесь только правила мастерской, строку больше никто не трогает.
    match command {
        Command::ShowCoal => Ok(coal_report(state)),
        Command::AddCoal(amount) => add_coal(state, amount),
        Command::TakeCoal(amount) => take_coal(state, amount),
        Command::Tick(ticks) => Ok(run_ticks(state, ticks)),
        Command::Status => Ok(forge_status(state)),
        Command::Smelt => smelt(state),
        Command::Give(to) => give(state, &to),
        Command::Anvil => Ok(anvil(state)),
        Command::Inspect => Ok(inspect(state)),
        Command::Sharpen => Ok(sharpen(state)),
        Command::ForgeItem(name) => forge_item(state, &name),
        Command::Items => Ok(list_items(state)),
        Command::StartWork => start_work(state),
        Command::Heat => heat_work(state),
        Command::Hammer(name) => hammer_work(state, &name),
        Command::Quench => quench_work(state),
        Command::Deliver => deliver_work(state),
        Command::ShowWork => Ok(describe(&state.work).to_string()),
        Command::ShowStore => Ok(store_report(state)),
        Command::StoreAdd(material, amount) => store_change(state, material, amount, true),
        Command::StoreTake(material, amount) => store_change(state, material, amount, false),
        Command::Ledger => Ok(ledger(state)),
        Command::Order(name, count) => order(state, &name, count),
        Command::Price(name, quality) => price(&name, quality),
    }
}

/// `уголь`: сколько угля у горна.
fn coal_report(state: &State) -> String {
    format!("угля: {}", state.coal)
}

/// `уголь +N`: подсыпать угля.
fn add_coal(state: &mut State, amount: u32) -> Result<String, ForgeError> {
    state.coal = state
        .coal
        .checked_add(amount)
        .ok_or(ForgeError::TooMuchCoal)?;
    Ok(coal_report(state))
}

/// `уголь -N`: забрать угля.
fn take_coal(state: &mut State, amount: u32) -> Result<String, ForgeError> {
    state.coal = state
        .coal
        .checked_sub(amount)
        .ok_or(ForgeError::NotEnoughCoal {
            have: state.coal,
            need: amount,
        })?;
    Ok(coal_report(state))
}

/// Самая высокая температура горна.
pub const MAX_HEAT: u32 = 1500;

/// Один такт горна: корзина угля греет на 150°, без угля горн остывает на 100°.
fn tick(state: &mut State) {
    if state.coal > 0 {
        state.coal -= 1;
        state.heat = (state.heat + 150).min(MAX_HEAT);
    } else {
        state.heat = state.heat.saturating_sub(100).max(ROOM_HEAT);
    }
}

fn forge_status(state: &State) -> String {
    format!("горн: {}°, {}", state.heat, glow(state.heat))
}
/// `тик` это один такт горна, `тик N` это N тактов подряд.
fn run_ticks(state: &mut State, ticks: u32) -> String {
    for _ in 0..ticks {
        tick(state);
    }
    forge_status(state)
}

/// Цвет каления металла при температуре `heat`.
pub fn glow(heat: u32) -> &'static str {
    match heat {
        0..=549 => "не светится",
        550..=699 => "тёмно-красный",
        700..=899 => "вишнёвый",
        900..=1099 => "оранжевый",
        1100..=1299 => "жёлтый",
        _ => "белый",
    }
}

/// Слиток с клеймом. Слиток не копируется: у каждого слитка один хозяин.
#[derive(Clone)]
pub struct Ingot {
    pub mark: u32,
}

/// Жар, при котором руда плавится в слиток.
pub const SMELT_HEAT: u32 = 900;

/// `выплавить`: новый слиток с очередным клеймом ложится на наковальню.
fn smelt(state: &mut State) -> Result<String, ForgeError> {
    if let Some(ingot) = &state.anvil {
        return Err(ForgeError::AnvilBusy(ingot.mark));
    }
    if state.heat < SMELT_HEAT {
        return Err(ForgeError::ColdForge {
            need: SMELT_HEAT,
            heat: state.heat,
        });
    }
    state.smelted += 1;
    state.anvil = Some(Ingot {
        mark: state.smelted,
    });
    Ok(format!("выплавлен слиток №{}", state.smelted))
}

/// `отдать <кому>`: слиток уходит с наковальни новому хозяину.
fn give(state: &mut State, to: &str) -> Result<String, ForgeError> {
    if to.is_empty() {
        return Err(ForgeError::NoRecipient);
    }
    let ingot = state.anvil.take().ok_or(ForgeError::EmptyAnvil)?;
    state.ledger.insert(ingot.mark, to.to_string());
    Ok(hand_over(ingot, to))
}
/// Передача слитка: функция забирает его по значению, и после неё слиток
/// у мастерской уже не взять.
fn hand_over(ingot: Ingot, to: &str) -> String {
    format!("слиток №{} отдан {to}", ingot.mark)
}

/// `наковальня`: что на ней лежит.
fn anvil(state: &State) -> String {
    match &state.anvil {
        Some(ingot) => format!("на наковальне слиток №{}", ingot.mark),
        None => String::from("на наковальне пусто"),
    }
}

/// Самая высокая острота молота.
pub const MAX_SHARPNESS: u32 = 10;

/// `осмотреть`: смотрим на молот, ничего не меняя. Хватает ссылки `&State`.
fn inspect(state: &State) -> String {
    format!("молот: острота {}", state.sharpness)
}

/// `заточить`: острота растёт на единицу, но не выше 10. Нужна `&mut`.
fn sharpen(state: &mut State) -> String {
    if state.sharpness >= MAX_SHARPNESS {
        return format!("молот и так острый: острота {}", state.sharpness);
    }
    state.sharpness += 1;
    format!("молот заточен: острота {}", state.sharpness)
}

/// Последние `count` записей журнала: срез хвоста, без копирования строк.
pub fn last_entries(journal: &[String], count: usize) -> &[String] {
    &journal[journal.len().saturating_sub(count)..]
}

/// `журнал` показывает три последние команды, `журнал N` последние N.
fn journal(state: &State, argument: &str) -> String {
    let count = if argument.is_empty() {
        Some(3)
    } else {
        number(argument)
    };
    let Some(count) = count else {
        return format!("не число: {argument}");
    };
    let entries = last_entries(&state.journal, count as usize);
    if entries.is_empty() {
        return String::from("журнал пуст");
    }
    let mut lines = Vec::new();
    for entry in entries {
        lines.push(format!("- {entry}"));
    }
    lines.join("\n")
}

/// Самое длинное имя изделия в символах.
pub const MAX_NAME: usize = 20;

/// Готовое изделие мастерской.
#[derive(Clone)]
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
}

/// Строка изделия для отчётов: «подкова, железо, качество 5».
impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}, {}, качество {}",
            self.name, self.material, self.quality
        )
    }
}

/// Металл куётся только в этом жару.
pub const FORGE_HEAT: std::ops::RangeInclusive<u32> = 700..=1099;

/// Удар молота: качество изделия равно остроте, а молот тупится на единицу.
fn strike(state: &mut State, name: &str) -> Option<Item> {
    let item = Item::new(name, state.sharpness)?;
    state.sharpness = state.sharpness.saturating_sub(1).max(1);
    Some(item)
}

/// `изделия`: все готовые изделия по порядку.
fn list_items(state: &State) -> String {
    if state.items.is_empty() {
        return String::from("изделий нет");
    }
    let mut lines = Vec::new();
    for (index, item) in state.items.iter().enumerate() {
        lines.push(format!("{}. {item}", index + 1));
    }
    lines.join("\n")
}
/// `выковать <имя>`: слиток с наковальни сразу становится изделием.
fn forge_item(state: &mut State, name: &str) -> Result<String, ForgeError> {
    Item::new(name, 1).ok_or(ForgeError::BadName)?;
    if state.anvil.is_none() {
        return Err(ForgeError::EmptyAnvil);
    }
    if !FORGE_HEAT.contains(&state.heat) {
        return Err(ForgeError::NotForgeable(state.heat));
    }
    state.anvil = None;
    let item = strike(state, name).ok_or(ForgeError::BadName)?;
    let reply = format!("выковано: {}, качество {}", item.name, item.quality);
    state.items.push(item);
    Ok(reply)
}

/// Заготовка в работе: каждое состояние несёт свои данные.
#[derive(Clone)]
pub enum Work {
    /// Холодная заготовка из слитка.
    Blank(Ingot),
    /// Заготовка нагрета и ждёт молота.
    Heated(Ingot),
    /// Изделие выковано, но не закалено.
    Forged(Item),
    /// Изделие закалено и готово к сдаче.
    Quenched(Item),
}

/// Слиток становится холодной заготовкой.
impl From<Ingot> for Work {
    fn from(ingot: Ingot) -> Work {
        Work::Blank(ingot)
    }
}

/// Состояние работы словами: «заготовки нет», «заготовка нагрета» и так далее.
pub fn describe(work: &Option<Work>) -> &'static str {
    match work {
        None => "заготовки нет",
        Some(Work::Blank(_)) => "заготовка холодная",
        Some(Work::Heated(_)) => "заготовка нагрета",
        Some(Work::Forged(_)) => "изделие выковано",
        Some(Work::Quenched(_)) => "изделие закалено",
    }
}

/// Закалка прибавляет качеству два, но не выше 10.
pub const QUENCH_BONUS: u32 = 2;
fn wrong_step(action: &str, work: &Option<Work>) -> ForgeError {
    ForgeError::WrongStep {
        action: action.to_string(),
        state: describe(work).to_string(),
    }
}

/// `заготовка`: слиток с наковальни становится холодной заготовкой.
fn start_work(state: &mut State) -> Result<String, ForgeError> {
    if state.work.is_some() {
        return Err(wrong_step("начать заготовку", &state.work));
    }
    let ingot = state.anvil.take().ok_or(ForgeError::EmptyAnvil)?;
    let reply = format!("заготовка из слитка №{}", ingot.mark);
    state.work = Some(ingot.into());
    Ok(reply)
}

/// `нагреть`: холодная заготовка греется, если горн в жару ковки.
fn heat_work(state: &mut State) -> Result<String, ForgeError> {
    match state.work.take() {
        Some(Work::Blank(ingot)) if FORGE_HEAT.contains(&state.heat) => {
            state.work = Some(Work::Heated(ingot));
            Ok(String::from("заготовка нагрета"))
        }
        Some(Work::Blank(ingot)) => {
            state.work = Some(Work::Blank(ingot));
            Err(ForgeError::NotForgeable(state.heat))
        }
        other => {
            state.work = other;
            Err(wrong_step("нагреть", &state.work))
        }
    }
}

/// `ковать <имя>`: нагретая заготовка становится изделием.
fn hammer_work(state: &mut State, name: &str) -> Result<String, ForgeError> {
    if !matches!(state.work, Some(Work::Heated(_))) {
        return Err(wrong_step("ковать", &state.work));
    }
    let item = strike(state, name).ok_or(ForgeError::BadName)?;
    let reply = format!("выковано: {}, качество {}", item.name, item.quality);
    state.work = Some(Work::Forged(item));
    Ok(reply)
}

/// `закалить`: выкованное изделие закаляется и становится крепче.
fn quench_work(state: &mut State) -> Result<String, ForgeError> {
    match state.work.take() {
        Some(Work::Forged(mut item)) => {
            item.quality = (item.quality + QUENCH_BONUS).min(MAX_SHARPNESS);
            let reply = format!("закалено: {}, качество {}", item.name, item.quality);
            state.work = Some(Work::Quenched(item));
            Ok(reply)
        }
        other => {
            state.work = other;
            Err(wrong_step("закалить", &state.work))
        }
    }
}

/// `сдать`: закалённое изделие уходит к готовым.
fn deliver_work(state: &mut State) -> Result<String, ForgeError> {
    match state.work.take() {
        Some(Work::Quenched(item)) => {
            let reply = format!("сдано: {}, качество {}", item.name, item.quality);
            state.items.push(item);
            Ok(reply)
        }
        other => {
            state.work = other;
            Err(wrong_step("сдать", &state.work))
        }
    }
}

/// Отчёт склада: материалы по алфавиту, BTreeMap хранит их уже упорядоченными.
fn store_report(state: &State) -> String {
    if state.store.is_empty() {
        return String::from("склад пуст");
    }
    let mut parts = Vec::new();
    for (material, count) in &state.store {
        parts.push(format!("{material} {count}"));
    }
    format!("склад: {}", parts.join(", "))
}

/// `книга`: кому выдан какой слиток, по клейму.
fn ledger(state: &State) -> String {
    if state.ledger.is_empty() {
        return String::from("книга пуста");
    }
    let mut lines = Vec::new();
    for (mark, owner) in &state.ledger {
        lines.push(format!("№{mark} выдан {owner}"));
    }
    lines.join("\n")
}
/// Кладёт (`adding`) или забирает `amount` материала.
fn store_change(
    state: &mut State,
    material: String,
    amount: u32,
    adding: bool,
) -> Result<String, ForgeError> {
    let current = state.store.get(&material).copied().unwrap_or(0);
    let left = if adding {
        current
            .checked_add(amount)
            .ok_or(ForgeError::StoreFull(material.clone()))?
    } else {
        current.checked_sub(amount).ok_or(ForgeError::NotEnough {
            material: material.clone(),
            have: current,
            need: amount,
        })?
    };
    let reply = format!("на складе {material}: {left}");
    if left == 0 {
        state.store.remove(&material);
    } else {
        state.store.insert(material, left);
    }
    Ok(reply)
}

/// Всё, что может пойти не так в мастерской. Текст ошибки даёт `Display`.
#[derive(Debug, Clone, PartialEq)]
pub enum ForgeError {
    /// Команда, которой мастерская не знает: вся строка целиком.
    Unknown(String),
    /// На месте числа стоит что-то другое.
    NotANumber(String),
    NotEnoughCoal {
        have: u32,
        need: u32,
    },
    TooMuchCoal,
    ColdForge {
        need: u32,
        heat: u32,
    },
    AnvilBusy(u32),
    EmptyAnvil,
    NoRecipient,
    NotForgeable(u32),
    BadName,

    WrongStep {
        action: String,
        state: String,
    },
    StoreFull(String),
    NotEnough {
        material: String,
        have: u32,
        need: u32,
    },
    OrderSize,
    AnvilTaken,
    OrderFailed {
        item: u32,
    },
    UnknownCraft(String),
}

impl std::fmt::Display for ForgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ForgeError::Unknown(line) => write!(f, "не понимаю: {line}"),
            ForgeError::NotANumber(text) => write!(f, "не число: {text}"),
            ForgeError::NotEnoughCoal { have, need } => {
                write!(f, "не хватает угля: есть {have}, нужно {need}")
            }
            ForgeError::TooMuchCoal => write!(f, "столько угля у горна не поместится"),
            ForgeError::ColdForge { need, heat } => {
                write!(f, "горн холоден: нужно {need}°, сейчас {heat}°")
            }
            ForgeError::AnvilBusy(mark) => write!(f, "на наковальне уже слиток №{mark}"),
            ForgeError::EmptyAnvil => write!(f, "на наковальне пусто"),
            ForgeError::NoRecipient => write!(f, "кому отдать?"),
            ForgeError::NotForgeable(heat) => write!(f, "металл не куётся при {heat}°"),
            ForgeError::BadName => write!(f, "плохое имя изделия"),
            ForgeError::WrongStep { action, state } => write!(f, "нельзя {action}: {state}"),
            ForgeError::StoreFull(material) => write!(f, "склад не примет столько: {material}"),
            ForgeError::NotEnough {
                material,
                have,
                need,
            } => write!(f, "не хватает: {material} {have} из {need}"),
            ForgeError::OrderSize => write!(f, "заказ: от 1 до {MAX_ORDER} штук"),
            ForgeError::AnvilTaken => write!(f, "заказ: наковальня занята"),
            ForgeError::OrderFailed { item } => {
                write!(f, "заказ сорван на изделии №{item}: не хватает угля")
            }
            ForgeError::UnknownCraft(name) => write!(f, "не знаю цену: {name}"),
        }
    }
}

/// Самый большой заказ Гильдии.
pub const MAX_ORDER: u32 = 1000;

/// Молот тупее этого мастерская точит до упора перед ударом.
pub const DULL: u32 = 3;

/// Мастерская сама делает `count` изделий от слитка до сдачи.
/// Заказ либо выполняется целиком, либо не меняет ничего.
fn order(state: &mut State, name: &str, count: u32) -> Result<String, ForgeError> {
    if count == 0 || count > MAX_ORDER {
        return Err(ForgeError::OrderSize);
    }
    Item::new(name, 1).ok_or(ForgeError::BadName)?;
    if state.anvil.is_some() || state.work.is_some() {
        return Err(ForgeError::AnvilTaken);
    }

    // Черновик: если угля не хватит на середине, настоящее состояние не тронуто.
    let mut draft = state.clone();
    let coal_before = draft.coal;
    let mut lowest = MAX_SHARPNESS;
    let mut highest = 0;
    for index in 1..=count {
        while draft.heat > *FORGE_HEAT.end() {
            draft.heat -= 100;
        }
        while draft.heat < SMELT_HEAT {
            if draft.coal == 0 {
                return Err(ForgeError::OrderFailed { item: index });
            }
            tick(&mut draft);
        }
        draft.smelted += 1;
        if draft.sharpness < DULL {
            draft.sharpness = MAX_SHARPNESS;
        }
        let mut item = strike(&mut draft, name).ok_or(ForgeError::BadName)?;
        item.quality = (item.quality + QUENCH_BONUS).min(MAX_SHARPNESS);
        lowest = lowest.min(item.quality);
        highest = highest.max(item.quality);
        draft.items.push(item);
        draft.heat = draft.heat.saturating_sub(100).max(ROOM_HEAT);
    }
    let burned = coal_before - draft.coal;
    *state = draft;
    Ok(format!(
        "заказ выполнен: {name} × {count}, сожжено угля: {burned}, качество от {lowest} до {highest}"
    ))
}

/// Склад для чего угодно: изделия, слитки, числа. Первым забирают то,
/// что первым положили.
#[derive(Clone)]
pub struct Stock<T> {
    items: Vec<T>,
}

impl<T> Stock<T> {
    pub fn new() -> Self {
        Stock { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn take(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let el = self.items.remove(0);
        Some(el)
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
}

impl<T: PartialOrd> Stock<T> {
    pub fn best(&self) -> Option<&T> {
        let mut best: &T = self.items.first()?;
        for item in self.iter() {
            if item > best {
                best = item;
            }
        }

        Some(best)
    }
}

impl<T> Default for Stock<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Изделие любой мастерской: имя и цена.
pub trait Craft {
    fn name(&self) -> &str;
    fn base_price(&self) -> u64;
    fn price(&self) -> u64 {
        self.base_price()
    }
    fn label(&self) -> String {
        format!("{} за {} грошей", self.name(), self.price())
    }
}

pub struct Nail;
impl Craft for Nail {
    fn name(&self) -> &str {
        "гвоздь"
    }

    fn base_price(&self) -> u64 {
        1
    }
}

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
        (self.base_price() * u64::from(self.quality)) / 5
    }
}

pub fn total_price<T: Craft>(crafts: &[T]) -> u64 {
    crafts.iter().map(|craft| craft.price()).sum()
}

/// Команда ученика как тип: строка разбирается один раз, дальше работают с вариантами.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `уголь`
    ShowCoal,
    /// `уголь +N`
    AddCoal(u32),
    /// `уголь -N`
    TakeCoal(u32),
    /// `тик`, `тик N`
    Tick(u32),
    /// `горн`
    Status,
    /// `выплавить`
    Smelt,
    /// `отдать <кому>`
    Give(String),
    /// `наковальня`
    Anvil,
    /// `осмотреть`
    Inspect,
    /// `заточить`
    Sharpen,
    /// `выковать <что>`
    ForgeItem(String),
    /// `изделия`
    Items,
    /// `заготовка`
    StartWork,
    /// `нагреть`
    Heat,
    /// `ковать <что>`
    Hammer(String),
    /// `закалить`
    Quench,
    /// `сдать`
    Deliver,
    /// `работа`
    ShowWork,
    /// `книга`
    Ledger,
    /// `склад`
    ShowStore,
    /// `склад +<материал> N`
    StoreAdd(String, u32),
    /// `склад -<материал> N`
    StoreTake(String, u32),
    /// `заказ <что> N`
    Order(String, u32),
    /// `цена <что> N`
    Price(String, u32),
}

impl std::str::FromStr for Command {
    type Err = ForgeError;

    fn from_str(line: &str) -> Result<Command, ForgeError> {
        let (word, argument) = line.split_once(' ').unwrap_or((line, ""));
        match word {
            "горн" => Ok(Command::Status),
            "выплавить" => Ok(Command::Smelt),
            "отдать" => Ok(Command::Give(argument.to_string())),
            "наковальня" => Ok(Command::Anvil),
            "осмотреть" => Ok(Command::Inspect),
            "заточить" => Ok(Command::Sharpen),
            "выковать" => Ok(Command::ForgeItem(argument.to_string())),
            "изделия" => Ok(Command::Items),
            "заготовка" => Ok(Command::StartWork),
            "нагреть" => Ok(Command::Heat),
            "ковать" => Ok(Command::Hammer(argument.to_string())),
            "закалить" => Ok(Command::Quench),
            "сдать" => Ok(Command::Deliver),
            "работа" => Ok(Command::ShowWork),
            "книга" => Ok(Command::Ledger),
            "уголь" => {
                if argument.is_empty() {
                    Ok(Command::ShowCoal)
                } else if let Some(amount) = argument.strip_prefix('+').and_then(number) {
                    Ok(Command::AddCoal(amount))
                } else if let Some(amount) = argument.strip_prefix('-').and_then(number) {
                    Ok(Command::TakeCoal(amount))
                } else {
                    Err(ForgeError::NotANumber(argument.to_string()))
                }
            }
            "тик" => {
                if argument.is_empty() {
                    Ok(Command::Tick(1))
                } else {
                    let n = number(argument).ok_or(ForgeError::NotANumber(argument.to_string()))?;
                    Ok(Command::Tick(n))
                }
            }
            "склад" => {
                if argument.is_empty() {
                    return Ok(Command::ShowStore);
                }
                // 1) ровно два слова, иначе Unknown
                let words: Vec<&str> = argument.split_whitespace().collect();
                let [target, amount] = words[..] else {
                    return Err(ForgeError::Unknown(line.to_string()));
                };
                // 2) второе слово — число, иначе NotANumber
                let amount = number(amount).ok_or(ForgeError::NotANumber(amount.to_string()))?;
                // 3) только теперь знак: +/- выбирает вариант, иначе Unknown
                if let Some(material) = target.strip_prefix('+') {
                    Ok(Command::StoreAdd(material.to_string(), amount))
                } else if let Some(material) = target.strip_prefix('-') {
                    Ok(Command::StoreTake(material.to_string(), amount))
                } else {
                    Err(ForgeError::Unknown(line.to_string()))
                }
            }
            "заказ" => {
                let words: Vec<&str> = argument.split_whitespace().collect();
                let [name, count] = words[..] else {
                    return Err(ForgeError::Unknown(line.to_string()));
                };
                let count = number(count).ok_or(ForgeError::NotANumber(count.to_string()))?;
                Ok(Command::Order(name.to_string(), count))
            }
            "цена" => {
                let words: Vec<&str> = argument.split_whitespace().collect();
                let [name, quality] = words[..] else {
                    return Err(ForgeError::Unknown(line.to_string()));
                };
                let quality = number(quality).ok_or(ForgeError::NotANumber(quality.to_string()))?;
                Ok(Command::Price(name.to_string(), quality))
            }
            _ => Err(ForgeError::Unknown(line.to_string())),
        }
    }
}
