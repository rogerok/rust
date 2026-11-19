use std::collections::BTreeMap;

/// Возвращает n лучших результатов, начиная с самого большого счёта.
pub fn top_n(board: &BTreeMap<u32, String>, n: usize) -> Vec<(u32, String)> {
    if n == 0 || board.is_empty() {
        return Vec::new();
    }

    let mut vec: Vec<(u32, String)> = Vec::new();

    let v = board.iter().rev().take(n);

    for (key, name) in v {
        vec.push((*key, name.clone()))
    }
    vec
}

/// Возвращает записи со счётом от min до max включительно,
/// по возрастанию счёта. Считаем, что min <= max.
pub fn in_range(board: &BTreeMap<u32, String>, min: u32, max: u32) -> Vec<(u32, String)> {
    let mut vec: Vec<(u32, String)> = Vec::new();

    let entries = board.range(min..=max);

    for (key, value) in entries {
        vec.push((*key, value.clone()))
    }

    vec
}

/// Клейма, выданные двум разным хозяевам, по возрастанию, без повторов.
pub fn forged_marks(book: &[(u32, &str)]) -> Vec<u32> {
    let mut seen = Vec::new();
    let mut forged = Vec::new();
    for (mark, _owner) in book {
        if seen.contains(mark) {
            forged.push(*mark);
        }
        seen.push(*mark);
    }
    forged
}
