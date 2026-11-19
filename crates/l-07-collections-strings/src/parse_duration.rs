use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    /// Пустая строка (после обрезки пробелов).
    Empty,
    /// Числовая часть не парсится в u64.
    BadNumber(String),
    /// Незнакомая единица измерения (последний символ).
    UnknownUnit(char),
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DurationError::Empty => write!(f, "empty string"),
            DurationError::BadNumber(error) => write!(f, "bad number: {}", error),
            DurationError::UnknownUnit(c) => write!(f, "unknown unit: {}", c),
        }
    }
}

impl std::error::Error for DurationError {}

/// Переводит строку вида "90s", "5m", "2h" в секунды.
pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    let trimmed = input.trim();
    let unit = trimmed.chars().next_back().ok_or(DurationError::Empty)?;

    let multiplier = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        _ => return Err(DurationError::UnknownUnit(unit)),
    };

    let number_part = &trimmed[..trimmed.len() - unit.len_utf8()];

    let number = match number_part.parse::<u64>() {
        Ok(n) => n,
        Err(_) => return Err(DurationError::BadNumber(number_part.to_string())),
    };

    number
        .checked_mul(multiplier)
        .ok_or(DurationError::BadNumber(number_part.to_string()))
}
