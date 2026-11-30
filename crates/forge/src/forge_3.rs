pub fn greet() {
    println!(
        "Окалина. Гильдия кузнецов.
Над воротами высечено: «У каждой вещи один хозяин».
Горн растоплен."
    );
}

/// Самая низкая температура горна: так греет воздух в кузне.
pub const ROOM_HEAT: u32 = 20;

/// Всё, что мастерская помнит между командами.
pub struct State {
    /// Сколько корзин угля лежит у горна.
    pub coal: u32,
    /// Температура горна в градусах.
    pub heat: u32,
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
        }
    }
}

/// Число из аргумента команды: `Some(5)` для «5», `None`, если там не число.
pub fn number(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}
/// Отвечает на одну команду ученика. Ответ печатает src/main.rs.
pub fn handle(state: &mut State, line: &str) -> String {
    let (command, argument) = line.split_once(' ').unwrap_or((line, ""));

    if command != "уголь" {
        return format!("не понимаю: {line}");
    }

    if argument.is_empty() {
        return format!("угля: {}", state.coal);
    }

    if let Some(text) = argument.strip_prefix('-') {
        let Some(n) = number(text) else {
            return format!("не число: {argument}");
        };
        let Some(coal) = state.coal.checked_sub(n) else {
            return format!("не хватает угля: есть {}, нужно {n}", state.coal);
        };
        state.coal = coal;
    } else if let Some(text) = argument.strip_prefix('+') {
        let Some(n) = number(text) else {
            return format!("не число: {argument}");
        };
        let Some(coal) = state.coal.checked_add(n) else {
            return String::from("столько угля у горна не поместится");
        };
        state.coal = coal;
    } else {
        return format!("не число: {argument}");
    }

    match command {
        "уголь" => format!("угля: {}", state.coal),
        _ => format!("не понимаю: {line}"),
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
        1300.. => "белый",
    }
}
