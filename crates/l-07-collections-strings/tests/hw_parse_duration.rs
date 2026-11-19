use l_07_collections_strings::parse_duration::{DurationError, parse_duration};

#[test]
fn seconds_minutes_hours_convert_to_seconds() {
    assert_eq!(parse_duration("90s"), Ok(90), "90 секунд это 90 секунд");
    assert_eq!(parse_duration("5m"), Ok(300), "5 минут это 300 секунд");
    assert_eq!(parse_duration("2h"), Ok(7200), "2 часа это 7200 секунд");
}

#[test]
fn surrounding_whitespace_is_ignored() {
    assert_eq!(
        parse_duration("  5m\n"),
        Ok(300),
        "пробелы и перевод строки по краям не мешают"
    );
}

#[test]
fn empty_or_blank_input_is_empty_error() {
    assert_eq!(
        parse_duration(""),
        Err(DurationError::Empty),
        "пустая строка это Empty"
    );
    assert_eq!(
        parse_duration("   \t\n"),
        Err(DurationError::Empty),
        "строка из одних пробелов после обрезки тоже пустая"
    );
}

#[test]
fn unknown_unit_reports_that_unit() {
    assert_eq!(
        parse_duration("5x"),
        Err(DurationError::UnknownUnit('x')),
        "незнакомая единица: в ошибке должен быть сам символ"
    );
}

#[test]
fn non_ascii_unit_does_not_panic() {
    assert_eq!(
        parse_duration("5м"),
        Err(DurationError::UnknownUnit('м')),
        "кириллическая «м» это незнакомая единица, а не паника"
    );
}

#[test]
fn bad_number_part_is_bad_number_error() {
    assert!(
        matches!(parse_duration("xs"), Err(DurationError::BadNumber(_))),
        "числовая часть не число: ожидается BadNumber"
    );
    assert!(
        matches!(parse_duration("-5m"), Err(DurationError::BadNumber(_))),
        "отрицательное число не помещается в u64: ожидается BadNumber"
    );
}

#[test]
fn unit_without_number_is_bad_number_error() {
    assert!(
        matches!(parse_duration("s"), Err(DurationError::BadNumber(_))),
        "единица есть, а числа нет: ожидается BadNumber"
    );
}

#[test]
fn bad_number_carries_numeric_part() {
    assert_eq!(
        parse_duration("abcs"),
        Err(DurationError::BadNumber("abc".to_string())),
        "BadNumber должен уносить с собой испорченную числовую часть"
    );
}

#[test]
fn number_without_unit_is_unknown_unit() {
    assert_eq!(
        parse_duration("90"),
        Err(DurationError::UnknownUnit('0')),
        "строка без единицы: последний символ не известная единица"
    );
}

#[test]
fn display_mentions_bad_number_part() {
    let text = DurationError::BadNumber("abc".to_string()).to_string();
    assert!(
        text.contains("abc"),
        "сообщение должно показывать испорченную числовую часть, а получилось: {text}"
    );
}

#[test]
fn display_mentions_unknown_unit() {
    let text = DurationError::UnknownUnit('x').to_string();
    assert!(
        text.contains('x'),
        "сообщение об ошибке должно показывать, какая единица незнакома, а получилось: {text}"
    );
}
