use l_06_enums_pm::option::find_even;

#[test]
fn returns_first_even_not_any_later_one() {
    assert_eq!(
        find_even(&[1, 3, 4, 6]),
        Some(4),
        "нужно первое чётное число по порядку, а не любое"
    );
}

#[test]
fn returns_none_when_there_are_no_evens() {
    assert_eq!(
        find_even(&[1, 3, 5]),
        None,
        "если чётных нет, ответ должен говорить «ничего не нашёл»"
    );
}

#[test]
fn returns_none_for_empty_slice() {
    assert_eq!(find_even(&[]), None, "в пустом срезе чётных чисел нет");
}

#[test]
fn zero_counts_as_even() {
    assert_eq!(find_even(&[0, 1]), Some(0), "ноль тоже чётное число");
}

#[test]
fn negative_numbers_are_checked_too() {
    assert_eq!(
        find_even(&[-3, -2, 5]),
        Some(-2),
        "-3 нечётное, -2 чётное: отрицательные числа проверяются так же"
    );
}
