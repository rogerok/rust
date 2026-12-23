//! Состояние мастерской и выполнение команд.

#[allow(unused_imports)]
use crate::*;
use std::collections::BTreeMap;

/// Приветствие Гильдии. Движок ничего не печатает сам: печатает src/main.rs.
pub fn greeting() -> &'static str {
    "Окалина. Гильдия кузнецов.\nНад воротами высечено: «У каждой вещи один хозяин».\nГорн растоплен."
}

/// Самая низкая температура горна: так греет воздух в кузне.
pub const ROOM_HEAT: u32 = 20;

/// Всё, что мастерская помнит между командами.
#[derive(Debug, Clone, PartialEq)]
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
    /// Очередь покупателей ярмарки.
    pub fair: OrderQueue,
}

impl Default for State {
    fn default() -> Self {
        Self::new()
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
            fair: OrderQueue::new(),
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

/// Выполняет одну команду: ответ мастерской или понятная ошибка.
pub fn execute(state: &mut State, line: &str) -> Result<String, ForgeError> {
    let command: Command = line.parse()?;
    run(state, command)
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
#[derive(Debug, Clone, PartialEq)]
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
        lines.push(format!("{}. {}", index + 1, item.line()));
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
#[derive(Debug, Clone, PartialEq)]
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

/// Слиток превращается в холодную заготовку.
impl From<Ingot> for Work {
    fn from(ingot: Ingot) -> Work {
        Work::Blank(ingot)
    }
}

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
    state.work = Some(Work::Blank(ingot));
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

/// Команда ученика как тип: строка разбирается один раз, дальше работают с вариантами.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    ShowCoal,
    AddCoal(u32),
    TakeCoal(u32),
    Tick(u32),
    Status,
    Smelt,
    Give(String),
    Anvil,
    Inspect,
    Sharpen,
    Forge(String),
    Items,
    StartWork,
    HeatWork,
    Hammer(String),
    Quench,
    Deliver,
    Work,
    StoreReport,
    StoreAdd {
        material: String,
        amount: u32,
    },
    StoreTake {
        material: String,
        amount: u32,
    },
    Ledger,
    Order {
        item: String,
        count: u32,
    },
    Price {
        item: String,
        quality: u32,
    },
    Workshops(u32),
    Customer {
        customer: String,
        item: String,
        quantity: u32,
    },
    Fair,
    Save,
}

fn parse_number(text: &str) -> Result<u32, ForgeError> {
    number(text).ok_or(ForgeError::NotANumber(text.to_string()))
}

/// Ровно `N` слов аргумента или `Unknown` со всей строкой.
fn words<const N: usize>(argument: &str, line: &str) -> Result<[String; N], ForgeError> {
    let words: Vec<String> = argument.split_whitespace().map(String::from).collect();
    words
        .try_into()
        .map_err(|_| ForgeError::Unknown(line.to_string()))
}

impl std::str::FromStr for Command {
    type Err = ForgeError;

    fn from_str(line: &str) -> Result<Command, ForgeError> {
        let (command, argument) = line.split_once(' ').unwrap_or((line, ""));
        let command = match command {
            "уголь" if argument.is_empty() => Command::ShowCoal,
            "уголь" => {
                if let Some(amount) = argument.strip_prefix('+').and_then(number) {
                    Command::AddCoal(amount)
                } else if let Some(amount) = argument.strip_prefix('-').and_then(number) {
                    Command::TakeCoal(amount)
                } else {
                    return Err(ForgeError::NotANumber(argument.to_string()));
                }
            }
            "тик" if argument.is_empty() => Command::Tick(1),
            "тик" => Command::Tick(parse_number(argument)?),
            "горн" => Command::Status,
            "выплавить" => Command::Smelt,
            "отдать" => Command::Give(argument.to_string()),
            "наковальня" => Command::Anvil,
            "осмотреть" => Command::Inspect,
            "заточить" => Command::Sharpen,
            "выковать" => Command::Forge(argument.to_string()),
            "изделия" => Command::Items,
            "заготовка" => Command::StartWork,
            "нагреть" => Command::HeatWork,
            "ковать" => Command::Hammer(argument.to_string()),
            "закалить" => Command::Quench,
            "сдать" => Command::Deliver,
            "работа" => Command::Work,
            "склад" if argument.is_empty() => Command::StoreReport,
            "склад" => {
                let [target, amount] = words(argument, line)?;
                let amount = parse_number(&amount)?;
                if let Some(material) = target.strip_prefix('+') {
                    Command::StoreAdd {
                        material: material.to_string(),
                        amount,
                    }
                } else if let Some(material) = target.strip_prefix('-') {
                    Command::StoreTake {
                        material: material.to_string(),
                        amount,
                    }
                } else {
                    return Err(ForgeError::Unknown(line.to_string()));
                }
            }
            "книга" => Command::Ledger,
            "заказ" => {
                let [item, count] = words(argument, line)?;
                Command::Order {
                    count: parse_number(&count)?,
                    item,
                }
            }
            "цена" => {
                let [item, quality] = words(argument, line)?;
                Command::Price {
                    quality: parse_number(&quality)?,
                    item,
                }
            }
            "мастерские" => Command::Workshops(parse_number(argument)?),
            "покупатель" => {
                let [customer, item, quantity] = words(argument, line)?;
                Command::Customer {
                    quantity: parse_number(&quantity)?,
                    customer,
                    item,
                }
            }
            "ярмарка" => Command::Fair,
            "сохранить" => Command::Save,
            _ => return Err(ForgeError::Unknown(line.to_string())),
        };
        Ok(command)
    }
}

/// Выполняет разобранную команду поверх чистого ядра `step`.
pub fn run(state: &mut State, command: Command) -> Result<String, ForgeError> {
    let current = std::mem::take(state);
    let (next, event) = step(current, command);
    *state = next;
    match event {
        Event::Rejected(error) => Err(error),
        other => Ok(other.to_string()),
    }
}

/// `цена <изделие> <качество>`: ценник изделия любой мастерской.
fn price(name: &str, quality: u32) -> Result<String, ForgeError> {
    appraise(name, quality)
        .map(|craft| craft.label())
        .ok_or(ForgeError::NoPrice(name.to_string()))
}

/// `мастерские <качество>`: что и почём делает каждая мастерская.
fn workshops(quality: u32) -> String {
    let mut lines = Vec::new();
    for workshop in guild() {
        lines.push(format!(
            "{}: {}",
            workshop.name(),
            workshop.make(quality).label()
        ));
    }
    lines.join("\n")
}

/// `покупатель <имя> <изделие> <N>`: заказ встаёт в очередь ярмарки.
fn enqueue(
    state: &mut State,
    customer: String,
    item: String,
    quantity: u32,
) -> Result<String, ForgeError> {
    if quantity == 0 || quantity > MAX_ORDER {
        return Err(ForgeError::OrderSize);
    }
    appraise(&item, 1).ok_or(ForgeError::NoPrice(item.clone()))?;
    let reply = format!("в очереди: {customer}, {item} × {quantity}");
    state.fair.push(Order {
        customer,
        item,
        quantity,
        price_each: Grosh(0),
    });
    Ok(reply)
}

/// `ярмарка`: заказы из очереди по порядку забирают самые старые изделия
/// своего имени. Каждое изделие стоит по своему качеству.
fn fair(state: &mut State) -> Result<String, ForgeError> {
    if state.fair.is_empty() {
        return Ok(String::from("очередь пуста"));
    }
    let queue = std::mem::take(&mut state.fair);
    let mut lines = Vec::new();
    let mut sales = Vec::new();
    for order in queue {
        let wanted = order.item.clone();
        let Some(sold) = state
            .items
            .take_where(order.quantity as usize, |item| item.name == wanted)
        else {
            let have = state
                .items
                .iter()
                .filter(|item| item.name == order.item)
                .count();
            lines.push(format!(
                "отказ: {}, {} × {}: есть {have}",
                order.customer, order.item, order.quantity
            ));
            continue;
        };
        let mut paid = Grosh(0);
        for item in &sold {
            let price = appraise(&item.name, item.quality).map_or(0, |craft| craft.price());
            paid += Grosh(price);
            sales.push(Order {
                customer: order.customer.clone(),
                item: item.name.clone(),
                quantity: 1,
                price_each: Grosh(price),
            });
        }
        lines.push(format!(
            "продано: {}, {} × {} за {paid}",
            order.customer, order.item, order.quantity
        ));
    }
    match best_customer(&sales) {
        Some(customer) => {
            lines.push(format!("выручка: {}", revenue(&sales)));
            lines.push(format!("лучший покупатель: {customer}"));
        }
        None => lines.push(String::from("продаж нет")),
    }
    Ok(lines.join("\n"))
}

/// Состояние мастерской текстом: строка на запись, «ключ значение». Так
/// устроены простые форматы конфигов; в настоящем проекте эту работу делает
/// serde, а здесь она видна целиком.
pub fn save(state: &State) -> String {
    let mut lines = vec![
        format!("уголь {}", state.coal),
        format!("жар {}", state.heat),
        format!("острота {}", state.sharpness),
        format!("плавок {}", state.smelted),
    ];
    if let Some(ingot) = &state.anvil {
        lines.push(format!("наковальня {}", ingot.mark));
    }
    if let Some(work) = &state.work {
        let work = match work {
            Work::Blank(ingot) => format!("холодная {}", ingot.mark),
            Work::Heated(ingot) => format!("нагретая {}", ingot.mark),
            Work::Forged(item) => format!("выкованная {} {}", item.quality, item.name),
            Work::Quenched(item) => format!("закалённая {} {}", item.quality, item.name),
        };
        lines.push(format!("работа {work}"));
    }
    for item in state.items.iter() {
        lines.push(format!("изделие {} {}", item.quality, item.name));
    }
    for (material, count) in &state.store {
        lines.push(format!("склад {material} {count}"));
    }
    for (mark, owner) in &state.ledger {
        lines.push(format!("книга {mark} {owner}"));
    }
    for order in state.fair.clone() {
        lines.push(format!(
            "покупатель {} {} {}",
            order.customer, order.item, order.quantity
        ));
    }
    for entry in &state.journal {
        lines.push(format!("журнал {entry}"));
    }
    lines.join("\n")
}

fn saved_number(text: &str) -> Result<u32, ForgeError> {
    number(text).ok_or(ForgeError::BadSave)
}

/// «7 подкова» в изделие качества 7.
fn saved_item(text: &str) -> Result<Item, ForgeError> {
    let (quality, name) = text.split_once(' ').ok_or(ForgeError::BadSave)?;
    Item::new(name, saved_number(quality)?).ok_or(ForgeError::BadSave)
}

fn saved_work(text: &str) -> Result<Work, ForgeError> {
    let (kind, rest) = text.split_once(' ').ok_or(ForgeError::BadSave)?;
    let ingot = || saved_number(rest).map(|mark| Ingot { mark });
    match kind {
        "холодная" => Ok(Work::Blank(ingot()?)),
        "нагретая" => Ok(Work::Heated(ingot()?)),
        "выкованная" => Ok(Work::Forged(saved_item(rest)?)),
        "закалённая" => Ok(Work::Quenched(saved_item(rest)?)),
        _ => Err(ForgeError::BadSave),
    }
}

/// Мастерская из текста, который дала `save`. Записи можно переставлять;
/// незнакомый ключ или не то значение это `BadSave`.
pub fn load(text: &str) -> Result<State, ForgeError> {
    let mut state = State::new();
    for line in text.lines() {
        let (key, value) = line.split_once(' ').ok_or(ForgeError::BadSave)?;
        match key {
            "уголь" => state.coal = saved_number(value)?,
            "жар" => state.heat = saved_number(value)?,
            "острота" => state.sharpness = saved_number(value)?,
            "плавок" => state.smelted = saved_number(value)?,
            "наковальня" => {
                state.anvil = Some(Ingot {
                    mark: saved_number(value)?,
                })
            }
            "работа" => state.work = Some(saved_work(value)?),
            "изделие" => state.items.push(saved_item(value)?),
            "склад" => {
                let (material, count) = value.split_once(' ').ok_or(ForgeError::BadSave)?;
                state
                    .store
                    .insert(material.to_string(), saved_number(count)?);
            }
            "книга" => {
                let (mark, owner) = value.split_once(' ').ok_or(ForgeError::BadSave)?;
                state.ledger.insert(saved_number(mark)?, owner.to_string());
            }
            "покупатель" => {
                let words: Vec<&str> = value.split_whitespace().collect();
                let [customer, item, quantity] = words[..] else {
                    return Err(ForgeError::BadSave);
                };
                state.fair.push(Order {
                    customer: customer.to_string(),
                    item: item.to_string(),
                    quantity: saved_number(quantity)?,
                    price_each: Grosh(0),
                });
            }
            "журнал" => state.journal.push(value.to_string()),
            _ => return Err(ForgeError::BadSave),
        }
    }
    Ok(state)
}

/// Что случилось после команды: значение, которое оболочка превращает в ответ.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Остаток угля после команд `уголь`, `уголь +N`, `уголь -N`.
    Coal(u32),
    /// Жар горна после `тик` и `горн`.
    Forge(u32),
    /// Остальные текстовые ответы мастерской.
    Said(String),
    /// Отклонённая команда с причиной ошибки.
    Rejected(ForgeError),
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Event::Coal(coal) => write!(f, "угля: {coal}"),
            Event::Forge(heat) => write!(f, "горн: {heat}°, {}", glow(*heat)),
            Event::Said(reply) => f.write_str(reply),
            Event::Rejected(error) => write!(f, "{error}"),
        }
    }
}

fn into_event(result: Result<String, ForgeError>) -> Event {
    match result {
        Ok(reply) => Event::Said(reply),
        Err(error) => Event::Rejected(error),
    }
}

/// Чистое ядро: ход мастерской как функция от состояния и команды.
pub fn step(mut state: State, command: Command) -> (State, Event) {
    let event = match command {
        Command::ShowCoal => Event::Coal(state.coal),
        Command::AddCoal(amount) => match state.coal.checked_add(amount) {
            Some(coal) => {
                state.coal = coal;
                Event::Coal(coal)
            }
            None => Event::Rejected(ForgeError::TooMuchCoal),
        },
        Command::TakeCoal(amount) => match state.coal.checked_sub(amount) {
            Some(coal) => {
                state.coal = coal;
                Event::Coal(coal)
            }
            None => Event::Rejected(ForgeError::NotEnoughCoal {
                have: state.coal,
                need: amount,
            }),
        },
        Command::Tick(ticks) => {
            for _ in 0..ticks {
                tick(&mut state);
            }
            Event::Forge(state.heat)
        }
        Command::Status => Event::Forge(state.heat),
        Command::Smelt => into_event(smelt(&mut state)),
        Command::Give(to) => into_event(give(&mut state, &to)),
        Command::Anvil => Event::Said(anvil(&state)),
        Command::Inspect => Event::Said(inspect(&state)),
        Command::Sharpen => Event::Said(sharpen(&mut state)),
        Command::Forge(name) => into_event(forge_item(&mut state, &name)),
        Command::Items => Event::Said(list_items(&state)),
        Command::StartWork => into_event(start_work(&mut state)),
        Command::HeatWork => into_event(heat_work(&mut state)),
        Command::Hammer(name) => into_event(hammer_work(&mut state, &name)),
        Command::Quench => into_event(quench_work(&mut state)),
        Command::Deliver => into_event(deliver_work(&mut state)),
        Command::Work => Event::Said(describe(&state.work).to_string()),
        Command::StoreReport => Event::Said(store_report(&state)),
        Command::StoreAdd { material, amount } => {
            into_event(store_change(&mut state, material, amount, true))
        }
        Command::StoreTake { material, amount } => {
            into_event(store_change(&mut state, material, amount, false))
        }
        Command::Ledger => Event::Said(ledger(&state)),
        Command::Order { item, count } => into_event(order(&mut state, &item, count)),
        Command::Price { item, quality } => into_event(price(&item, quality)),
        Command::Workshops(quality) => Event::Said(workshops(quality)),
        Command::Customer {
            customer,
            item,
            quantity,
        } => into_event(enqueue(&mut state, customer, item, quantity)),
        Command::Fair => into_event(fair(&mut state)),
        Command::Save => Event::Said(save(&state)),
    };
    (state, event)
}
