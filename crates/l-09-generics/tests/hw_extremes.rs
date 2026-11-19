use l_09_generics::{largest, smallest, span};

#[test]
fn largest_finds_max_number() {
    assert_eq!(
        largest(&[3, 9, 2]),
        Some(&9),
        "максимум среди 3, 9, 2 это 9"
    );
}

#[test]
fn smallest_finds_min_number() {
    assert_eq!(
        smallest(&[3, -9, 2]),
        Some(&-9),
        "минимум среди 3, -9, 2 это -9"
    );
}

#[test]
fn largest_and_smallest_work_with_string() {
    let words = vec![
        String::from("pear"),
        String::from("apple"),
        String::from("zebra"),
    ];
    assert_eq!(
        largest(&words).map(String::as_str),
        Some("zebra"),
        "строки сравниваются как в словаре"
    );
    assert_eq!(
        smallest(&words).map(String::as_str),
        Some("apple"),
        "строки сравниваются как в словаре"
    );
}

#[test]
fn largest_returns_reference_into_slice() {
    let items = [1, 7, 3];
    let max = largest(&items).expect("срез не пустой");
    assert!(
        std::ptr::eq(max, &items[1]),
        "ожидается ссылка на элемент внутри среза, а не на копию"
    );
}

#[test]
fn span_returns_min_and_max_by_value() {
    assert_eq!(
        span(&[4, -1, 8, 0]),
        Some((-1, 8)),
        "пара (минимум, максимум)"
    );
    assert_eq!(
        span(&['q', 'a', 'z']),
        Some(('a', 'z')),
        "работает и с char"
    );
}

#[test]
fn single_element_is_both_min_and_max() {
    assert_eq!(
        span(&[5]),
        Some((5, 5)),
        "у одного элемента минимум и максимум совпадают"
    );
    assert_eq!(
        largest(&[5]),
        Some(&5),
        "единственный элемент и есть максимум"
    );
}

#[test]
fn empty_slice_gives_none() {
    let empty: [i32; 0] = [];
    assert_eq!(largest(&empty), None, "на пустом срезе нет максимума");
    assert_eq!(smallest(&empty), None, "на пустом срезе нет минимума");
    assert_eq!(span(&empty), None, "на пустом срезе нет пары");
}
