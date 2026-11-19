use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum ReadingError {
    /// Текст не является целым числом.
    NotANumber(ParseIntError),
    /// Число вне физического диапазона -90..=60.
    OutOfRange(i64),
}

// TODO: impl From<ParseIntError> for ReadingError,
// чтобы оператор ? конвертировал ошибку парсинга сам.

impl From<ParseIntError> for ReadingError {
    fn from(e: ParseIntError) -> Self {
        ReadingError::NotANumber(e)
    }
}

/// Температура в градусах Цельсия из строки, диапазон -90..=60.
pub fn parse_celsius(raw: &str) -> Result<i64, ReadingError> {
    let trimmed = raw.trim();

    let parsed = trimmed.parse::<i64>()?;

    if (-90..=60).contains(&parsed) {
        Ok(parsed)
    } else {
        Err(ReadingError::OutOfRange(parsed))
    }
}

/// Разница hi - lo между двумя показаниями.
pub fn spread_celsius(raw_lo: &str, raw_hi: &str) -> Result<i64, ReadingError> {
    let lo = parse_celsius(raw_lo)?;
    let hi = parse_celsius(raw_hi)?;

    Ok(hi - lo)
}
