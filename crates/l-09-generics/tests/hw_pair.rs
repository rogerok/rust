use l_09_generics::pair::Pair;

#[test]
fn swap_exchanges_values_and_types() {
    let p: Pair<String, i32> = Pair::new(1, String::from("one")).swap();
    assert_eq!(p.first, "one", "второе значение становится первым");
    assert_eq!(p.second, 1, "первое значение становится вторым");
}

#[test]
fn map_first_changes_only_first_and_its_type() {
    let p: Pair<String, char> = Pair::new(42, 'x').map_first(|n: i32| n.to_string());
    assert_eq!(p.first, "42", "функция применена к первому значению");
    assert_eq!(p.second, 'x', "второе значение не тронуто");
}

#[test]
fn map_second_changes_only_second_and_its_type() {
    let p: Pair<bool, usize> = Pair::new(true, "hello").map_second(|s: &str| s.len());
    assert!(p.first, "первое значение не тронуто");
    assert_eq!(p.second, 5, "функция применена ко второму значению");
}

#[test]
fn ordered_puts_smaller_first() {
    let p = Pair::new(9, 3).ordered();
    assert_eq!(
        (p.first, p.second),
        (3, 9),
        "меньшее значение должно оказаться в first"
    );
}

#[test]
fn ordered_keeps_already_ordered_pair() {
    let p = Pair::new(String::from("apple"), String::from("pear")).ordered();
    assert_eq!(
        (p.first.as_str(), p.second.as_str()),
        ("apple", "pear"),
        "упорядоченная пара не меняется"
    );
}

#[test]
fn ordered_with_equal_values() {
    let p = Pair::new(7, 7).ordered();
    assert_eq!(
        (p.first, p.second),
        (7, 7),
        "равные значения остаются как есть"
    );
}
