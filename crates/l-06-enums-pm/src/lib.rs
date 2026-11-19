//! Мастерская ученика Гильдии кузнецов.

pub mod option;
pub mod redesign;

/// Приветствие Гильдии: три строки, которые видит каждый новый ученик.
pub fn greet() {
    println!("Окалина. Гильдия кузнецов.");
    println!("Над воротами высечено: «У каждой вещи один хозяин».");
    println!("Горн растоплен.");
}

/// Самая низкая температура горна: так греет воздух в кузне.
pub const ROOM_HEAT: u32 = 20;

/// Всё, что мастерская помнит между командами.
pub struct State {
    /// Сколько корзин угля лежит у горна.
    pub coal: u32,
    /// Температура горна в градусах.
    pub heat: u32,
    /// Слиток на наковальне, если он там лежит.
    pub anvil: Option<Ingot>,
    /// Заготовка в отдельном процессе: нагрев, ковка, закалка и сдача.
    pub work: Option<Work>,
    /// Сколько слитков выплавлено: по этому счёту ставится клеймо.
    pub smelted: u32,
    /// Острота молота от 1 до 10.
    pub sharpness: u32,
    /// Все команды по порядку, кроме самих запросов журнала.
    pub journal: Vec<String>,
    pub items: Vec<Item>,
}

impl State {
    pub fn new() -> State {
        State {
            coal: 0,
            heat: ROOM_HEAT,
            anvil: None,
            work: None,
            smelted: 0,
            sharpness: 5,
            journal: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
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
    let reply = answer(state, line);
    state.journal.push(line.to_string());
    reply
}

fn craft(state: &mut State, name: &str) -> String {
    if state.anvil.is_none() {
        return String::from("на наковальне пусто");
    }

    let Some(item) = Item::new(name, state.sharpness) else {
        return String::from("плохое имя изделия");
    };

    if !(700..=1099).contains(&state.heat) {
        return format!("металл не куётся при {}°", state.heat);
    }

    let reply = format!("выковано: {}, качество {}", item.name, item.quality);

    state.anvil = None;
    state.sharpness = state.sharpness.saturating_sub(1).max(1);
    state.items.push(item);

    reply
}

fn print_items(state: &State) -> String {
    if state.items.is_empty() {
        return String::from("изделий нет");
    }

    let mut lines = Vec::new();

    for (index, item) in state.items.iter().enumerate() {
        lines.push(format!(
            "{}. {}, {}, качество {}",
            index + 1,
            item.name,
            item.material,
            item.quality
        ));
    }

    lines.join("\n")
}

fn answer(state: &mut State, line: &str) -> String {
    let (command, argument) = line.split_once(' ').unwrap_or((line, ""));
    match command {
        "уголь" => coal(state, argument),
        "тик" => tick_command(state, argument),
        "горн" => forge_status(state),
        "выплавить" => smelt(state),
        "отдать" => give(state, argument),
        "наковальня" => anvil(state),
        "осмотреть" => inspect(state),
        "заточить" => sharpen(state),
        "выковать" => craft(state, argument),
        "изделия" => print_items(state),
        "заготовка" => start_work(state),
        "работа" => describe(&state.work).to_string(),
        "ковать" => forge_work(state, argument),
        "нагреть" => heat_work(state),
        "закалить" => quench_work(state),
        "сдать" => finish_work(state),

        _ => format!("не понимаю: {line}"),
    }
}

/// `уголь` показывает запас, `уголь +N` подсыпает, `уголь -N` забирает.
fn coal(state: &mut State, argument: &str) -> String {
    if argument.is_empty() {
        format!("угля: {}", state.coal)
    } else if let Some(amount) = argument.strip_prefix('+').and_then(number) {
        match state.coal.checked_add(amount) {
            Some(coal) => {
                state.coal = coal;
                format!("угля: {coal}")
            }
            None => String::from("столько угля у горна не поместится"),
        }
    } else if let Some(amount) = argument.strip_prefix('-').and_then(number) {
        match state.coal.checked_sub(amount) {
            Some(coal) => {
                state.coal = coal;
                format!("угля: {coal}")
            }
            None => format!("не хватает угля: есть {}, нужно {amount}", state.coal),
        }
    } else {
        format!("не число: {argument}")
    }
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
fn tick_command(state: &mut State, argument: &str) -> String {
    let ticks = if argument.is_empty() {
        Some(1)
    } else {
        number(argument)
    };
    match ticks {
        Some(ticks) => {
            for _ in 0..ticks {
                tick(state);
            }
            forge_status(state)
        }
        None => format!("не число: {argument}"),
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
pub struct Ingot {
    pub mark: u32,
}

/// Жар, при котором руда плавится в слиток.
pub const SMELT_HEAT: u32 = 900;

/// `выплавить`: новый слиток с очередным клеймом ложится на наковальню.
fn smelt(state: &mut State) -> String {
    if let Some(ingot) = &state.anvil {
        return format!("на наковальне уже слиток №{}", ingot.mark);
    }

    if state.heat < SMELT_HEAT {
        return format!("горн холоден: нужно {SMELT_HEAT}°, сейчас {}°", state.heat);
    }
    state.smelted += 1;
    state.anvil = Some(Ingot {
        mark: state.smelted,
    });

    format!("выплавлен слиток №{}", state.smelted)
}

/// `отдать <кому>`: слиток уходит с наковальни новому хозяину.
fn give(state: &mut State, to: &str) -> String {
    if to.is_empty() {
        return String::from("кому отдать?");
    }

    match state.anvil.take() {
        Some(ingot) => hand_over(ingot, to),
        None => String::from("на наковальне пусто"),
    }
}
/// Передача слитка: функция забирает его по значению, и после неё слиток
/// у мастерской уже не взять.
fn hand_over(ingot: Ingot, to: &str) -> String {
    format!("слиток №{} отдан {to}", ingot.mark)
}

/// `наковальня`: что на ней лежит.
fn anvil(state: &State) -> String {
    match &state.anvil {
        None => String::from("на наковальне пусто"),
        Some(ingot) => format!("на наковальне слиток №{}", ingot.mark),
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
pub struct Item {
    name: String,
    material: String,
    quality: u32,
}

impl Item {
    /// Изделие с проверенным именем: от 1 до 20 символов, иначе `None`.
    pub fn new(name: &str, quality: u32) -> Option<Item> {
        if (1..=20).contains(&name.chars().count()) {
            return Some(Item {
                quality,
                name: String::from(name),
                material: String::from("железо"),
            });
        }

        None
    }
}

/// Заготовка в работе: каждое состояние несёт свои данные.
pub enum Work {
    Blank(Ingot),
    Heated(Ingot),
    Forged(Item),
    Quenched(Item),
}

/// Описание процесса для команды `работа` и отказов при неверном порядке.
pub fn describe(work: &Option<Work>) -> &'static str {
    match work {
        Some(Work::Blank(_)) => "заготовка холодная",
        Some(Work::Heated(_)) => "заготовка нагрета",
        Some(Work::Forged(_)) => "изделие выковано",
        Some(Work::Quenched(_)) => "изделие закалено",
        None => "заготовки нет",
    }
}

/// `заготовка`: переносит слиток с наковальни в свободный процесс работы.
pub fn start_work(state: &mut State) -> String {
    if state.work.is_some() {
        return format!("нельзя начать заготовку: {}", describe(&state.work));
    }
    let Some(ingot) = state.anvil.take() else {
        return String::from("на наковальне пусто");
    };
    let reply = format!("заготовка из слитка №{}", ingot.mark);
    state.work = Some(Work::Blank(ingot));
    reply
}

/// `нагреть`: нагревает холодную заготовку только при 700°–1099°.
pub fn heat_work(state: &mut State) -> String {
    match state.work.take() {
        Some(Work::Blank(ingot)) => {
            if !(700..=1099).contains(&state.heat) {
                state.work = Some(Work::Blank(ingot));
                return format!("металл не куётся при {}°", state.heat);
            }
            state.work = Some(Work::Heated(ingot));
            String::from("заготовка нагрета")
        }
        work => {
            state.work = work;
            format!("нельзя нагреть: {}", describe(&state.work))
        }
    }
}

/// `ковать <имя>`: оставляет выкованное изделие в процессе, не в списке готовых.
pub fn forge_work(state: &mut State, name: &str) -> String {
    if !matches!(&state.work, Some(Work::Heated(_))) {
        return format!("нельзя ковать: {}", describe(&state.work));
    }
    let Some(item) = Item::new(name, state.sharpness) else {
        return String::from("плохое имя изделия");
    };
    if !(700..=1099).contains(&state.heat) {
        return format!("металл не куётся при {}°", state.heat);
    }
    let reply = format!("выковано: {}, качество {}", item.name, item.quality);
    state.work = Some(Work::Forged(item));
    state.sharpness = state.sharpness.saturating_sub(1).max(1);
    reply
}

/// `закалить`: повышает качество выкованного изделия на 2, максимум до 10.
pub fn quench_work(state: &mut State) -> String {
    match state.work.take() {
        Some(Work::Forged(mut item)) => {
            item.quality = item.quality.saturating_add(2).min(10);
            let reply = format!("закалено: {}, качество {}", item.name, item.quality);
            state.work = Some(Work::Quenched(item));
            reply
        }
        work => {
            state.work = work;
            format!("нельзя закалить: {}", describe(&state.work))
        }
    }
}
/// `сдать`: переносит только закалённое изделие в список готовых.
pub fn finish_work(state: &mut State) -> String {
    match state.work.take() {
        Some(Work::Quenched(item)) => {
            let reply = format!("сдано: {}, качество {}", item.name, item.quality);
            state.items.push(item);
            reply
        }
        work => {
            state.work = work;
            format!("нельзя сдать: {}", describe(&state.work))
        }
    }
}
