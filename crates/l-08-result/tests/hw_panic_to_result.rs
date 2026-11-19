use l_08_result::{nth_word, parse_age, safe_divide};

#[test]
fn divide_returns_quotient_for_nonzero_divisor() {
    assert_eq!(safe_divide(10, 3), Ok(3), "10 / 3 в целых числах это 3");
    assert_eq!(
        safe_divide(-12, 4),
        Ok(-3),
        "отрицательное делимое тоже делится"
    );
}

#[test]
fn divide_by_zero_is_err_not_panic() {
    assert!(
        safe_divide(5, 0).is_err(),
        "деление на ноль должно вернуть Err"
    );
}

#[test]
fn divide_min_by_minus_one_is_err_not_panic() {
    assert!(
        safe_divide(i64::MIN, -1).is_err(),
        "i64::MIN / -1 не помещается в i64: ожидается Err, а не паника"
    );
}

#[test]
fn age_parses_number_with_surrounding_whitespace() {
    assert_eq!(
        parse_age("  42\n"),
        Ok(42),
        "пробелы и перевод строки по краям не мешают"
    );
}

#[test]
fn age_accepts_both_bounds() {
    assert_eq!(parse_age("1"), Ok(1), "1 входит в допустимый диапазон");
    assert_eq!(
        parse_age("120"),
        Ok(120),
        "120 входит в допустимый диапазон"
    );
}

#[test]
fn age_rejects_out_of_range() {
    assert!(parse_age("0").is_err(), "0 вне диапазона 1..=120");
    assert!(parse_age("121").is_err(), "121 вне диапазона 1..=120");
    assert!(parse_age("300").is_err(), "300 даже в u8 не помещается");
    assert!(parse_age("-5").is_err(), "отрицательный возраст это Err");
}

#[test]
fn age_rejects_non_numbers() {
    assert!(parse_age("abc").is_err(), "не число это Err");
    assert!(parse_age("").is_err(), "пустая строка это Err");
    assert!(parse_age("4 2").is_err(), "пробел внутри числа это Err");
}

#[test]
fn word_returns_word_by_zero_based_index() {
    let text = "раз два три четыре";
    assert_eq!(
        nth_word(text, 0),
        Ok("раз".to_string()),
        "индекс 0 это первое слово"
    );
    assert_eq!(
        nth_word(text, 2),
        Ok("три".to_string()),
        "индекс 2 это третье слово"
    );
}

#[test]
fn word_ignores_repeated_whitespace() {
    assert_eq!(
        nth_word("  a \t b\n\nc  ", 2),
        Ok("c".to_string()),
        "несколько пробелов, табы и переводы строк считаются одним разделителем"
    );
}

#[test]
fn word_out_of_range_is_err() {
    assert!(
        nth_word("раз два", 2).is_err(),
        "слов меньше, чем нужно: ожидается Err"
    );
    assert!(nth_word("", 0).is_err(), "в пустой строке слов нет");
}
